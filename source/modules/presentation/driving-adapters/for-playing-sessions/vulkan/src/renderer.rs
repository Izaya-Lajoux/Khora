//! Draws the drawing of a view in a window through Vulkan, with ash, a thin binding that marks
//! every call unsafe (ADR 0025).
//!
//! One instance, one surface for the window, one device with one queue that draws and presents,
//! one swapchain that follows the size of the window, and one render pass of one subpass. Vulkan
//! 1.0 and a render pass, rather than the dynamic rendering of Vulkan 1.3, so that any driver of
//! Vulkan runs it, its translation over Direct3D 12 in Windows Subsystem for Linux included: one
//! pass gains nothing from dynamic rendering. The vertex shader reads the points from a storage
//! buffer by their index, the trail as strips of lines and the bodies as squares (src/layout.rs).
//! Two frames may be in flight, each with its command buffer, its buffer of points, its semaphore
//! and its fence: Vulkan Guide, frames in flight,
//! <https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/03_Frames_in_flight.html>.
//!
//! A frame waits for the card and for the presentation engine for a tenth of a second at most,
//! then gives up its turn: a window that the window system hides may keep its images, and the
//! loop of events must go on meanwhile.
//!
//! A debug build enables the validation layers of Khronos, with the validation of
//! synchronisation, when the loader finds them, and prints what they report on the standard
//! error; a release build never asks for them. Every failure of a call of Vulkan returns an
//! `Error`, but in a drop, which cannot return one and destroys what it holds regardless. Every
//! object is destroyed in the reverse order of its creation, once the device is idle, as the
//! specification requires:
//! <https://docs.vulkan.org/spec/latest/chapters/fundamentals.html#fundamentals-objectmodel-lifetime>.

use crate::layout::{FRAGMENT_SHADER, Frame, Point, VERTEX_SHADER, colour, words};
use ash::vk;
use presentation_driving_port_for_playing_sessions::Drawing;
use std::ffi::{CStr, c_void};
use std::fmt;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use winit::dpi::PhysicalSize;
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::Window;

/// The frames that the processor may record while the graphics card draws the previous ones.
const FRAMES_IN_FLIGHT: usize = 2;

/// The validation layers of Khronos: <https://github.com/KhronosGroup/Vulkan-ValidationLayers>.
const VALIDATION_LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// The points that a buffer of points holds at first: 4 096 rows of trail of two bodies, the
/// capacity of the trail of the simulation, and the bodies.
const FIRST_CAPACITY: usize = 2 * 4_096 + 64;

/// How long a frame waits for its fence or for an image before it gives up its turn: the refresh
/// of the window, in src/lib.rs.
const PATIENCE: Duration = Duration::from_millis(100);

/// How long a drop waits for the presentations still pending, before it destroys their objects.
const PATIENCE_AT_THE_END: Duration = Duration::from_secs(1);

/// The colour of the background, in linear values: the night.
const BACKGROUND: [f32; 4] = [0.002, 0.002, 0.006, 1.0];

// The heaviest body, its trail, then the other bodies and their trail: radius in pixels, colour.
// The colours are linear values, 8 bits each, red first, which the shader writes as they are to
// an image in sRGB, which encodes them as it stores them (ADR 0034): the sRGB colours
// (255, 214, 120), a warm white, and (140, 190, 255), a pale blue, decoded by the transfer
// function of sRGB, as the test `the_colours_are_the_srgb_colours_decoded` checks. Alpha is
// linear in both.
const HEAVIEST_BODY: (f32, u32) = (7.0, colour(255, 171, 48, 255));
const HEAVIEST_TRAIL: u32 = colour(255, 171, 48, 110);
const OTHER_BODY: (f32, u32) = (4.0, colour(67, 131, 255, 255));
const OTHER_TRAIL: u32 = colour(67, 131, 255, 170);

/// Why the window cannot draw: what failed, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// The error of a call of Vulkan made to `during`.
fn failed(during: &'static str) -> impl Fn(vk::Result) -> Error {
    move |result| Error(format!("Vulkan could not {during}: {result}"))
}

/// A duration in nanoseconds, as Vulkan takes a timeout.
fn nanoseconds(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

/// Whether the validation layers check the calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Validation {
    Off,
    /// When the loader finds them, as in a debug build.
    Wanted,
    /// Or no renderer, and every message kept for the caller, as in a test.
    Required,
}

/// How a renderer starts.
#[derive(Clone, Copy, Debug)]
struct Settings {
    validation: Validation,
    /// Whether it uses `VK_EXT_swapchain_maintenance1` when the device offers it.
    maintenance: bool,
    /// Whether it ranks a processor that emulates a graphics card, such as lavapipe, first.
    processor_first: bool,
}

/// Draws in one window, which must outlive it.
pub struct Renderer {
    // The fields drop in their sequence: the device and what it made before the instance.
    gpu: Gpu,
    base: Base,
}

impl Renderer {
    /// Prepares the drawing in `window`, from the loader of Vulkan to the swapchain.
    pub fn new(window: &Window) -> Result<Self, Error> {
        let display = window
            .display_handle()
            .map_err(|error| Error(format!("no display for Vulkan: {error}")))?
            .as_raw();
        let handle = window
            .window_handle()
            .map_err(|error| Error(format!("no window for Vulkan: {error}")))?
            .as_raw();
        let settings = Settings {
            validation: if cfg!(debug_assertions) {
                Validation::Wanted
            } else {
                Validation::Off
            },
            maintenance: true,
            processor_first: false,
        };
        Self::with(Target::Window(display, handle), settings)
    }

    fn with(target: Target, settings: Settings) -> Result<Self, Error> {
        let base = Base::new(target, settings)?;
        let gpu = Gpu::new(&base, settings)?;
        Ok(Self { gpu, base })
    }

    /// Draws `drawing` in the window, whose area is now `size`, and presents it: true once it
    /// presented, false when it gave up its turn. A window with no area draws nothing.
    pub fn draw(&mut self, drawing: &Drawing, size: PhysicalSize<u32>) -> Result<bool, Error> {
        self.gpu.draw(&self.base, drawing, size)
    }

    /// Makes the swapchain again at the next frame, as when the window shows again.
    pub fn restored(&mut self) {
        self.gpu.stale = true;
    }
}

/// What the surface shows in.
enum Target {
    Window(RawDisplayHandle, RawWindowHandle),
    /// No window: the images go nowhere, through the same frames, `VK_EXT_headless_surface`.
    #[cfg(all(test, target_os = "linux"))]
    Headless,
}

/// The instance, its messenger of validation and the surface of the window.
struct Base {
    // The loader stays open as long as the instance: ash closes it when the entry drops.
    entry: ash::Entry,
    instance: ash::Instance,
    messenger: Option<(ash::ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
    /// What the validation layers reported, when the caller keeps it.
    messages: Option<Arc<Mutex<Vec<String>>>>,
    surfaces: ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical_device: vk::PhysicalDevice,
    queue_family: u32,
    /// Whether the instance enables the extensions that `VK_EXT_swapchain_maintenance1` needs.
    maintenance: bool,
}

/// The instance extension of the surfaces of `target`.
fn surface_extension(target: &Target) -> Result<&'static CStr, Error> {
    match target {
        Target::Window(RawDisplayHandle::Windows(_), _) => Ok(ash::khr::win32_surface::NAME),
        Target::Window(RawDisplayHandle::Xlib(_), _) => Ok(ash::khr::xlib_surface::NAME),
        Target::Window(RawDisplayHandle::Xcb(_), _) => Ok(ash::khr::xcb_surface::NAME),
        Target::Window(RawDisplayHandle::Wayland(_), _) => Ok(ash::khr::wayland_surface::NAME),
        Target::Window(other, _) => Err(Error(format!(
            "no surface of Vulkan for this window system: {other:?}"
        ))),
        #[cfg(all(test, target_os = "linux"))]
        Target::Headless => Ok(ash::ext::headless_surface::NAME),
    }
}

/// The instance extensions that `VK_EXT_swapchain_maintenance1` of the device requires:
/// <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_EXT_swapchain_maintenance1.html>
const MAINTENANCE_EXTENSIONS: [&CStr; 3] = [
    ash::khr::get_physical_device_properties2::NAME,
    ash::khr::get_surface_capabilities2::NAME,
    ash::ext::surface_maintenance1::NAME,
];

/// Prints what the validation layers report, on the standard error, and keeps it in the vector
/// that `messages` points to, if any. It never panics, since a panic cannot cross into the
/// loader: a failed write is lost.
unsafe extern "system" fn report(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    kind: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    messages: *mut c_void,
) -> vk::Bool32 {
    // SAFETY: the loader passes data valid for the call, or null:
    // https://docs.vulkan.org/spec/latest/chapters/debugging.html#VkDebugUtilsMessengerCallbackDataEXT
    let message = unsafe { data.as_ref().and_then(|data| data.message_as_c_str()) }
        .map_or_else(String::new, |message| {
            message.to_string_lossy().into_owned()
        });
    let line = format!("vulkan {severity:?} {kind:?}: {message}");
    let _ = writeln!(std::io::stderr(), "{line}");
    // SAFETY: the pointer is null, or the one of the vector of `Base`, which outlives the
    // messenger.
    if let Some(messages) = unsafe { messages.cast::<Mutex<Vec<String>>>().as_ref() }
        && let Ok(mut messages) = messages.lock()
    {
        messages.push(line);
    }
    vk::FALSE
}

impl Base {
    fn new(target: Target, settings: Settings) -> Result<Self, Error> {
        // SAFETY: the loader is the one of the system; its entry points stay valid while
        // `entry` lives, which `Base` keeps as long as the instance.
        let entry = unsafe { ash::Entry::load() }
            .map_err(|error| Error(format!("no Vulkan loader: {error}")))?;
        let validated = settings.validation != Validation::Off;
        // SAFETY: the entry is loaded; the calls read properties into owned vectors.
        let (layers, extensions) = unsafe {
            (
                entry
                    .enumerate_instance_layer_properties()
                    .map_err(failed("list its layers"))?,
                entry
                    .enumerate_instance_extension_properties(None)
                    .map_err(failed("list its extensions"))?,
            )
        };
        let has_layer = layers
            .iter()
            .any(|layer| layer.layer_name_as_c_str() == Ok(VALIDATION_LAYER));
        let validated = validated && has_layer;
        // The extensions of the layer, among them the one that turns on the validation of
        // synchronisation.
        let layer_extensions = if validated {
            // SAFETY: the entry is loaded, and the layer exists.
            unsafe { entry.enumerate_instance_extension_properties(Some(VALIDATION_LAYER)) }
                .map_err(failed("list the extensions of its validation layers"))?
        } else {
            Vec::new()
        };
        let offers = |list: &[vk::ExtensionProperties], name: &CStr| {
            list.iter()
                .any(|extension| extension.extension_name_as_c_str() == Ok(name))
        };
        let has_extension = |name: &CStr| offers(&extensions, name);
        let mut enabled_extensions = vec![ash::khr::surface::NAME, surface_extension(&target)?];
        for extension in &enabled_extensions {
            if !has_extension(extension) {
                return Err(Error(format!(
                    "the Vulkan loader lacks the extension {}",
                    extension.to_string_lossy()
                )));
            }
        }
        let messages = validated && has_extension(ash::ext::debug_utils::NAME);
        if messages {
            enabled_extensions.push(ash::ext::debug_utils::NAME);
        }
        let synchronisation =
            validated && offers(&layer_extensions, ash::ext::validation_features::NAME);
        if synchronisation {
            enabled_extensions.push(ash::ext::validation_features::NAME);
        }
        match (settings.validation, validated, messages && synchronisation) {
            (Validation::Required, _, false) => {
                return Err(Error(
                    "the validation layers, their messages or their validation of \
                     synchronisation are missing: set VK_LAYER_PATH, as the development shell \
                     does"
                        .to_owned(),
                ));
            }
            (Validation::Wanted, false, _) => {
                eprintln!("vulkan: no validation layers: drawing without them");
            }
            (Validation::Wanted, true, true) => {
                eprintln!("vulkan: drawing under the validation layers, synchronisation included");
            }
            (Validation::Wanted, true, false) => {
                eprintln!(
                    "vulkan: drawing under the validation layers, without their messages or their \
                     validation of synchronisation"
                );
            }
            _ => {}
        }
        let maintenance = settings.maintenance
            && MAINTENANCE_EXTENSIONS
                .iter()
                .all(|extension| has_extension(extension));
        if maintenance {
            enabled_extensions.extend(MAINTENANCE_EXTENSIONS);
        }
        let enabled_layers = if validated {
            vec![VALIDATION_LAYER.as_ptr()]
        } else {
            Vec::new()
        };
        let extension_pointers: Vec<_> = enabled_extensions
            .iter()
            .map(|name| name.as_ptr())
            .collect();
        let application = vk::ApplicationInfo::default()
            .application_name(c"Khôra")
            .api_version(vk::API_VERSION_1_0);
        // https://docs.vulkan.org/guide/latest/synchronization.html#_validation
        let enabled_validation = [vk::ValidationFeatureEnableEXT::SYNCHRONIZATION_VALIDATION];
        let mut validation_features =
            vk::ValidationFeaturesEXT::default().enabled_validation_features(&enabled_validation);
        let mut create_info = vk::InstanceCreateInfo::default()
            .application_info(&application)
            .enabled_layer_names(&enabled_layers)
            .enabled_extension_names(&extension_pointers);
        if synchronisation {
            create_info = create_info.push_next(&mut validation_features);
        }
        // SAFETY: every name and structure that the create information points to lives through
        // the call.
        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(failed("create its instance"))?;
        let surfaces = ash::khr::surface::Instance::new(&entry, &instance);
        let mut base = Self {
            entry,
            instance,
            messenger: None,
            messages: (settings.validation == Validation::Required)
                .then(|| Arc::new(Mutex::new(Vec::new()))),
            surfaces,
            surface: vk::SurfaceKHR::null(),
            physical_device: vk::PhysicalDevice::null(),
            queue_family: 0,
            maintenance,
        };
        // From here, an error drops `base`, which destroys what it holds.
        if messages {
            let debug_utils = ash::ext::debug_utils::Instance::new(&base.entry, &base.instance);
            let kept = base
                .messages
                .as_ref()
                .map_or(std::ptr::null_mut(), |messages| {
                    Arc::as_ptr(messages).cast_mut().cast::<c_void>()
                });
            let create_info = vk::DebugUtilsMessengerCreateInfoEXT::default()
                .message_severity(
                    vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                        | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
                )
                .message_type(
                    vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                        | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                        | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
                )
                .pfn_user_callback(Some(report))
                .user_data(kept);
            // SAFETY: the instance enables the extension; `report` lives as long as the program,
            // and the vector that `kept` points to as long as `base`, which destroys the
            // messenger first.
            let messenger = unsafe { debug_utils.create_debug_utils_messenger(&create_info, None) }
                .map_err(failed("create its messenger of validation"))?;
            base.messenger = Some((debug_utils, messenger));
        }
        base.surface = base.create_surface(target)?;
        (base.physical_device, base.queue_family) = base.pick_physical_device(settings)?;
        Ok(base)
    }

    /// The surface of the window, built by hand from its raw handles, for Win32, Xlib, Xcb and
    /// Wayland: <https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html>.
    fn create_surface(&self, target: Target) -> Result<vk::SurfaceKHR, Error> {
        let (entry, instance) = (&self.entry, &self.instance);
        let created = match target {
            Target::Window(RawDisplayHandle::Windows(_), RawWindowHandle::Win32(window)) => {
                let create_info = vk::Win32SurfaceCreateInfoKHR::default()
                    .hinstance(window.hinstance.map_or(0, std::num::NonZeroIsize::get))
                    .hwnd(window.hwnd.get());
                let surfaces = ash::khr::win32_surface::Instance::new(entry, instance);
                // SAFETY: the handles of the window stay valid while the window lives, and the
                // window outlives the renderer.
                unsafe { surfaces.create_win32_surface(&create_info, None) }
            }
            Target::Window(RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(window)) => {
                let create_info = vk::XlibSurfaceCreateInfoKHR::default()
                    .dpy(
                        display
                            .display
                            .map_or(std::ptr::null_mut(), std::ptr::NonNull::as_ptr),
                    )
                    .window(window.window);
                let surfaces = ash::khr::xlib_surface::Instance::new(entry, instance);
                // SAFETY: as for Win32.
                unsafe { surfaces.create_xlib_surface(&create_info, None) }
            }
            Target::Window(RawDisplayHandle::Xcb(display), RawWindowHandle::Xcb(window)) => {
                let create_info = vk::XcbSurfaceCreateInfoKHR::default()
                    .connection(
                        display
                            .connection
                            .map_or(std::ptr::null_mut(), std::ptr::NonNull::as_ptr),
                    )
                    .window(window.window.get());
                let surfaces = ash::khr::xcb_surface::Instance::new(entry, instance);
                // SAFETY: as for Win32.
                unsafe { surfaces.create_xcb_surface(&create_info, None) }
            }
            Target::Window(
                RawDisplayHandle::Wayland(display),
                RawWindowHandle::Wayland(window),
            ) => {
                let create_info = vk::WaylandSurfaceCreateInfoKHR::default()
                    .display(display.display.as_ptr())
                    .surface(window.surface.as_ptr());
                let surfaces = ash::khr::wayland_surface::Instance::new(entry, instance);
                // SAFETY: as for Win32.
                unsafe { surfaces.create_wayland_surface(&create_info, None) }
            }
            Target::Window(display, handle) => {
                return Err(Error(format!(
                    "no surface of Vulkan for this window: {display:?}, {handle:?}"
                )));
            }
            #[cfg(all(test, target_os = "linux"))]
            Target::Headless => {
                let surfaces = ash::ext::headless_surface::Instance::new(entry, instance);
                // SAFETY: the instance enables the extension.
                unsafe {
                    surfaces
                        .create_headless_surface(&vk::HeadlessSurfaceCreateInfoEXT::default(), None)
                }
            }
        };
        created.map_err(failed("create the surface of the window"))
    }

    /// The device that draws, with the family of its queue that draws and presents to the
    /// surface: a device that the swapchain extension serves and that offers a format of
    /// `surface_format`, a discrete card first, then an integrated one, then any other, such as a
    /// processor that emulates one; that processor first for `processor_first`.
    fn pick_physical_device(&self, settings: Settings) -> Result<(vk::PhysicalDevice, u32), Error> {
        // SAFETY: the instance lives; each call reads properties of a device that it lists.
        unsafe {
            let devices = self
                .instance
                .enumerate_physical_devices()
                .map_err(failed("list the graphics cards"))?;
            let mut candidates = Vec::new();
            let mut refused = Vec::new();
            for device in devices {
                let extensions = self
                    .instance
                    .enumerate_device_extension_properties(device)
                    .map_err(failed("list the extensions of a graphics card"))?;
                let swaps = extensions.iter().any(|extension| {
                    extension.extension_name_as_c_str() == Ok(ash::khr::swapchain::NAME)
                });
                let families = self
                    .instance
                    .get_physical_device_queue_family_properties(device);
                let mut family = None;
                for (index, properties) in (0..).zip(&families) {
                    let presents = self
                        .surfaces
                        .get_physical_device_surface_support(device, index, self.surface)
                        .map_err(failed("ask whether a graphics card presents to the window"))?;
                    if presents && properties.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                        family = Some(index);
                        break;
                    }
                }
                let formats = self
                    .surfaces
                    .get_physical_device_surface_formats(device, self.surface)
                    .map_err(failed("list the formats of the surface"))?;
                let properties = self.instance.get_physical_device_properties(device);
                let name = properties.device_name_as_c_str().map_or_else(
                    |_| "a graphics card".to_owned(),
                    |name| name.to_string_lossy().into_owned(),
                );
                match (swaps, family, surface_format(&formats)) {
                    (false, _, _) => refused.push(format!("{name}: no swapchain")),
                    (_, None, _) => refused.push(format!("{name}: no queue presents to it")),
                    (_, _, None) => refused.push(format!(
                        "{name}: none of its formats is 8 bits of sRGB, {formats:?}"
                    )),
                    (true, Some(family), Some(_)) => {
                        let rank = match properties.device_type {
                            vk::PhysicalDeviceType::CPU if settings.processor_first => 0,
                            vk::PhysicalDeviceType::DISCRETE_GPU => 1,
                            vk::PhysicalDeviceType::INTEGRATED_GPU => 2,
                            _ => 3,
                        };
                        candidates.push((rank, device, family));
                    }
                }
            }
            candidates
                .into_iter()
                .min_by_key(|(rank, _, _)| *rank)
                .map(|(_, device, family)| (device, family))
                .ok_or_else(|| {
                    Error(format!(
                        "no graphics card of Vulkan draws and presents to this window: [{}]",
                        refused.join("; ")
                    ))
                })
        }
    }

    /// The name of the device, for the log.
    fn device_name(&self) -> String {
        // SAFETY: the instance lives and lists the device.
        let properties = unsafe {
            self.instance
                .get_physical_device_properties(self.physical_device)
        };
        properties.device_name_as_c_str().map_or_else(
            |_| "a graphics card".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        // SAFETY: the device and the swapchain are gone, since `Renderer` drops `Gpu` first; each
        // handle was made by this instance, and a null one is never destroyed.
        unsafe {
            if self.surface != vk::SurfaceKHR::null() {
                self.surfaces.destroy_surface(self.surface, None);
            }
            if let Some((debug_utils, messenger)) = self.messenger.take() {
                debug_utils.destroy_debug_utils_messenger(messenger, None);
            }
            self.instance.destroy_instance(None);
        }
    }
}

/// The images of the swapchain, their views and framebuffers, and the semaphore that each image
/// waits on before it is presented: one per image, rather than per frame in flight, since the
/// presentation engine may still hold the semaphore of an image that it has not shown yet. The
/// semaphore of an image serves again once the image is acquired again, and the submission that
/// waited on that acquisition is done: Vulkan Guide, swapchain semaphore reuse,
/// <https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html>.
#[derive(Default)]
struct Swapchain {
    handle: vk::SwapchainKHR,
    extent: vk::Extent2D,
    views: Vec<vk::ImageView>,
    framebuffers: Vec<vk::Framebuffer>,
    rendered: Vec<vk::Semaphore>,
    /// With `VK_EXT_swapchain_maintenance1`, the fences of the presentations not yet seen done.
    presenting: Vec<vk::Fence>,
}

/// A storage buffer of points that the processor writes and the card reads, mapped for good.
struct Points {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    mapped: *mut Point,
    capacity: usize,
}

/// What one frame in flight records into and waits on.
struct FrameInFlight {
    commands: vk::CommandBuffer,
    acquired: vk::Semaphore,
    done: vk::Fence,
    descriptor_set: vk::DescriptorSet,
    points: Option<Points>,
}

/// The device and everything that it made.
struct Gpu {
    device: ash::Device,
    swapchains: ash::khr::swapchain::Device,
    queue: vk::Queue,
    memory: vk::PhysicalDeviceMemoryProperties,
    format: vk::SurfaceFormatKHR,
    render_pass: vk::RenderPass,
    descriptor_set_layout: vk::DescriptorSetLayout,
    pipeline_layout: vk::PipelineLayout,
    /// The strips of lines of the trail, then the squares of the bodies.
    lines: vk::Pipeline,
    squares: vk::Pipeline,
    descriptor_pool: vk::DescriptorPool,
    command_pool: vk::CommandPool,
    frames: Vec<FrameInFlight>,
    swapchain: Swapchain,
    /// The swapchains that a new one replaced, with the semaphores that their presentations may
    /// still wait on: they go once those presentations are done.
    retired: Vec<Swapchain>,
    /// Whether each presentation signals a fence, `VK_EXT_swapchain_maintenance1`.
    maintenance: bool,
    /// The fences of presentation that are free, unsignalled.
    free_fences: Vec<vk::Fence>,
    /// Without `VK_EXT_swapchain_maintenance1`: the image of the first presentation of the
    /// swapchain, and the frame in flight whose fence shows that presentation done.
    first_presented: Option<u32>,
    retired_free_after: Option<usize>,
    /// Semaphores of acquisition that a failed frame left signalled, never waited on: they are
    /// never used again, and go with the device.
    stranded: Vec<vk::Semaphore>,
    /// The swapchain no longer matches the surface, and is made again before the next frame.
    stale: bool,
    /// The size of the window when the swapchain was last made: another size makes it again.
    size: PhysicalSize<u32>,
    next: usize,
}

/// The format of the images: 8 bits by channel in sRGB, so that the image encodes the linear
/// values that the shader writes (ADR 0034); `None` when the surface offers none.
fn surface_format(formats: &[vk::SurfaceFormatKHR]) -> Option<vk::SurfaceFormatKHR> {
    formats
        .iter()
        .find(|format| {
            matches!(
                format.format,
                vk::Format::B8G8R8A8_SRGB | vk::Format::R8G8B8A8_SRGB
            ) && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        })
        .copied()
}

/// Whether the device offers `VK_EXT_swapchain_maintenance1` and its feature.
fn offers_maintenance(base: &Base) -> Result<bool, Error> {
    if !base.maintenance {
        return Ok(false);
    }
    // SAFETY: the instance lives and lists the device; it enables the extension that reads the
    // features through a chain, whose structures live through the call.
    unsafe {
        let extensions = base
            .instance
            .enumerate_device_extension_properties(base.physical_device)
            .map_err(failed("list the extensions of a graphics card"))?;
        if !extensions.iter().any(|extension| {
            extension.extension_name_as_c_str() == Ok(ash::ext::swapchain_maintenance1::NAME)
        }) {
            return Ok(false);
        }
        let properties2 =
            ash::khr::get_physical_device_properties2::Instance::new(&base.entry, &base.instance);
        let mut maintenance = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default();
        {
            let mut features =
                vk::PhysicalDeviceFeatures2KHR::default().push_next(&mut maintenance);
            properties2.get_physical_device_features2(base.physical_device, &mut features);
        }
        Ok(maintenance.swapchain_maintenance1 == vk::TRUE)
    }
}

impl Gpu {
    fn new(base: &Base, settings: Settings) -> Result<Self, Error> {
        let maintenance = settings.maintenance && offers_maintenance(base)?;
        let priorities = [1.0];
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(base.queue_family)
            .queue_priorities(&priorities)];
        let mut extensions = vec![ash::khr::swapchain::NAME.as_ptr()];
        let mut features = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default()
            .swapchain_maintenance1(true);
        let mut create_info = vk::DeviceCreateInfo::default().queue_create_infos(&queues);
        if maintenance {
            extensions.push(ash::ext::swapchain_maintenance1::NAME.as_ptr());
            create_info = create_info.push_next(&mut features);
        }
        let create_info = create_info.enabled_extension_names(&extensions);
        // SAFETY: the physical device and its family come from the instance; the names, the
        // priorities and the features live through the calls.
        let (device, formats, memory) = unsafe {
            let formats = base
                .surfaces
                .get_physical_device_surface_formats(base.physical_device, base.surface)
                .map_err(failed("list the formats of the surface"))?;
            (
                base.instance
                    .create_device(base.physical_device, &create_info, None)
                    .map_err(failed("create its device"))?,
                formats,
                base.instance
                    .get_physical_device_memory_properties(base.physical_device),
            )
        };
        let format = surface_format(&formats);
        let mut gpu = Self {
            swapchains: ash::khr::swapchain::Device::new(&base.instance, &device),
            // SAFETY: the device has one queue in that family.
            queue: unsafe { device.get_device_queue(base.queue_family, 0) },
            device,
            memory,
            format: format.unwrap_or_default(),
            render_pass: vk::RenderPass::null(),
            descriptor_set_layout: vk::DescriptorSetLayout::null(),
            pipeline_layout: vk::PipelineLayout::null(),
            lines: vk::Pipeline::null(),
            squares: vk::Pipeline::null(),
            descriptor_pool: vk::DescriptorPool::null(),
            command_pool: vk::CommandPool::null(),
            frames: Vec::new(),
            swapchain: Swapchain::default(),
            retired: Vec::new(),
            maintenance,
            free_fences: Vec::new(),
            first_presented: None,
            retired_free_after: None,
            stranded: Vec::new(),
            stale: true,
            size: PhysicalSize::default(),
            next: 0,
        };
        // From here, an error drops `gpu`, which destroys what it holds.
        if format.is_none() {
            return Err(Error(format!(
                "the surface no longer offers 8 bits of sRGB: {formats:?}"
            )));
        }
        eprintln!(
            "vulkan: drawing on {}, in {:?}{}",
            base.device_name(),
            gpu.format.format,
            if maintenance {
                ", with fences of presentation (VK_EXT_swapchain_maintenance1)"
            } else {
                ", without fences of presentation (the fallback)"
            }
        );
        gpu.create_render_pass()?;
        gpu.create_pipelines()?;
        gpu.create_frames(base.queue_family)?;
        Ok(gpu)
    }

    /// One subpass that clears the image and leaves it ready to present.
    fn create_render_pass(&mut self) -> Result<(), Error> {
        let attachments = [vk::AttachmentDescription::default()
            .format(self.format.format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)];
        let colour_attachments = [vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
        let subpasses = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&colour_attachments)];
        // The image that the semaphore of acquisition guards is written only once acquired:
        // https://docs.vulkan.org/guide/latest/synchronization_examples.html#swapchain-image-acquire-and-present
        let dependencies = [vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
        let create_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpasses)
            .dependencies(&dependencies);
        // SAFETY: the device lives; the descriptions live through the call.
        self.render_pass = unsafe { self.device.create_render_pass(&create_info, None) }
            .map_err(failed("create its render pass"))?;
        Ok(())
    }

    /// The layouts and the two pipelines, which share the shaders: strips of lines and triangles.
    fn create_pipelines(&mut self) -> Result<(), Error> {
        let bindings = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX)];
        let push_constants = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(size_of::<Frame>() as u32)];
        let vertex_words = words(VERTEX_SHADER)
            .ok_or_else(|| Error("the vertex shader is no SPIR-V".to_owned()))?;
        let fragment_words = words(FRAGMENT_SHADER)
            .ok_or_else(|| Error("the fragment shader is no SPIR-V".to_owned()))?;
        // SAFETY: the device lives; every description lives through its call; the modules are
        // destroyed once the pipelines that use them exist.
        unsafe {
            self.descriptor_set_layout = self
                .device
                .create_descriptor_set_layout(
                    &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                    None,
                )
                .map_err(failed("create its layout of descriptors"))?;
            let set_layouts = [self.descriptor_set_layout];
            self.pipeline_layout = self
                .device
                .create_pipeline_layout(
                    &vk::PipelineLayoutCreateInfo::default()
                        .set_layouts(&set_layouts)
                        .push_constant_ranges(&push_constants),
                    None,
                )
                .map_err(failed("create its pipeline layout"))?;
            let vertex = self
                .device
                .create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&vertex_words),
                    None,
                )
                .map_err(failed("load the vertex shader"))?;
            let fragment = self.device.create_shader_module(
                &vk::ShaderModuleCreateInfo::default().code(&fragment_words),
                None,
            );
            let pipelines = fragment
                .map_err(failed("load the fragment shader"))
                .and_then(|fragment| {
                    let pipelines = self.create_pipelines_with(vertex, fragment);
                    self.device.destroy_shader_module(fragment, None);
                    pipelines
                });
            self.device.destroy_shader_module(vertex, None);
            [self.lines, self.squares] = pipelines?;
        }
        Ok(())
    }

    fn create_pipelines_with(
        &self,
        vertex: vk::ShaderModule,
        fragment: vk::ShaderModule,
    ) -> Result<[vk::Pipeline; 2], Error> {
        let stages = [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vertex)
                .name(c"main"),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(fragment)
                .name(c"main"),
        ];
        // The shader reads its points from the buffer: no vertex attribute.
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
        let assemblies = [
            vk::PrimitiveTopology::LINE_STRIP,
            vk::PrimitiveTopology::TRIANGLE_LIST,
        ]
        .map(|topology| vk::PipelineInputAssemblyStateCreateInfo::default().topology(topology));
        // One viewport and one scissor, set at each frame to the size of the swapchain.
        let viewport = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let rasterization = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        // Blending by the alpha of the source, so that the trail lies under the bodies.
        let blends = [vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ZERO)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blends);
        let create_infos = assemblies.each_ref().map(|assembly| {
            vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(assembly)
                .viewport_state(&viewport)
                .rasterization_state(&rasterization)
                .multisample_state(&multisample)
                .color_blend_state(&blend)
                .dynamic_state(&dynamic)
                .layout(self.pipeline_layout)
                .render_pass(self.render_pass)
                .subpass(0)
        });
        // SAFETY: the device, the layout, the render pass and the modules live; the descriptions
        // live through the call. A pipeline made before a failure is destroyed.
        unsafe {
            match self.device.create_graphics_pipelines(
                vk::PipelineCache::null(),
                &create_infos,
                None,
            ) {
                Ok(pipelines) => match <[vk::Pipeline; 2]>::try_from(pipelines) {
                    Ok(pipelines) => Ok(pipelines),
                    Err(pipelines) => {
                        for pipeline in pipelines {
                            self.device.destroy_pipeline(pipeline, None);
                        }
                        Err(Error("Vulkan made other than two pipelines".to_owned()))
                    }
                },
                Err((pipelines, result)) => {
                    for pipeline in pipelines {
                        self.device.destroy_pipeline(pipeline, None);
                    }
                    Err(failed("create its pipelines")(result))
                }
            }
        }
    }

    /// The command buffers, the descriptor sets and the synchronisation of the frames in flight.
    fn create_frames(&mut self, queue_family: u32) -> Result<(), Error> {
        let sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(FRAMES_IN_FLIGHT as u32)];
        // SAFETY: the device and the layout live; each description lives through its call.
        unsafe {
            self.descriptor_pool = self
                .device
                .create_descriptor_pool(
                    &vk::DescriptorPoolCreateInfo::default()
                        .max_sets(FRAMES_IN_FLIGHT as u32)
                        .pool_sizes(&sizes),
                    None,
                )
                .map_err(failed("create its pool of descriptors"))?;
            self.command_pool = self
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
                        .command_pool(self.command_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(FRAMES_IN_FLIGHT as u32),
                )
                .map_err(failed("allocate its command buffers"))?;
            let set_layouts = [self.descriptor_set_layout; FRAMES_IN_FLIGHT];
            let descriptor_sets = self
                .device
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(self.descriptor_pool)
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
                self.frames.push(frame);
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
                .dst_set(self.frames[frame].descriptor_set)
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

    fn destroy_points(&self, points: Points) {
        // SAFETY: the frame that used the buffer is idle; the memory is mapped once.
        unsafe {
            self.device.unmap_memory(points.memory);
            self.device.destroy_buffer(points.buffer, None);
            self.device.free_memory(points.memory, None);
        }
    }

    /// Destroys the framebuffers, views, semaphores and fences of the swapchain, and the
    /// swapchain itself.
    fn destroy_swapchain(&self, swapchain: Swapchain) {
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
                self.swapchains.destroy_swapchain(swapchain.handle, None);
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
            self.retired.push(swapchain);
        }
    }

    /// Frees the fences of the presentations done, and destroys the retired swapchains whose
    /// presentations are all done, with `VK_EXT_swapchain_maintenance1`, whose fences tell:
    /// Vulkan Guide, swapchain semaphore reuse,
    /// <https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html>. Without it, `draw`
    /// frees them by the fallback of the guide.
    fn free_presented(&mut self) -> Result<(), Error> {
        if !self.maintenance {
            return Ok(());
        }
        let mut done = Vec::new();
        let mut still = Vec::new();
        for fence in std::mem::take(&mut self.swapchain.presenting) {
            // SAFETY: the fence belongs to the device.
            let signalled = unsafe { self.device.get_fence_status(fence) };
            match signalled {
                Ok(true) => done.push(fence),
                Ok(false) => still.push(fence),
                Err(result) => {
                    self.swapchain.presenting = [still, vec![fence], done].concat();
                    return Err(failed("read a fence of presentation")(result));
                }
            }
        }
        self.swapchain.presenting = still;
        let mut kept = Vec::new();
        for swapchain in std::mem::take(&mut self.retired) {
            // SAFETY: the fences belong to the device.
            let finished = swapchain.presenting.iter().try_fold(true, |all, &fence| {
                unsafe { self.device.get_fence_status(fence) }.map(|signalled| all && signalled)
            });
            match finished {
                Ok(true) => {
                    let Swapchain {
                        handle,
                        rendered,
                        presenting,
                        ..
                    } = swapchain;
                    done.extend(presenting);
                    self.destroy_swapchain(Swapchain {
                        handle,
                        rendered,
                        ..Swapchain::default()
                    });
                }
                Ok(false) => kept.push(swapchain),
                Err(result) => {
                    kept.push(swapchain);
                    self.retired.append(&mut kept);
                    self.free_fences.append(&mut done);
                    return Err(failed("read a fence of presentation")(result));
                }
            }
        }
        self.retired = kept;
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
            self.free_fences.append(&mut done);
        }
        Ok(())
    }

    /// Destroys every retired swapchain: without `VK_EXT_swapchain_maintenance1`, once the first
    /// presentation of the current swapchain is done, the presentations of the earlier ones are,
    /// as the fallback of the sample of Khronos does:
    /// <https://github.com/KhronosGroup/Vulkan-Samples/tree/main/samples/api/swapchain_recreation>.
    fn free_retired(&mut self) {
        for swapchain in std::mem::take(&mut self.retired) {
            self.destroy_swapchain(swapchain);
        }
    }

    /// Makes the swapchain again for the size `size` of the window: none while the window has
    /// no area, as when it is minimised, and then it stays stale, to be made at the next frame.
    fn recreate_swapchain(&mut self, base: &Base, size: PhysicalSize<u32>) -> Result<(), Error> {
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
        let old = std::mem::take(&mut self.swapchain);
        let old_handle = old.handle;
        self.first_presented = None;
        self.retired_free_after = None;
        if extent.width == 0 || extent.height == 0 {
            self.retire(old);
            self.stale = true;
            return Ok(());
        }
        let made = self.create_swapchain(base, &capabilities, extent, old_handle);
        self.retire(old);
        self.swapchain = made?;
        self.stale = false;
        self.size = size;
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
            self.swapchains
                .create_swapchain(&create_info, None)
                .map_err(failed("create its swapchain"))
                .and_then(|handle| {
                    swapchain.handle = handle;
                    self.swapchains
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
                                    .render_pass(self.render_pass)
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

    /// Draws a frame, and presents it: true once presented, false when the frame gave up its
    /// turn, its fence or an image not ready within `PATIENCE`, or a window with no area.
    fn draw(
        &mut self,
        base: &Base,
        drawing: &Drawing,
        size: PhysicalSize<u32>,
    ) -> Result<bool, Error> {
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        self.free_presented()?;
        if self.stale || self.size != size {
            self.recreate_swapchain(base, size)?;
        }
        if self.swapchain.handle == vk::SwapchainKHR::null() {
            return Ok(false);
        }
        let index = self.next;
        let (done, acquired) = (self.frames[index].done, self.frames[index].acquired);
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
        if self.retired_free_after == Some(index) {
            self.retired_free_after = None;
            self.free_retired();
        }
        // SAFETY: the swapchain and the semaphore live; the semaphore is unsignalled, since the
        // submission that waited on it is done, as its fence shows. A timeout leaves it so.
        let acquisition = unsafe {
            self.swapchains.acquire_next_image(
                self.swapchain.handle,
                nanoseconds(PATIENCE),
                acquired,
                vk::Fence::null(),
            )
        };
        let image = match acquisition {
            Ok((image, suboptimal)) => {
                self.stale |= suboptimal;
                image
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.stale = true;
                return Ok(false);
            }
            Err(vk::Result::TIMEOUT | vk::Result::NOT_READY) => return Ok(false),
            Err(result) => return Err(failed("acquire an image to draw")(result)),
        };
        // The first image presented, acquired again: once the submission that waits on this
        // acquisition is done, so is that first presentation, and the retired swapchains may go.
        if !self.maintenance && self.first_presented == Some(image) && !self.retired.is_empty() {
            self.retired_free_after = Some(index);
        }
        let packed = packed(drawing);
        if let Err(error) = self.submit(index, image, &packed) {
            return Err(self.abandon(index, error));
        }
        self.present(image)?;
        self.next = (index + 1) % FRAMES_IN_FLIGHT;
        Ok(true)
    }

    /// Writes the points, records and submits the frame `index` to draw the image `image`. The
    /// fence goes down only right before the submission, so that a frame that fails before it
    /// leaves its fence signalled; a failed submission gets a new fence, signalled.
    fn submit(&mut self, index: usize, image: u32, packed: &Packed) -> Result<(), Error> {
        self.write_points(index, &packed.points)?;
        self.record(index, image, &packed.lines, packed.bodies)?;
        let frame = &self.frames[index];
        let wait = [frame.acquired];
        let stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let commands = [frame.commands];
        let rendered = [self.swapchain.rendered[image as usize]];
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
                self.frames[index].done = fence.unwrap_or_default();
            }
            return Err(failed("submit a frame")(result));
        }
        Ok(())
    }

    /// After a frame failed between its acquisition and its submission: its semaphore of
    /// acquisition is signalled, or will be, and nothing waits on it. It is never used again: a
    /// new one replaces it, and the swapchain, which keeps the image, is made again.
    fn abandon(&mut self, index: usize, error: Error) -> Error {
        self.stale = true;
        let frame = &mut self.frames[index];
        self.stranded.push(frame.acquired);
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

    /// Presents the image `image`, once its semaphore is signalled, with a fence that tells when
    /// the presentation is done, with `VK_EXT_swapchain_maintenance1`.
    fn present(&mut self, image: u32) -> Result<(), Error> {
        let fence = if self.maintenance {
            match self.free_fences.pop() {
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
        let rendered = [self.swapchain.rendered[image as usize]];
        let swapchains = [self.swapchain.handle];
        let images = [image];
        let fences = [fence];
        let mut fenced = vk::SwapchainPresentFenceInfoEXT::default().fences(&fences);
        let mut present = vk::PresentInfoKHR::default()
            .wait_semaphores(&rendered)
            .swapchains(&swapchains)
            .image_indices(&images);
        if self.maintenance {
            present = present.push_next(&mut fenced);
        }
        // SAFETY: the image was acquired, and the semaphore is signalled by the submission; the
        // fence is unsignalled, and no presentation uses it.
        let presented = unsafe { self.swapchains.queue_present(self.queue, &present) };
        // An image out of date is still presented, its semaphore waited on and its fence
        // signalled: https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#vkQueuePresentKHR
        if self.maintenance {
            self.swapchain.presenting.push(fence);
        }
        match presented {
            Ok(suboptimal) => self.stale |= suboptimal,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.stale = true,
            Err(result) => return Err(failed("present a frame")(result)),
        }
        self.first_presented.get_or_insert(image);
        Ok(())
    }

    /// Copies the points into the buffer of the frame `index`, which grows to hold them.
    fn write_points(&mut self, index: usize, points: &[Point]) -> Result<(), Error> {
        if points.is_empty() {
            return Ok(());
        }
        let capacity = self.frames[index]
            .points
            .as_ref()
            .map_or(0, |buffer| buffer.capacity);
        if capacity < points.len() {
            if let Some(old) = self.frames[index].points.take() {
                self.destroy_points(old);
            }
            let capacity = points.len().max(FIRST_CAPACITY).next_power_of_two();
            self.frames[index].points = Some(self.create_points(index, capacity)?);
        }
        if let Some(buffer) = &self.frames[index].points {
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
        let frame = &self.frames[index];
        let extent = self.swapchain.extent;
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
                    .render_pass(self.render_pass)
                    .framebuffer(self.swapchain.framebuffers[image as usize])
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
                    self.pipeline_layout,
                    0,
                    &[frame.descriptor_set],
                    &[],
                );
                let draws = [(self.lines, 0), (self.squares, 1)];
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
                        self.pipeline_layout,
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

/// The points of a drawing, as the buffer of points holds them.
#[derive(Debug, PartialEq)]
struct Packed {
    /// The trail first, line after line, then the bodies.
    points: Vec<Point>,
    /// The first point and the count of each line.
    lines: Vec<(u32, u32)>,
    /// The first point and the count of the bodies.
    bodies: (u32, u32),
}

/// The points of a drawing. The presentation has framed and rounded the positions: this only
/// packs them with a colour and a radius.
fn packed(drawing: &Drawing) -> Packed {
    let mut points = Vec::new();
    let mut lines = Vec::new();
    let first = |points: &Vec<Point>| u32::try_from(points.len()).unwrap_or(u32::MAX);
    for line in &drawing.trail {
        let start = first(&points);
        let colour = if line.heaviest {
            HEAVIEST_TRAIL
        } else {
            OTHER_TRAIL
        };
        points.extend(line.points.iter().map(|&position| Point {
            position,
            radius: 0.0,
            colour,
        }));
        lines.push((start, first(&points) - start));
    }
    let start = first(&points);
    points.extend(drawing.bodies.iter().map(|body| {
        let (radius, colour) = if body.heaviest {
            HEAVIEST_BODY
        } else {
            OTHER_BODY
        };
        Point {
            position: body.position,
            radius,
            colour,
        }
    }));
    let bodies = (start, first(&points) - start);
    Packed {
        points,
        lines,
        bodies,
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        // SAFETY: once the device is idle, no submission uses what it made; with
        // `VK_EXT_swapchain_maintenance1`, once the fences of the presentations are signalled, no
        // presentation does, and the drop waits for them a second at most, rather than hang the
        // closing of the window. Without it, nothing tells when the presentations are done: the
        // swapchains go once the device is idle, the end that the guide leaves to the device.
        // Each handle was made by this device, and destroying a null handle does nothing:
        // https://docs.vulkan.org/spec/latest/chapters/fundamentals.html#fundamentals-validusage-handles
        unsafe {
            let _ = self.device.device_wait_idle();
            let swapchain = std::mem::take(&mut self.swapchain);
            let mut swapchains = std::mem::take(&mut self.retired);
            swapchains.push(swapchain);
            let presenting: Vec<vk::Fence> = swapchains
                .iter()
                .flat_map(|swapchain| swapchain.presenting.iter().copied())
                .collect();
            if !presenting.is_empty() {
                let _ = self.device.wait_for_fences(
                    &presenting,
                    true,
                    nanoseconds(PATIENCE_AT_THE_END),
                );
            }
            for swapchain in swapchains {
                self.destroy_swapchain(swapchain);
            }
            for fence in std::mem::take(&mut self.free_fences) {
                self.device.destroy_fence(fence, None);
            }
            for semaphore in std::mem::take(&mut self.stranded) {
                self.device.destroy_semaphore(semaphore, None);
            }
            for frame in std::mem::take(&mut self.frames) {
                if let Some(points) = frame.points {
                    self.destroy_points(points);
                }
                self.device.destroy_fence(frame.done, None);
                self.device.destroy_semaphore(frame.acquired, None);
            }
            self.device.destroy_command_pool(self.command_pool, None);
            self.device
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.device.destroy_pipeline(self.squares, None);
            self.device.destroy_pipeline(self.lines, None);
            self.device
                .destroy_pipeline_layout(self.pipeline_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.descriptor_set_layout, None);
            self.device.destroy_render_pass(self.render_pass, None);
            self.device.destroy_device(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use presentation_driving_port_for_playing_sessions::{DrawnBody, DrawnLine};

    /// The trail comes first, line after line, then the bodies, each line and the bodies with
    /// their first point and their count, the positions as the presentation placed them.
    #[test]
    fn a_drawing_packs_its_trail_then_its_bodies() {
        let drawing = Drawing {
            bodies: vec![
                DrawnBody {
                    position: [0.0, 0.0],
                    heaviest: true,
                },
                DrawnBody {
                    position: [0.5, -0.25],
                    heaviest: false,
                },
            ],
            trail: vec![
                DrawnLine {
                    points: vec![[0.0, 0.0], [0.0, 0.0]],
                    heaviest: true,
                },
                DrawnLine {
                    points: vec![[0.1, 0.2], [0.3, 0.4], [0.5, -0.25]],
                    heaviest: false,
                },
            ],
        };
        let Packed {
            points,
            lines,
            bodies,
        } = packed(&drawing);
        assert_eq!(lines, [(0, 2), (2, 3)]);
        assert_eq!(bodies, (5, 2));
        let positions: Vec<[f32; 2]> = points.iter().map(|point| point.position).collect();
        assert_eq!(
            positions,
            [
                [0.0, 0.0],
                [0.0, 0.0],
                [0.1, 0.2],
                [0.3, 0.4],
                [0.5, -0.25],
                [0.0, 0.0],
                [0.5, -0.25]
            ]
        );
        assert_eq!(points[5].radius, HEAVIEST_BODY.0);
        assert_eq!(points[6].colour, OTHER_BODY.1);
    }

    /// An 8-bit value of sRGB, decoded to a linear 8-bit value by the transfer function of sRGB,
    /// IEC 61966-2-1: <https://www.color.org/chardata/rgb/srgb.xalter>.
    fn linear(encoded: u8) -> u8 {
        let encoded = f64::from(encoded) / 255.0;
        let linear = if encoded <= 0.040_45 {
            encoded / 12.92
        } else {
            ((encoded + 0.055) / 1.055).powf(2.4)
        };
        // A value of [0, 255] after rounding, which `as` keeps.
        (linear * 255.0).round() as u8
    }

    /// The colours are linear values, the sRGB colours that their comment names decoded; alpha
    /// stays as it is.
    #[test]
    fn the_colours_are_the_srgb_colours_decoded() {
        let decoded = |[red, green, blue]: [u8; 3], alpha| {
            colour(linear(red), linear(green), linear(blue), alpha)
        };
        assert_eq!(HEAVIEST_BODY.1, decoded([255, 214, 120], 255));
        assert_eq!(HEAVIEST_TRAIL, decoded([255, 214, 120], 110));
        assert_eq!(OTHER_BODY.1, decoded([140, 190, 255], 255));
        assert_eq!(OTHER_TRAIL, decoded([140, 190, 255], 170));
    }
}

/// The frames as a window draws them, through lavapipe, the processor of Mesa that emulates a
/// graphics card, on a surface with no window, `VK_EXT_headless_surface`, under the validation
/// layers with the validation of synchronisation: any message fails the test. Linux only: under
/// Wine, which runs the tests of the target Windows, there is no Vulkan, and these tests do not
/// exist there rather than pass.
#[cfg(all(test, target_os = "linux"))]
mod on_linux_through_lavapipe {
    use super::*;
    use presentation_driving_port_for_playing_sessions::{DrawnBody, DrawnLine};

    /// A drawing of two bodies and a trail of a few hundred points.
    fn drawing() -> Drawing {
        let points: Vec<[f32; 2]> = (0..400_u16)
            .map(|step| {
                let angle = f32::from(step) / 400.0 * std::f32::consts::TAU;
                [0.9 * angle.cos(), 0.6 * angle.sin()]
            })
            .collect();
        let last = points[points.len() - 1];
        Drawing {
            bodies: vec![
                DrawnBody {
                    position: [0.0, 0.0],
                    heaviest: true,
                },
                DrawnBody {
                    position: last,
                    heaviest: false,
                },
            ],
            trail: vec![DrawnLine {
                points,
                heaviest: false,
            }],
        }
    }

    /// Draws frames at three sizes, the swapchain made again between them, and an area of
    /// none, then drops the renderer: every frame presents, and the validation layers report
    /// nothing.
    fn frames_draw_with_no_message(maintenance: bool) {
        let mut renderer = Renderer::with(
            Target::Headless,
            Settings {
                validation: Validation::Required,
                maintenance,
                processor_first: true,
            },
        )
        .expect("lavapipe and the validation layers of the development shell");
        assert_eq!(
            renderer.gpu.maintenance, maintenance,
            "fences of presentation"
        );
        let messages = Arc::clone(
            renderer
                .base
                .messages
                .as_ref()
                .expect("the messages are kept"),
        );
        let drawing = drawing();
        let sizes = [(640, 480), (800, 600), (0, 0), (640, 480)];
        let (mut presented, mut most_retired) = (0, 0);
        for (width, height) in sizes {
            if width == 0 {
                renderer.restored();
            }
            for frame in 0..8 {
                most_retired = most_retired.max(renderer.gpu.retired.len());
                let drew = renderer
                    .draw(&drawing, PhysicalSize::new(width, height))
                    .unwrap_or_else(|error| panic!("frame {frame} at {width}×{height}: {error}"));
                presented += usize::from(drew);
                let reported = messages.lock().expect("messages").clone();
                assert_eq!(
                    reported,
                    Vec::<String>::new(),
                    "frame {frame} at {width}×{height}"
                );
            }
            // The swapchains that a new one replaced go once their presentations are done.
            if width != 0 {
                assert!(
                    renderer.gpu.retired.is_empty(),
                    "retired at {width}×{height}"
                );
            }
        }
        drop(renderer);
        assert_eq!(
            *messages.lock().expect("messages"),
            Vec::<String>::new(),
            "at the end"
        );
        assert_eq!(presented, 3 * 8, "every frame with an area presents");
        assert!(most_retired > 0, "a swapchain was replaced");
    }

    #[test]
    fn on_linux_frames_draw_with_fences_of_presentation_and_no_message_of_validation() {
        frames_draw_with_no_message(true);
    }

    #[test]
    fn on_linux_frames_draw_by_the_fallback_without_fences_and_no_message_of_validation() {
        frames_draw_with_no_message(false);
    }
}
