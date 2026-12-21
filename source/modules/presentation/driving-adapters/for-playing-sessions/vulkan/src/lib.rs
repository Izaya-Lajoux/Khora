//! A front end in a window, which holds the loop of the program: winit opens the window and
//! delivers its events (<https://docs.rs/winit/0.30/winit/>), and Vulkan draws the drawing of each
//! view in it (src/renderer.rs and its submodules in src/renderer/), while the title of the
//! window shows the text of the view.
//!
//! The keys: the arrows pan, the space bar pauses and resumes, and closing the window ends the
//! session. A window that cannot draw shows why in its title, and on the standard error, and the
//! session goes on in the title alone.

mod layout;
#[expect(
    unsafe_code,
    reason = "ash marks every call of Vulkan unsafe; ADR 0025 grants the adapters vulkan this \
              exception, which only this module and its submodules take"
)]
mod renderer;

use presentation_driving_port_for_playing_sessions::{
    Direction, Drawing, ForPlayingSessions, Request, View,
};
use renderer::Renderer;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

/// How often the view refreshes: ten times per second, often enough for a clock read to the
/// second, and rare enough that the window system is not asked for a new title at every frame.
/// The window draws again at each refresh.
const REFRESH: Duration = Duration::from_millis(100);

/// The name of the game, first in the title.
const NAME: &str = "Khôra";

/// Plays a session in a window, until the window closes: `start`, the first request, once the
/// window opens, then the keys of the player and a look at each refresh. A refusal of `start`
/// shows in the title, as any other.
pub fn run(session: &mut impl ForPlayingSessions, start: Request) -> Result<(), EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut front = Front {
        session,
        start,
        shown: None,
        drawing: Drawing::default(),
        trouble: None,
        visible: true,
    };
    event_loop.run_app(&mut front)
}

/// The window and what draws in it. The renderer drops first, since its surface needs the window.
struct Shown {
    renderer: Option<Renderer>,
    window: Window,
}

struct Front<'session, Session> {
    session: &'session mut Session,
    start: Request,
    shown: Option<Shown>,
    /// The drawing of the last view, which each redraw draws.
    drawing: Drawing,
    /// Why the window does not draw, once it cannot.
    trouble: Option<String>,
    /// Whether the window shows, as winit reports it: a hidden window draws nothing, since the
    /// window system may keep its images.
    visible: bool,
}

impl<Session: ForPlayingSessions> Front<'_, Session> {
    fn play(&mut self, request: Request) {
        let View {
            lines,
            drawing,
            feedback,
            ..
        } = self.session.play(request);
        self.drawing = drawing;
        let mut title = vec![NAME.to_owned()];
        title.extend(
            self.trouble
                .as_ref()
                .map(|trouble| format!("not drawn: {trouble}")),
        );
        title.extend(feedback.map(|feedback| format!("refused: {feedback}")));
        title.extend(lines);
        if let Some(Shown { window, .. }) = &self.shown {
            window.set_title(&title.join(" · "));
            window.request_redraw();
        }
    }

    /// Draws the last drawing, while the window shows and has an area: a hidden or minimised
    /// window draws nothing. A failure stops the drawing for good: it shows in the title from the
    /// next view on, and on the standard error.
    fn draw(&mut self) {
        let Some(Shown {
            renderer: Some(renderer),
            window,
        }) = &mut self.shown
        else {
            return;
        };
        let size = window.inner_size();
        if !self.visible || size.width == 0 || size.height == 0 {
            return;
        }
        if let Err(error) = renderer.draw(&self.drawing, size) {
            eprintln!("error: {error}");
            self.trouble = Some(error.to_string());
            if let Some(shown) = &mut self.shown {
                shown.renderer = None;
            }
        }
    }
}

impl<Session: ForPlayingSessions> ApplicationHandler for Front<'_, Session> {
    /// The window opens when the platform allows it, on the first resume:
    /// <https://docs.rs/winit/0.30/winit/application/trait.ApplicationHandler.html#tymethod.resumed>
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.shown.is_some() {
            return;
        }
        match event_loop.create_window(Window::default_attributes().with_title(NAME)) {
            Ok(window) => {
                let renderer = Renderer::new(&window)
                    .inspect_err(|error| {
                        eprintln!("error: {error}");
                        self.trouble = Some(error.to_string());
                    })
                    .ok();
                self.shown = Some(Shown { renderer, window });
                self.play(self.start);
            }
            Err(error) => {
                eprintln!("error: no window: {error}");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::Resized(_) => {
                if let Some(Shown { window, .. }) = &self.shown {
                    window.request_redraw();
                }
            }
            // A window hidden, or minimised, and shown again:
            // https://docs.rs/winit/0.30/winit/event/enum.WindowEvent.html#variant.Occluded
            WindowEvent::Occluded(occluded) => {
                self.visible = !occluded;
                if let Some(Shown { renderer, window }) = &mut self.shown
                    && !occluded
                {
                    // Its swapchain is made again, for the surface as it shows now.
                    if let Some(renderer) = renderer {
                        renderer.restored();
                    }
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key: Key::Named(key),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => {
                let request = match key {
                    NamedKey::ArrowLeft => Request::Pan(Direction::Left),
                    NamedKey::ArrowRight => Request::Pan(Direction::Right),
                    NamedKey::ArrowUp => Request::Pan(Direction::Up),
                    NamedKey::ArrowDown => Request::Pan(Direction::Down),
                    NamedKey::Space => Request::TogglePause,
                    _ => return,
                };
                self.play(request);
            }
            _ => {}
        }
    }

    /// Refreshes the view, then sleeps until the next refresh or the next event.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.play(Request::Look);
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + REFRESH));
    }

    /// The renderer and the window go while the event loop still holds the connection to the
    /// window system, which their surface uses:
    /// <https://docs.rs/winit/0.30/winit/application/trait.ApplicationHandler.html#method.exiting>
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.shown = None;
    }
}
