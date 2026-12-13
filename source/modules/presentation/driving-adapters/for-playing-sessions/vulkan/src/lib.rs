//! A front end in a window, which holds the loop of the program: winit opens the window and
//! delivers its events (<https://docs.rs/winit/0.30/winit/>). The window draws nothing yet:
//! drawing through Vulkan comes with INCREMENT-2 (documentation/roadmap.md), so the title of the
//! window shows the view.
//!
//! The keys: the arrows pan, the space bar pauses and resumes, and closing the window ends the
//! session.

use presentation_driving_port_for_playing_sessions::{
    Direction, ForPlayingSessions, Request, View,
};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

/// How often the view refreshes: ten times per second, often enough for a clock read to the
/// second, and rare enough that the window system is not asked for a new title at every frame.
const REFRESH: Duration = Duration::from_millis(100);

/// The name of the game, first in the title.
const NAME: &str = "Khôra";

/// Starts a session in an empty universe and plays it in a window, until the window closes.
pub fn run(session: &mut impl ForPlayingSessions) -> Result<(), EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut front = Front {
        session,
        window: None,
        paused: false,
    };
    event_loop.run_app(&mut front)
}

struct Front<'session, Session> {
    session: &'session mut Session,
    window: Option<Window>,
    /// Whether the last request of this front end paused the session: the space bar asks for the
    /// other one.
    paused: bool,
}

impl<Session: ForPlayingSessions> Front<'_, Session> {
    fn play(&mut self, request: Request) {
        let View {
            lines, feedback, ..
        } = self.session.play(request);
        let mut title = vec![NAME.to_owned()];
        title.extend(feedback.map(|feedback| format!("refused: {feedback}")));
        title.extend(lines);
        if let Some(window) = &self.window {
            window.set_title(&title.join(" · "));
        }
    }
}

impl<Session: ForPlayingSessions> ApplicationHandler for Front<'_, Session> {
    /// The window opens when the platform allows it, on the first resume:
    /// <https://docs.rs/winit/0.30/winit/application/trait.ApplicationHandler.html#tymethod.resumed>
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        match event_loop.create_window(Window::default_attributes().with_title(NAME)) {
            Ok(window) => {
                self.window = Some(window);
                self.play(Request::StartEmptyUniverse);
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
                    NamedKey::Space => {
                        self.paused = !self.paused;
                        if self.paused {
                            Request::Pause
                        } else {
                            Request::Resume
                        }
                    }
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
}
