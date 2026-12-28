//! The swapchain and its presentation, which a new size of the window, or a surface that no
//! longer matches, replaces: the swapchain, the views and the framebuffers of its images, the
//! semaphore that each image waits on before it is presented, and the presentation itself. A
//! replaced swapchain is retired until its presentations are done, which the fences of
//! `swapchain_maintenance1` tell, or, without that extension, the fallback of the sample
//! of Khronos.

use super::device::{Base, Gpu};
use super::{Error, failed};
use ash::vk;
use std::ffi::CStr;
use winit::dpi::PhysicalSize;

/// The images of the swapchain, their views and framebuffers, and the semaphore that each image
/// waits on before it is presented: one per image, rather than per frame in flight, since the
/// presentation engine may still hold the semaphore of an image that it has not shown yet. The
/// semaphore of an image serves again once the image is acquired again, and the submission that
/// waited on that acquisition is done: Vulkan Guide, swapchain semaphore reuse,
/// <https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html>.
#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) struct Swapchain {
    pub(super) handle: vk::SwapchainKHR,
    pub(super) extent: vk::Extent2D,
    views: Vec<vk::ImageView>,
    pub(super) framebuffers: Vec<vk::Framebuffer>,
    pub(super) rendered: Vec<vk::Semaphore>,
    /// With `swapchain_maintenance1`, the fences of the presentations not yet seen done.
    pub(super) presenting: Vec<vk::Fence>,
}

/// The swapchain of the window, those that it replaced, and the state of their presentation.
pub(super) struct Presentation {
    pub(super) swapchains: ash::khr::swapchain::Device,
    pub(super) swapchain: Swapchain,
    /// The swapchains that a new one replaced, with the semaphores that their presentations may
    /// still wait on: they go once those presentations are done.
    pub(super) retired: Vec<Swapchain>,
    /// The name of `swapchain_maintenance1` that the device enables, by which each presentation
    /// signals a fence; `None` for the fallback.
    pub(super) maintenance: Option<&'static CStr>,
    /// The fences of presentation that are free, unsignalled.
    pub(super) free_fences: Vec<vk::Fence>,
    /// Without `swapchain_maintenance1`: the image of the first presentation of the
    /// swapchain, and the frame in flight whose fence shows that presentation done.
    pub(super) first_presented: Option<u32>,
    pub(super) retired_free_after: Option<usize>,
    /// The swapchain no longer matches the surface, and is made again before the next frame.
    pub(super) stale: bool,
    /// The size of the window when the swapchain was last made: another size makes it again.
    pub(super) size: PhysicalSize<u32>,
}

impl Presentation {
    /// No swapchain yet: it is stale, and made at the first frame.
    pub(super) fn new(
        swapchains: ash::khr::swapchain::Device,
        maintenance: Option<&'static CStr>,
    ) -> Self {
        Self {
            swapchains,
            swapchain: Swapchain::default(),
            retired: Vec::new(),
            maintenance,
            free_fences: Vec::new(),
            first_presented: None,
            retired_free_after: None,
            stale: true,
            size: PhysicalSize::default(),
        }
    }
}

impl Gpu {
    /// Destroys the framebuffers, views, semaphores and fences of the swapchain, and the
    /// swapchain itself.
    pub(super) fn destroy_swapchain(&self, swapchain: Swapchain) {
        // SAFETY: no submission uses the framebuffers or the views, since every caller waits for
        // the device first, and no presentation uses the semaphores or the fences, or the
        // swapchain, since every caller saw them done or gives up waiting for good, in a drop.
        unsafe {
            for framebuffer in swapchain.framebuffers {
                self.device.destroy_framebuffer(framebuffer, None);
            }
            for view in swapchain.views {
                self.device.destroy_image_view(view, None);
            }
            for semaphore in swapchain.rendered {
                self.device.destroy_semaphore(semaphore, None);
            }
            for fence in swapchain.presenting {
                self.device.destroy_fence(fence, None);
            }
            if swapchain.handle != vk::SwapchainKHR::null() {
                self.presentation
                    .swapchains
                    .destroy_swapchain(swapchain.handle, None);
            }
        }
    }

    /// Sets the swapchain aside, once the device is idle: its framebuffers and views go now, but
    /// its presentations may still wait on its semaphores, so the swapchain and its semaphores go
    /// only once they are seen done, by `free_retired`.
    fn retire(&mut self, mut swapchain: Swapchain) {
        // SAFETY: the device is idle, since every caller waits for it first: no submission uses
        // the framebuffers or the views, which the presentation engine never reads.
        unsafe {
            for framebuffer in swapchain.framebuffers.drain(..) {
                self.device.destroy_framebuffer(framebuffer, None);
            }
            for view in swapchain.views.drain(..) {
                self.device.destroy_image_view(view, None);
            }
        }
        if swapchain.handle != vk::SwapchainKHR::null() {
            self.presentation.retired.push(swapchain);
        }
    }

    /// Frees the fences of the presentations done, and destroys the retired swapchains whose
    /// presentations are all done, with `swapchain_maintenance1`, whose fences tell:
    /// Vulkan Guide, swapchain semaphore reuse,
    /// <https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html>. Without it, `draw`
    /// frees them by the fallback of the guide. A fence that cannot be read changes nothing, as
    /// `sort_presented` tells.
    pub(super) fn free_presented(&mut self) -> Result<(), Error> {
        if self.presentation.maintenance.is_none() {
            return Ok(());
        }
        let device = &self.device;
        let (mut done, finished) = sort_presented(
            &mut self.presentation.swapchain,
            &mut self.presentation.retired,
            // SAFETY: the fences belong to the device.
            |fence| unsafe { device.get_fence_status(fence) },
        )
        .map_err(failed("read a fence of presentation"))?;
        for swapchain in finished {
            self.destroy_swapchain(swapchain);
        }
        if !done.is_empty() {
            // SAFETY: the fences are signalled, and no presentation uses them any more.
            let reset = unsafe { self.device.reset_fences(&done) };
            if let Err(result) = reset {
                // A fence whose reset failed is never used again: it goes now.
                for fence in done {
                    // SAFETY: as above.
                    unsafe { self.device.destroy_fence(fence, None) };
                }
                return Err(failed("reset a fence of presentation")(result));
            }
            self.presentation.free_fences.append(&mut done);
        }
        Ok(())
    }

    /// Destroys every retired swapchain: without `swapchain_maintenance1`, once the first
    /// presentation of the current swapchain is done, the presentations of the earlier ones are,
    /// as the fallback of the sample of Khronos does:
    /// <https://github.com/KhronosGroup/Vulkan-Samples/tree/main/samples/api/swapchain_recreation>.
    pub(super) fn free_retired(&mut self) {
        for swapchain in std::mem::take(&mut self.presentation.retired) {
            self.destroy_swapchain(swapchain);
        }
    }

    /// Makes the swapchain again for the size `size` of the window: none while the window has
    /// no area, as when it is minimised, and then it stays stale, to be made at the next frame.
    pub(super) fn recreate_swapchain(
        &mut self,
        base: &Base,
        size: PhysicalSize<u32>,
    ) -> Result<(), Error> {
        // SAFETY: the device lives; once it is idle, no submission uses the old swapchain.
        unsafe { self.device.device_wait_idle() }.map_err(failed("wait for its device"))?;
        // SAFETY: the surface lives as long as `base`.
        let capabilities = unsafe {
            base.surfaces
                .get_physical_device_surface_capabilities(base.physical_device, base.surface)
        }
        .map_err(failed("read the capabilities of the surface"))?;
        // The surface gives its own extent, or u32::MAX when the swapchain decides:
        // https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#VkSurfaceCapabilitiesKHR
        // `max` then `min` rather than `clamp`, which would panic on bounds out of order.
        let extent = if capabilities.current_extent.width == u32::MAX {
            vk::Extent2D {
                width: size
                    .width
                    .max(capabilities.min_image_extent.width)
                    .min(capabilities.max_image_extent.width),
                height: size
                    .height
                    .max(capabilities.min_image_extent.height)
                    .min(capabilities.max_image_extent.height),
            }
        } else {
            capabilities.current_extent
        };
        let old = std::mem::take(&mut self.presentation.swapchain);
        let old_handle = old.handle;
        self.presentation.first_presented = None;
        self.presentation.retired_free_after = None;
        if extent.width == 0 || extent.height == 0 {
            self.retire(old);
            self.presentation.stale = true;
            return Ok(());
        }
        let made = self.create_swapchain(base, &capabilities, extent, old_handle);
        self.retire(old);
        self.presentation.swapchain = made?;
        self.presentation.stale = false;
        self.presentation.size = size;
        Ok(())
    }

    fn create_swapchain(
        &self,
        base: &Base,
        capabilities: &vk::SurfaceCapabilitiesKHR,
        extent: vk::Extent2D,
        old: vk::SwapchainKHR,
    ) -> Result<Swapchain, Error> {
        // One image more than the least, so that the card never waits for the presentation
        // engine to release one; a maximum of zero means none.
        let mut image_count = capabilities.min_image_count + 1;
        if capabilities.max_image_count > 0 {
            image_count = image_count.min(capabilities.max_image_count);
        }
        let composite_alpha = [
            vk::CompositeAlphaFlagsKHR::OPAQUE,
            vk::CompositeAlphaFlagsKHR::INHERIT,
            vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
            vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
        ]
        .into_iter()
        .find(|flag| capabilities.supported_composite_alpha.contains(*flag))
        .unwrap_or(vk::CompositeAlphaFlagsKHR::OPAQUE);
        // FIFO, the only mode that every implementation offers, waits for the vertical blank:
        // https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#VkPresentModeKHR
        let create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(base.surface)
            .min_image_count(image_count)
            .image_format(self.format.format)
            .image_color_space(self.format.color_space)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(capabilities.current_transform)
            .composite_alpha(composite_alpha)
            .present_mode(vk::PresentModeKHR::FIFO)
            .clipped(true)
            .old_swapchain(old);
        let mut swapchain = Swapchain {
            extent,
            ..Swapchain::default()
        };
        // SAFETY: the device and the surface live; a failure destroys what was made.
        let made = unsafe {
            self.presentation
                .swapchains
                .create_swapchain(&create_info, None)
                .map_err(failed("create its swapchain"))
                .and_then(|handle| {
                    swapchain.handle = handle;
                    self.presentation
                        .swapchains
                        .get_swapchain_images(handle)
                        .map_err(failed("list the images of its swapchain"))
                })
                .and_then(|images| {
                    for image in images {
                        let view = self
                            .device
                            .create_image_view(
                                &vk::ImageViewCreateInfo::default()
                                    .image(image)
                                    .view_type(vk::ImageViewType::TYPE_2D)
                                    .format(self.format.format)
                                    .subresource_range(
                                        vk::ImageSubresourceRange::default()
                                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                                            .level_count(1)
                                            .layer_count(1),
                                    ),
                                None,
                            )
                            .map_err(failed("create a view of an image"))?;
                        swapchain.views.push(view);
                        let attachments = [view];
                        let framebuffer = self
                            .device
                            .create_framebuffer(
                                &vk::FramebufferCreateInfo::default()
                                    .render_pass(self.pipelines.render_pass)
                                    .attachments(&attachments)
                                    .width(extent.width)
                                    .height(extent.height)
                                    .layers(1),
                                None,
                            )
                            .map_err(failed("create a framebuffer"))?;
                        swapchain.framebuffers.push(framebuffer);
                        let rendered = self
                            .device
                            .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
                            .map_err(failed("create a semaphore"))?;
                        swapchain.rendered.push(rendered);
                    }
                    Ok(())
                })
        };
        match made {
            Ok(()) => Ok(swapchain),
            Err(error) => {
                self.destroy_swapchain(swapchain);
                Err(error)
            }
        }
    }

    /// Presents the image `image`, once its semaphore is signalled, with a fence that tells when
    /// the presentation is done, with `swapchain_maintenance1`.
    pub(super) fn present(&mut self, image: u32) -> Result<(), Error> {
        let fence = if self.presentation.maintenance.is_some() {
            match self.presentation.free_fences.pop() {
                Some(fence) => fence,
                // SAFETY: the device lives.
                None => unsafe {
                    self.device
                        .create_fence(&vk::FenceCreateInfo::default(), None)
                        .map_err(failed("create a fence of presentation"))?
                },
            }
        } else {
            vk::Fence::null()
        };
        let rendered = [self.presentation.swapchain.rendered[image as usize]];
        let swapchains = [self.presentation.swapchain.handle];
        let images = [image];
        let fences = [fence];
        // The structure of EXT is the one of KHR: see `KHR_MAINTENANCE` in the module `device`.
        let mut fenced = vk::SwapchainPresentFenceInfoEXT::default().fences(&fences);
        let mut present = vk::PresentInfoKHR::default()
            .wait_semaphores(&rendered)
            .swapchains(&swapchains)
            .image_indices(&images);
        if self.presentation.maintenance.is_some() {
            present = present.push_next(&mut fenced);
        }
        // SAFETY: the image was acquired, and the semaphore is signalled by the submission; the
        // fence is unsignalled, and no presentation uses it.
        let presented = unsafe {
            self.presentation
                .swapchains
                .queue_present(self.queue, &present)
        };
        // An image out of date is still presented, its semaphore waited on and its fence
        // signalled: https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#vkQueuePresentKHR
        if self.presentation.maintenance.is_some() {
            self.presentation.swapchain.presenting.push(fence);
        }
        match presented {
            Ok(suboptimal) => self.presentation.stale |= suboptimal,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.presentation.stale = true,
            Err(result) => return Err(failed("present a frame")(result)),
        }
        self.presentation.first_presented.get_or_insert(image);
        Ok(())
    }
}

/// Sorts the presentations by their fences, which `signalled` reads: the fences of the current
/// swapchain seen done leave it, and the retired swapchains whose fences are all done leave the
/// retired ones, their fences with the others. Returns the fences done, signalled, to reset
/// before any use, and the swapchains finished, to destroy. Every fence is read before anything
/// moves, so that a fence that cannot be read changes nothing: every fence and every retired
/// swapchain stays where it was, to be read again, or destroyed by the drop of the device.
fn sort_presented(
    swapchain: &mut Swapchain,
    retired: &mut Vec<Swapchain>,
    mut signalled: impl FnMut(vk::Fence) -> Result<bool, vk::Result>,
) -> Result<(Vec<vk::Fence>, Vec<Swapchain>), vk::Result> {
    let current = swapchain
        .presenting
        .iter()
        .map(|&fence| signalled(fence))
        .collect::<Result<Vec<_>, _>>()?;
    let finished = retired
        .iter()
        .map(|old| {
            old.presenting
                .iter()
                .try_fold(true, |all, &fence| signalled(fence).map(|done| all && done))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut done = Vec::new();
    let mut still = Vec::new();
    for (fence, signalled) in std::mem::take(&mut swapchain.presenting)
        .into_iter()
        .zip(current)
    {
        if signalled {
            done.push(fence);
        } else {
            still.push(fence);
        }
    }
    swapchain.presenting = still;
    let mut kept = Vec::new();
    let mut gone = Vec::new();
    for (mut old, finished) in std::mem::take(retired).into_iter().zip(finished) {
        if finished {
            done.append(&mut old.presenting);
            gone.push(old);
        } else {
            kept.push(old);
        }
    }
    *retired = kept;
    Ok((done, gone))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ash::vk::Handle;

    fn fence(raw: u64) -> vk::Fence {
        vk::Fence::from_raw(raw)
    }

    fn swapchain(raw: u64, presenting: &[u64]) -> Swapchain {
        Swapchain {
            handle: vk::SwapchainKHR::from_raw(raw),
            presenting: presenting.iter().copied().map(fence).collect(),
            ..Swapchain::default()
        }
    }

    /// The fences 1 to 8: 2 and 4 still pending.
    fn read(fence: vk::Fence) -> Result<bool, vk::Result> {
        Ok(![2, 4].contains(&fence.as_raw()))
    }

    /// The fences done leave the current swapchain, and a retired swapchain goes, with its
    /// fences, only once all of them are done.
    #[test]
    fn the_presentations_seen_done_give_their_fences_and_their_swapchains() {
        let mut current = swapchain(10, &[1, 2, 3]);
        let mut retired = vec![swapchain(20, &[4, 6]), swapchain(30, &[7, 8])];
        let (done, gone) = sort_presented(&mut current, &mut retired, read).expect("read");
        assert_eq!(current, swapchain(10, &[2]));
        assert_eq!(retired, [swapchain(20, &[4, 6])]);
        assert_eq!(done, [1, 3, 7, 8].map(fence));
        assert_eq!(gone, [swapchain(30, &[])]);
    }

    /// A fence that cannot be read, in the current swapchain or in a retired one, before or
    /// after fences done: nothing moves, so no fence and no swapchain is lost, and no signalled
    /// fence leaves to be used again.
    #[test]
    fn a_fence_that_cannot_be_read_changes_nothing() {
        for broken in [1, 3, 6, 8] {
            let mut current = swapchain(10, &[1, 2, 3]);
            let mut retired = vec![swapchain(20, &[4, 6]), swapchain(30, &[7, 8])];
            let result = sort_presented(&mut current, &mut retired, |fence| {
                if fence.as_raw() == broken {
                    Err(vk::Result::ERROR_DEVICE_LOST)
                } else {
                    read(fence)
                }
            });
            assert_eq!(result, Err(vk::Result::ERROR_DEVICE_LOST), "fence {broken}");
            assert_eq!(current, swapchain(10, &[1, 2, 3]), "fence {broken}");
            assert_eq!(
                retired,
                [swapchain(20, &[4, 6]), swapchain(30, &[7, 8])],
                "fence {broken}"
            );
        }
    }
}
