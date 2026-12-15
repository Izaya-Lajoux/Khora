//! The instance and the device, which live as long as the renderer: the loader of Vulkan, the
//! instance and its messenger of validation, the surface of the window and the choice of the
//! graphics card in `Base`, then the device and its queue in `Gpu`. The drop of `Gpu` destroys
//! what the device made, which the modules `pipelines`, `frames_in_flight` and `swapchain` hold,
//! before the device; the drop of `Base` then destroys the surface, the messenger and the
//! instance.

use super::frames_in_flight::FramesInFlight;
use super::pipelines::Pipelines;
use super::swapchain::Presentation;
use super::{Error, Settings, Validation, failed, nanoseconds};
use ash::vk;
use std::ffi::{CStr, c_void};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use winit::raw_window_handle::{RawDisplayHandle, RawWindowHandle};

/// The validation layers of Khronos: <https://github.com/KhronosGroup/Vulkan-ValidationLayers>.
const VALIDATION_LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// How long a drop waits for the presentations still pending, before it destroys their objects.
const PATIENCE_AT_THE_END: Duration = Duration::from_secs(1);

/// What the surface shows in.
pub(super) enum Target {
    Window(RawDisplayHandle, RawWindowHandle),
    /// No window: the images go nowhere, through the same frames, `VK_EXT_headless_surface`.
    #[cfg(all(test, target_os = "linux"))]
    Headless,
}

/// The instance, its messenger of validation and the surface of the window.
pub(super) struct Base {
    // The loader stays open as long as the instance: ash closes it when the entry drops.
    entry: ash::Entry,
    instance: ash::Instance,
    messenger: Option<(ash::ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
    /// What the validation layers reported, when the caller keeps it.
    pub(super) messages: Option<Arc<Mutex<Vec<String>>>>,
    pub(super) surfaces: ash::khr::surface::Instance,
    pub(super) surface: vk::SurfaceKHR,
    pub(super) physical_device: vk::PhysicalDevice,
    queue_family: u32,
    /// The names of `swapchain_maintenance1` whose instance extensions the instance enables,
    /// the preferred first.
    maintenance: Vec<Maintenance>,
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

/// The names of the extension that gives each presentation a fence: the device extension
/// `swapchain_maintenance1`, and the instance extension `surface_maintenance1` that it requires
/// under the same prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Maintenance {
    pub(super) device: &'static CStr,
    surface: &'static CStr,
}

// Khronos promoted both extensions from EXT to KHR, and a driver may offer either name, such as
// the driver of AMD for Windows 32.0.31044.16, which offers only the KHR names. The KHR
// structures and their values of `VkStructureType` are those of EXT under another name, so the
// structures of ash, which knows only the EXT names, serve both. vk.xml of the Vulkan headers
// 1.4.363, <https://github.com/KhronosGroup/Vulkan-Headers/blob/main/registry/vk.xml>:
//   <extension name="VK_EXT_swapchain_maintenance1" … promotedto="VK_KHR_swapchain_maintenance1" …>
//   <extension name="VK_EXT_surface_maintenance1" … promotedto="VK_KHR_surface_maintenance1" …>
//   <type category="struct" name="VkPhysicalDeviceSwapchainMaintenance1FeaturesEXT"
//       alias="VkPhysicalDeviceSwapchainMaintenance1FeaturesKHR" />
//   <type category="struct" name="VkSwapchainPresentFenceInfoEXT"
//       alias="VkSwapchainPresentFenceInfoKHR" />
//   <enum extends="VkStructureType"
//       name="VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_EXT"
//       alias="VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_KHR" />
//   <enum extends="VkStructureType" name="VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_EXT"
//       alias="VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_KHR" />
// <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_KHR_swapchain_maintenance1.html>

/// The KHR names, which ash 0.38 does not declare.
pub(super) const KHR_MAINTENANCE: Maintenance = Maintenance {
    device: c"VK_KHR_swapchain_maintenance1",
    surface: c"VK_KHR_surface_maintenance1",
};

/// The EXT names, as the extensions were first published.
pub(super) const EXT_MAINTENANCE: Maintenance = Maintenance {
    device: ash::ext::swapchain_maintenance1::NAME,
    surface: ash::ext::surface_maintenance1::NAME,
};

/// The other instance extensions that `swapchain_maintenance1` requires, under either name.
const MAINTENANCE_REQUIRES: [&CStr; 2] = [
    ash::khr::get_physical_device_properties2::NAME,
    ash::khr::get_surface_capabilities2::NAME,
];

/// The names of the extensions in `properties`.
fn extension_names(properties: &[vk::ExtensionProperties]) -> Vec<&CStr> {
    properties
        .iter()
        .filter_map(|extension| extension.extension_name_as_c_str().ok())
        .collect()
}

/// The instance extensions that `swapchain_maintenance1` needs, among the instance extensions
/// `offered`, and the names of `accepted` that they serve, the preferred first: every pair
/// whose instance extension is offered, since the device, chosen later, may offer the device
/// extension under one name only, which requires the instance extension under the same name.
/// Nothing when the loader lacks one of `MAINTENANCE_REQUIRES`, or every accepted name.
fn instance_maintenance(
    accepted: &[Maintenance],
    offered: &[&CStr],
) -> (Vec<&'static CStr>, Vec<Maintenance>) {
    if !MAINTENANCE_REQUIRES
        .iter()
        .all(|extension| offered.contains(extension))
    {
        return (Vec::new(), Vec::new());
    }
    let kept: Vec<Maintenance> = accepted
        .iter()
        .copied()
        .filter(|names| offered.contains(&names.surface))
        .collect();
    if kept.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut extensions = MAINTENANCE_REQUIRES.to_vec();
    extensions.extend(kept.iter().map(|names| names.surface));
    (extensions, kept)
}

/// The first of the names `kept` whose device extension the device offers among `offered`.
fn device_maintenance(kept: &[Maintenance], offered: &[&CStr]) -> Option<Maintenance> {
    kept.iter()
        .copied()
        .find(|names| offered.contains(&names.device))
}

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
    pub(super) fn new(target: Target, settings: Settings) -> Result<Self, Error> {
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
        let (maintenance_extensions, maintenance) =
            instance_maintenance(settings.maintenance, &extension_names(&extensions));
        enabled_extensions.extend(maintenance_extensions);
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

/// The device and everything that it made, which its drop destroys, in the reverse order of
/// their creation, before the device: the swapchains and their presentation, then the frames in
/// flight, then the pipelines. The fields hold handles and lists of handles, whose own drop calls
/// nothing of Vulkan: the order of the fields does not matter, the order in that drop does.
pub(super) struct Gpu {
    pub(super) device: ash::Device,
    pub(super) queue: vk::Queue,
    pub(super) memory: vk::PhysicalDeviceMemoryProperties,
    pub(super) format: vk::SurfaceFormatKHR,
    pub(super) pipelines: Pipelines,
    pub(super) in_flight: FramesInFlight,
    pub(super) presentation: Presentation,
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

/// The names of `swapchain_maintenance1` that the device offers with its feature, the
/// preferred first among those whose instance extension the instance enables; `None` when it
/// offers neither.
fn offers_maintenance(base: &Base) -> Result<Option<Maintenance>, Error> {
    if base.maintenance.is_empty() {
        return Ok(None);
    }
    // SAFETY: the instance lives and lists the device; it enables the extension that reads the
    // features through a chain, whose structures live through the call.
    unsafe {
        let extensions = base
            .instance
            .enumerate_device_extension_properties(base.physical_device)
            .map_err(failed("list the extensions of a graphics card"))?;
        let Some(names) = device_maintenance(&base.maintenance, &extension_names(&extensions))
        else {
            return Ok(None);
        };
        let properties2 =
            ash::khr::get_physical_device_properties2::Instance::new(&base.entry, &base.instance);
        // The structure of EXT is the one of KHR: see `KHR_MAINTENANCE`.
        let mut maintenance = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default();
        {
            let mut features =
                vk::PhysicalDeviceFeatures2KHR::default().push_next(&mut maintenance);
            properties2.get_physical_device_features2(base.physical_device, &mut features);
        }
        Ok((maintenance.swapchain_maintenance1 == vk::TRUE).then_some(names))
    }
}

impl Gpu {
    pub(super) fn new(base: &Base) -> Result<Self, Error> {
        let maintenance = offers_maintenance(base)?;
        let priorities = [1.0];
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(base.queue_family)
            .queue_priorities(&priorities)];
        let mut extensions = vec![ash::khr::swapchain::NAME.as_ptr()];
        let mut features = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default()
            .swapchain_maintenance1(true);
        let mut create_info = vk::DeviceCreateInfo::default().queue_create_infos(&queues);
        if let Some(names) = maintenance {
            extensions.push(names.device.as_ptr());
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
            presentation: Presentation::new(
                ash::khr::swapchain::Device::new(&base.instance, &device),
                maintenance.map(|names| names.device),
            ),
            // SAFETY: the device has one queue in that family.
            queue: unsafe { device.get_device_queue(base.queue_family, 0) },
            device,
            memory,
            format: format.unwrap_or_default(),
            pipelines: Pipelines::default(),
            in_flight: FramesInFlight::default(),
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
            maintenance.map_or_else(
                || ", without fences of presentation (the fallback)".to_owned(),
                |names| format!(
                    ", with fences of presentation ({})",
                    names.device.to_string_lossy()
                )
            )
        );
        gpu.create_render_pass()?;
        gpu.create_pipelines()?;
        gpu.create_frames(base.queue_family)?;
        Ok(gpu)
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        // SAFETY: once the device is idle, no submission uses what it made; with
        // `swapchain_maintenance1`, once the fences of the presentations are signalled, no
        // presentation does, and the drop waits for them a second at most, rather than hang the
        // closing of the window. Without it, nothing tells when the presentations are done: the
        // swapchains go once the device is idle, the end that the guide leaves to the device.
        // Each handle was made by this device, and destroying a null handle does nothing:
        // https://docs.vulkan.org/spec/latest/chapters/fundamentals.html#fundamentals-validusage-handles
        unsafe {
            let _ = self.device.device_wait_idle();
            let swapchain = std::mem::take(&mut self.presentation.swapchain);
            let mut swapchains = std::mem::take(&mut self.presentation.retired);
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
            for fence in std::mem::take(&mut self.presentation.free_fences) {
                self.device.destroy_fence(fence, None);
            }
            for semaphore in std::mem::take(&mut self.in_flight.stranded) {
                self.device.destroy_semaphore(semaphore, None);
            }
            for frame in std::mem::take(&mut self.in_flight.frames) {
                if let Some(points) = frame.points {
                    self.destroy_points(points);
                }
                self.device.destroy_fence(frame.done, None);
                self.device.destroy_semaphore(frame.acquired, None);
            }
            self.device
                .destroy_command_pool(self.in_flight.command_pool, None);
            self.device
                .destroy_descriptor_pool(self.in_flight.descriptor_pool, None);
            self.device.destroy_pipeline(self.pipelines.squares, None);
            self.device.destroy_pipeline(self.pipelines.lines, None);
            self.device
                .destroy_pipeline_layout(self.pipelines.pipeline_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.pipelines.descriptor_set_layout, None);
            self.device
                .destroy_render_pass(self.pipelines.render_pass, None);
            self.device.destroy_device(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUIRES: [&CStr; 2] = MAINTENANCE_REQUIRES;
    const BOTH: [Maintenance; 2] = [KHR_MAINTENANCE, EXT_MAINTENANCE];

    /// The instance extensions `REQUIRES`, then `others`.
    fn offered(others: &[&'static CStr]) -> Vec<&'static CStr> {
        [REQUIRES.as_slice(), others].concat()
    }

    #[test]
    fn a_loader_with_the_khr_names_alone_enables_the_khr_instance_extension() {
        let (extensions, kept) = instance_maintenance(&BOTH, &offered(&[KHR_MAINTENANCE.surface]));
        assert_eq!(extensions, offered(&[KHR_MAINTENANCE.surface]));
        assert_eq!(kept, [KHR_MAINTENANCE]);
        assert_eq!(
            device_maintenance(&kept, &[KHR_MAINTENANCE.device]),
            Some(KHR_MAINTENANCE)
        );
    }

    #[test]
    fn a_loader_with_the_ext_names_alone_enables_the_ext_instance_extension() {
        let (extensions, kept) = instance_maintenance(&BOTH, &offered(&[EXT_MAINTENANCE.surface]));
        assert_eq!(extensions, offered(&[EXT_MAINTENANCE.surface]));
        assert_eq!(kept, [EXT_MAINTENANCE]);
        assert_eq!(
            device_maintenance(&kept, &[EXT_MAINTENANCE.device]),
            Some(EXT_MAINTENANCE)
        );
    }

    /// Both instance extensions, since the device may offer either name; the device takes the
    /// KHR name when it offers both, and the other name when it offers only that one.
    #[test]
    fn a_loader_with_both_names_enables_both_and_the_device_prefers_khr() {
        let surfaces = [KHR_MAINTENANCE.surface, EXT_MAINTENANCE.surface];
        let (extensions, kept) = instance_maintenance(&BOTH, &offered(&surfaces));
        assert_eq!(extensions, offered(&surfaces));
        assert_eq!(kept, BOTH);
        let devices = [EXT_MAINTENANCE.device, KHR_MAINTENANCE.device];
        assert_eq!(device_maintenance(&kept, &devices), Some(KHR_MAINTENANCE));
        assert_eq!(
            device_maintenance(&kept, &[EXT_MAINTENANCE.device]),
            Some(EXT_MAINTENANCE)
        );
        assert_eq!(device_maintenance(&kept, &[]), None);
    }

    #[test]
    fn a_loader_with_neither_name_gives_the_fallback() {
        assert_eq!(
            instance_maintenance(&BOTH, &offered(&[])),
            (Vec::new(), Vec::new())
        );
    }

    #[test]
    fn a_loader_that_lacks_a_required_extension_gives_the_fallback() {
        for missing in REQUIRES {
            let surfaces = [KHR_MAINTENANCE.surface, EXT_MAINTENANCE.surface];
            let offered: Vec<&CStr> = offered(&surfaces)
                .into_iter()
                .filter(|&extension| extension != missing)
                .collect();
            assert_eq!(
                instance_maintenance(&BOTH, &offered),
                (Vec::new(), Vec::new()),
                "without {missing:?}"
            );
        }
    }

    /// No names accepted, as the fallback asks, enables nothing.
    #[test]
    fn no_accepted_name_enables_nothing() {
        let surfaces = [KHR_MAINTENANCE.surface, EXT_MAINTENANCE.surface];
        assert_eq!(
            instance_maintenance(&[], &offered(&surfaces)),
            (Vec::new(), Vec::new())
        );
    }

    /// A device that offers only the name whose instance extension the loader lacks: that name
    /// would need an instance extension that the instance does not enable.
    #[test]
    fn a_device_name_whose_instance_extension_is_absent_is_not_taken() {
        for (instance, device) in [
            (KHR_MAINTENANCE, EXT_MAINTENANCE),
            (EXT_MAINTENANCE, KHR_MAINTENANCE),
        ] {
            let (_, kept) = instance_maintenance(&BOTH, &offered(&[instance.surface]));
            assert_eq!(device_maintenance(&kept, &[device.device]), None);
        }
    }
}
