//! The frames in flight and their synchronisation, made once with the device and used frame
//! after frame: the pools of commands and of descriptors, and, for each frame, its command
//! buffer, its descriptor set, its buffer of points, its semaphore of acquisition and its fence.
//! A buffer of points that grows, a fence of a failed submission and a semaphore of a failed
//! frame are replaced; the semaphores that failed frames left behind wait for the drop of the
//! device. The descriptor pool is here, rather than with the layouts in `pipelines`, since it
//! holds one descriptor set for each frame in flight, which the buffer of that frame updates.
//! A frame waits on its fence, acquires an image of the swapchain, writes its points, records,
//! submits, then hands the image to the module `swapchain` to present.

use super::device::{Base, Gpu};
use super::{BACKGROUND, Error, Packed, failed, nanoseconds, packed};
use crate::layout::{Frame, Point};
use ash::vk;
use presentation_driving_port_for_playing_sessions::Drawing;
use std::time::Duration;
use winit::dpi::PhysicalSize;

/// The frames that the processor may record while the graphics card draws the previous ones.
const FRAMES_IN_FLIGHT: usize = 2;

/// The points that a buffer of points holds at first: 4 096 rows of trail of two bodies, the
/// capacity of the trail of the simulation, and the bodies.
const FIRST_CAPACITY: usize = 2 * 4_096 + 64;

/// How long a frame waits for its fence or for an image before it gives up its turn: the refresh
/// of the window, in src/lib.rs.
const PATIENCE: Duration = Duration::from_millis(100);

/// A storage buffer of points that the processor writes and the card reads, mapped for good.
pub(super) struct Points {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    mapped: *mut Point,
    capacity: usize,
}

/// What one frame in flight records into and waits on.
pub(super) struct FrameInFlight {
    commands: vk::CommandBuffer,
    pub(super) acquired: vk::Semaphore,
    pub(super) done: vk::Fence,
    descriptor_set: vk::DescriptorSet,
    pub(super) points: Option<Points>,
}

/// The pools and the frames in flight: null and none until made.
#[derive(Default)]
pub(super) struct FramesInFlight {
    pub(super) descriptor_pool: vk::DescriptorPool,
    pub(super) command_pool: vk::CommandPool,
    pub(super) frames: Vec<FrameInFlight>,
    /// Semaphores of acquisition that a failed frame left signalled, never waited on: they are
    /// never used again, and go with the device.
    pub(super) stranded: Vec<vk::Semaphore>,
    next: usize,
}

impl Gpu {
    /// The command buffers, the descriptor sets and the synchronisation of the frames in flight.
    pub(super) fn create_frames(&mut self, queue_family: u32) -> Result<(), Error> {
        let sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(FRAMES_IN_FLIGHT as u32)];
        // SAFETY: the device and the layout live; each description lives through its call.
        unsafe {
            self.in_flight.descriptor_pool = self
                .device
                .create_descriptor_pool(
                    &vk::DescriptorPoolCreateInfo::default()
                        .max_sets(FRAMES_IN_FLIGHT as u32)
                        .pool_sizes(&sizes),
                    None,
                )
                .map_err(failed("create its pool of descriptors"))?;
            self.in_flight.command_pool = self
                .device
                .create_command_pool(
                    &vk::CommandPoolCreateInfo::default()
                        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
                        .queue_family_index(queue_family),
                    None,
                )
                .map_err(failed("create its pool of commands"))?;
            let commands = self
                .device
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(self.in_flight.command_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(FRAMES_IN_FLIGHT as u32),
                )
                .map_err(failed("allocate its command buffers"))?;
            let set_layouts = [self.pipelines.descriptor_set_layout; FRAMES_IN_FLIGHT];
            let descriptor_sets = self
                .device
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(self.in_flight.descriptor_pool)
                        .set_layouts(&set_layouts),
                )
                .map_err(failed("allocate its descriptor sets"))?;
            for (commands, descriptor_set) in commands.into_iter().zip(descriptor_sets) {
                // The fence starts signalled: the first frame waits on no earlier one.
                let mut frame = FrameInFlight {
                    commands,
                    acquired: vk::Semaphore::null(),
                    done: vk::Fence::null(),
                    descriptor_set,
                    points: None,
                };
                let created = self
                    .device
                    .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
                    .map_err(failed("create a semaphore"))
                    .and_then(|acquired| {
                        frame.acquired = acquired;
                        self.device
                            .create_fence(
                                &vk::FenceCreateInfo::default()
                                    .flags(vk::FenceCreateFlags::SIGNALED),
                                None,
                            )
                            .map_err(failed("create a fence"))
                    });
                if let Ok(done) = &created {
                    frame.done = *done;
                }
                self.in_flight.frames.push(frame);
                created?;
            }
        }
        Ok(())
    }

    /// The index of a type of memory that the processor sees, coherent, among `allowed`.
    fn host_memory(&self, allowed: u32) -> Option<u32> {
        let wanted = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        (0..self.memory.memory_type_count).find(|&index| {
            allowed & (1 << index) != 0
                && self.memory.memory_types[index as usize]
                    .property_flags
                    .contains(wanted)
        })
    }

    /// A buffer of `capacity` points, mapped, bound to the descriptor set of the frame `frame`.
    fn create_points(&self, frame: usize, capacity: usize) -> Result<Points, Error> {
        let bytes = (capacity * size_of::<Point>()) as vk::DeviceSize;
        // SAFETY: the device lives; the buffer and its memory are destroyed on every failure
        // after their creation; the frame that the descriptor set serves is idle, since its fence
        // was waited on.
        unsafe {
            let buffer = self
                .device
                .create_buffer(
                    &vk::BufferCreateInfo::default()
                        .size(bytes)
                        .usage(vk::BufferUsageFlags::STORAGE_BUFFER)
                        .sharing_mode(vk::SharingMode::EXCLUSIVE),
                    None,
                )
                .map_err(failed("create a buffer of points"))?;
            let requirements = self.device.get_buffer_memory_requirements(buffer);
            let Some(memory_type) = self.host_memory(requirements.memory_type_bits) else {
                self.device.destroy_buffer(buffer, None);
                return Err(Error(
                    "no memory of the graphics card that the processor writes".to_owned(),
                ));
            };
            let memory = match self.device.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(requirements.size)
                    .memory_type_index(memory_type),
                None,
            ) {
                Ok(memory) => memory,
                Err(result) => {
                    self.device.destroy_buffer(buffer, None);
                    return Err(failed("allocate the memory of the points")(result));
                }
            };
            let mapped = self
                .device
                .bind_buffer_memory(buffer, memory, 0)
                .and_then(|()| {
                    self.device
                        .map_memory(memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty())
                });
            let mapped = match mapped {
                Ok(mapped) => mapped.cast::<Point>(),
                Err(result) => {
                    self.device.destroy_buffer(buffer, None);
                    self.device.free_memory(memory, None);
                    return Err(failed("map the memory of the points")(result));
                }
            };
            let buffers = [vk::DescriptorBufferInfo::default()
                .buffer(buffer)
                .offset(0)
                .range(vk::WHOLE_SIZE)];
            let writes = [vk::WriteDescriptorSet::default()
                .dst_set(self.in_flight.frames[frame].descriptor_set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                .buffer_info(&buffers)];
            self.device.update_descriptor_sets(&writes, &[]);
            Ok(Points {
                buffer,
                memory,
                mapped,
                capacity,
            })
        }
    }

    pub(super) fn destroy_points(&self, points: Points) {
        // SAFETY: the frame that used the buffer is idle; the memory is mapped once.
        unsafe {
            self.device.unmap_memory(points.memory);
            self.device.destroy_buffer(points.buffer, None);
            self.device.free_memory(points.memory, None);
        }
    }

    /// Draws a frame, and presents it: true once presented, false when the frame gave up its
    /// turn, its fence or an image not ready within `PATIENCE`, or a window with no area.
    pub(super) fn draw(
        &mut self,
        base: &Base,
        drawing: &Drawing,
        size: PhysicalSize<u32>,
    ) -> Result<bool, Error> {
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        self.free_presented()?;
        if self.presentation.stale || self.presentation.size != size {
            self.recreate_swapchain(base, size)?;
        }
        if self.presentation.swapchain.handle == vk::SwapchainKHR::null() {
            return Ok(false);
        }
        let index = self.in_flight.next;
        let (done, acquired) = (
            self.in_flight.frames[index].done,
            self.in_flight.frames[index].acquired,
        );
        if done == vk::Fence::null() || acquired == vk::Semaphore::null() {
            return Err(Error(
                "a frame lost its fence or its semaphore in an earlier failure".to_owned(),
            ));
        }
        // SAFETY: the fence belongs to the device and was submitted, or is signalled.
        match unsafe {
            self.device
                .wait_for_fences(&[done], true, nanoseconds(PATIENCE))
        } {
            Ok(()) => {}
            Err(vk::Result::TIMEOUT) => return Ok(false),
            Err(result) => return Err(failed("wait for a frame")(result)),
        }
        if self.presentation.retired_free_after == Some(index) {
            self.presentation.retired_free_after = None;
            self.free_retired();
        }
        // SAFETY: the swapchain and the semaphore live; the semaphore is unsignalled, since the
        // submission that waited on it is done, as its fence shows. A timeout leaves it so.
        let acquisition = unsafe {
            self.presentation.swapchains.acquire_next_image(
                self.presentation.swapchain.handle,
                nanoseconds(PATIENCE),
                acquired,
                vk::Fence::null(),
            )
        };
        let image = match acquisition {
            Ok((image, suboptimal)) => {
                self.presentation.stale |= suboptimal;
                image
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.presentation.stale = true;
                return Ok(false);
            }
            Err(vk::Result::TIMEOUT | vk::Result::NOT_READY) => return Ok(false),
            Err(result) => return Err(failed("acquire an image to draw")(result)),
        };
        // The first image presented, acquired again: once the submission that waits on this
        // acquisition is done, so is that first presentation, and the retired swapchains may go.
        if self.presentation.maintenance.is_none()
            && self.presentation.first_presented == Some(image)
            && !self.presentation.retired.is_empty()
        {
            self.presentation.retired_free_after = Some(index);
        }
        let packed = packed(drawing);
        if let Err(error) = self.submit(index, image, &packed) {
            return Err(self.abandon(index, error));
        }
        self.present(image)?;
        self.in_flight.next = (index + 1) % FRAMES_IN_FLIGHT;
        Ok(true)
    }

    /// Writes the points, records and submits the frame `index` to draw the image `image`. The
    /// fence goes down only right before the submission, so that a frame that fails before it
    /// leaves its fence signalled; a failed submission gets a new fence, signalled.
    fn submit(&mut self, index: usize, image: u32, packed: &Packed) -> Result<(), Error> {
        self.write_points(index, &packed.points)?;
        self.record(index, image, &packed.lines, packed.bodies)?;
        let frame = &self.in_flight.frames[index];
        let wait = [frame.acquired];
        let stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let commands = [frame.commands];
        let rendered = [self.presentation.swapchain.rendered[image as usize]];
        let submits = [vk::SubmitInfo::default()
            .wait_semaphores(&wait)
            .wait_dst_stage_mask(&stages)
            .command_buffers(&commands)
            .signal_semaphores(&rendered)];
        let done = frame.done;
        // SAFETY: the fence is signalled, and no submission uses it.
        unsafe { self.device.reset_fences(&[done]) }.map_err(failed("reset a fence"))?;
        // SAFETY: the command buffer is recorded; the semaphores and the fence live.
        let submitted = unsafe { self.device.queue_submit(self.queue, &submits, done) };
        if let Err(result) = submitted {
            // A failed submission leaves the fence as it was, unsignalled and in no submission.
            // SAFETY: the device lives; no submission uses the old fence.
            unsafe {
                let fence = self.device.create_fence(
                    &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                    None,
                );
                self.device.destroy_fence(done, None);
                self.in_flight.frames[index].done = fence.unwrap_or_default();
            }
            return Err(failed("submit a frame")(result));
        }
        Ok(())
    }

    /// After a frame failed between its acquisition and its submission: its semaphore of
    /// acquisition is signalled, or will be, and nothing waits on it. It is never used again: a
    /// new one replaces it, and the swapchain, which keeps the image, is made again.
    fn abandon(&mut self, index: usize, error: Error) -> Error {
        self.presentation.stale = true;
        let frame = &mut self.in_flight.frames[index];
        self.in_flight.stranded.push(frame.acquired);
        // SAFETY: the device lives.
        match unsafe {
            self.device
                .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
        } {
            Ok(semaphore) => {
                frame.acquired = semaphore;
                error
            }
            Err(result) => {
                frame.acquired = vk::Semaphore::null();
                Error(format!(
                    "{error}; then {}",
                    failed("create a semaphore")(result)
                ))
            }
        }
    }

    /// Copies the points into the buffer of the frame `index`, which grows to hold them.
    fn write_points(&mut self, index: usize, points: &[Point]) -> Result<(), Error> {
        if points.is_empty() {
            return Ok(());
        }
        let capacity = self.in_flight.frames[index]
            .points
            .as_ref()
            .map_or(0, |buffer| buffer.capacity);
        if capacity < points.len() {
            if let Some(old) = self.in_flight.frames[index].points.take() {
                self.destroy_points(old);
            }
            let capacity = points.len().max(FIRST_CAPACITY).next_power_of_two();
            self.in_flight.frames[index].points = Some(self.create_points(index, capacity)?);
        }
        if let Some(buffer) = &self.in_flight.frames[index].points {
            // SAFETY: the memory is mapped, coherent, holds `capacity` points at least as many as
            // `points`, and the card no longer reads it, since the fence of the frame was waited
            // on. `Point` has no padding byte (src/layout.rs).
            unsafe {
                std::ptr::copy_nonoverlapping(points.as_ptr(), buffer.mapped, points.len());
            }
        }
        Ok(())
    }

    /// Records the frame `index` into its command buffer, for the image `image`: the strips of
    /// the trail, `lines`, then the squares of the `bodies` last points.
    fn record(
        &self,
        index: usize,
        image: u32,
        lines: &[(u32, u32)],
        bodies: (u32, u32),
    ) -> Result<(), Error> {
        let frame = &self.in_flight.frames[index];
        let extent = self.presentation.swapchain.extent;
        let (width, height) = (extent.width as f32, extent.height as f32);
        // The square [-1, 1]² of the view fits the shorter side of the window, and north points
        // up, whereas the axis y of clip coordinates points down.
        let side = width.min(height);
        let to_clip = [[side / width, 0.0], [0.0, -side / height]];
        let clip_per_pixel = [2.0 / width, 2.0 / height];
        let clear = [vk::ClearValue {
            color: vk::ClearColorValue {
                float32: BACKGROUND,
            },
        }];
        let area = vk::Rect2D::default().extent(extent);
        let viewport = vk::Viewport::default()
            .width(width)
            .height(height)
            .max_depth(1.0);
        // SAFETY: the command buffer belongs to the frame, whose fence was waited on; every
        // handle that the commands name lives until the fence signals again.
        unsafe {
            self.device
                .reset_command_buffer(frame.commands, vk::CommandBufferResetFlags::empty())
                .map_err(failed("reset a command buffer"))?;
            self.device
                .begin_command_buffer(
                    frame.commands,
                    &vk::CommandBufferBeginInfo::default()
                        .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                )
                .map_err(failed("begin a command buffer"))?;
            self.device.cmd_begin_render_pass(
                frame.commands,
                &vk::RenderPassBeginInfo::default()
                    .render_pass(self.pipelines.render_pass)
                    .framebuffer(self.presentation.swapchain.framebuffers[image as usize])
                    .render_area(area)
                    .clear_values(&clear),
                vk::SubpassContents::INLINE,
            );
            if frame.points.is_some() {
                self.device.cmd_set_viewport(frame.commands, 0, &[viewport]);
                self.device.cmd_set_scissor(frame.commands, 0, &[area]);
                self.device.cmd_bind_descriptor_sets(
                    frame.commands,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.pipelines.pipeline_layout,
                    0,
                    &[frame.descriptor_set],
                    &[],
                );
                let draws = [(self.pipelines.lines, 0), (self.pipelines.squares, 1)];
                for (pipeline, squares) in draws {
                    let constants = Frame {
                        to_clip,
                        clip_per_pixel,
                        squares,
                    };
                    self.device.cmd_bind_pipeline(
                        frame.commands,
                        vk::PipelineBindPoint::GRAPHICS,
                        pipeline,
                    );
                    self.device.cmd_push_constants(
                        frame.commands,
                        self.pipelines.pipeline_layout,
                        vk::ShaderStageFlags::VERTEX,
                        0,
                        // `Frame` has no padding byte (src/layout.rs).
                        std::slice::from_raw_parts(
                            (&raw const constants).cast::<u8>(),
                            size_of::<Frame>(),
                        ),
                    );
                    if squares == 0 {
                        for &(first, count) in lines {
                            self.device.cmd_draw(frame.commands, count, 1, first, 0);
                        }
                    } else {
                        let (first, count) = bodies;
                        // Six vertices, two triangles, for each body.
                        self.device
                            .cmd_draw(frame.commands, 6 * count, 1, 6 * first, 0);
                    }
                }
            }
            self.device.cmd_end_render_pass(frame.commands);
            self.device
                .end_command_buffer(frame.commands)
                .map_err(failed("end a command buffer"))?;
        }
        Ok(())
    }
}
