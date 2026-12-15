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
//!
//! The submodules split the objects of Vulkan by their lifetime. The module `device` holds the
//! instance, its messenger of validation, the surface and the device with its queue, which live
//! as long as the renderer; the module `pipelines` the render pass, the layouts and the
//! pipelines, which the device makes once; the module `frames_in_flight` the command buffers, the
//! buffers of points and the synchronisation of each frame in flight, which serve frame after
//! frame; and the module `swapchain` the swapchain, its images and their presentation, which a
//! new size of the window replaces. The drop of the device, in `device`, destroys them all in
//! the reverse order of their creation. What crosses to the shaders stays in src/layout.rs,
//! outside this module: it holds no unsafe code, so the workspace lint that denies unsafe code
//! still covers it.

mod device;
mod frames_in_flight;
mod pipelines;
mod swapchain;

use crate::layout::{Point, colour};
use ash::vk;
use device::{Base, EXT_MAINTENANCE, Gpu, KHR_MAINTENANCE, Maintenance, Target};
use presentation_driving_port_for_playing_sessions::Drawing;
use std::fmt;
use std::time::Duration;
use winit::dpi::PhysicalSize;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::Window;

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
    /// The names of `swapchain_maintenance1` that it takes when the device offers one, the
    /// preferred first; none for the fallback.
    maintenance: &'static [Maintenance],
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
            maintenance: &[KHR_MAINTENANCE, EXT_MAINTENANCE],
            processor_first: false,
        };
        Self::with(Target::Window(display, handle), settings)
    }

    fn with(target: Target, settings: Settings) -> Result<Self, Error> {
        let base = Base::new(target, settings)?;
        let gpu = Gpu::new(&base)?;
        Ok(Self { gpu, base })
    }

    /// Draws `drawing` in the window, whose area is now `size`, and presents it: true once it
    /// presented, false when it gave up its turn. A window with no area draws nothing.
    pub fn draw(&mut self, drawing: &Drawing, size: PhysicalSize<u32>) -> Result<bool, Error> {
        self.gpu.draw(&self.base, drawing, size)
    }

    /// Makes the swapchain again at the next frame, as when the window shows again.
    pub fn restored(&mut self) {
        self.gpu.presentation.stale = true;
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
    use std::ffi::CStr;
    use std::sync::{Arc, Mutex};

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

    /// A renderer on lavapipe, which takes the names `maintenance` of `swapchain_maintenance1`,
    /// and the messages of validation that it keeps.
    fn renderer(maintenance: &'static [Maintenance]) -> (Renderer, Arc<Mutex<Vec<String>>>) {
        let renderer = Renderer::with(
            Target::Headless,
            Settings {
                validation: Validation::Required,
                maintenance,
                processor_first: true,
            },
        )
        .expect("lavapipe and the validation layers of the development shell");
        let messages = Arc::clone(
            renderer
                .base
                .messages
                .as_ref()
                .expect("the messages are kept"),
        );
        (renderer, messages)
    }

    /// Draws frames at three sizes, the swapchain made again between them, and an area of
    /// none, then drops the renderer: every frame presents, and the validation layers report
    /// nothing. The renderer takes the names `maintenance`, and lavapipe offers both, so it
    /// takes the first, `taken`.
    fn frames_draw_with_no_message(maintenance: &'static [Maintenance], taken: Option<&CStr>) {
        let (mut renderer, messages) = renderer(maintenance);
        assert_eq!(
            renderer.gpu.presentation.maintenance, taken,
            "fences of presentation"
        );
        let drawing = drawing();
        let sizes = [(640, 480), (800, 600), (0, 0), (640, 480)];
        let (mut presented, mut most_retired) = (0, 0);
        for (width, height) in sizes {
            if width == 0 {
                renderer.restored();
            }
            for frame in 0..8 {
                most_retired = most_retired.max(renderer.gpu.presentation.retired.len());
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
                    renderer.gpu.presentation.retired.is_empty(),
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

    /// The KHR name first, as a window takes it.
    #[test]
    fn on_linux_frames_draw_with_fences_of_presentation_and_no_message_of_validation() {
        frames_draw_with_no_message(
            &[KHR_MAINTENANCE, EXT_MAINTENANCE],
            Some(KHR_MAINTENANCE.device),
        );
    }

    /// The EXT name alone, as a driver that offers only it.
    #[test]
    fn on_linux_frames_draw_with_the_ext_fences_of_presentation_and_no_message_of_validation() {
        frames_draw_with_no_message(&[EXT_MAINTENANCE], Some(EXT_MAINTENANCE.device));
    }

    #[test]
    fn on_linux_frames_draw_by_the_fallback_without_fences_and_no_message_of_validation() {
        frames_draw_with_no_message(&[], None);
    }

    /// A window shown again draws its next frame on a new swapchain, even at the same size: the
    /// one that it replaced is retired, and the validation layers report nothing.
    #[test]
    fn on_linux_a_window_shown_again_makes_its_swapchain_again() {
        let (mut renderer, messages) = renderer(&[KHR_MAINTENANCE, EXT_MAINTENANCE]);
        let drawing = drawing();
        let size = PhysicalSize::new(640, 480);
        let draw = |renderer: &mut Renderer| {
            let drew = renderer.draw(&drawing, size).expect("a frame");
            assert!(drew, "the frame presents");
            renderer.gpu.presentation.swapchain.handle
        };
        let first = draw(&mut renderer);
        assert_eq!(
            draw(&mut renderer),
            first,
            "the same swapchain at the same size"
        );
        renderer.restored();
        let again = draw(&mut renderer);
        assert_ne!(again, first, "a new swapchain once restored");
        assert_eq!(
            renderer
                .gpu
                .presentation
                .retired
                .iter()
                .map(|retired| retired.handle)
                .collect::<Vec<_>>(),
            [first],
            "the swapchain replaced is retired"
        );
        drop(renderer);
        assert_eq!(
            *messages.lock().expect("messages"),
            Vec::<String>::new(),
            "messages of validation"
        );
    }
}
