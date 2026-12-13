//! What the roles offer to manage a session: start it, pause it, resume it and set its pace.
//! No request carries an elapsed time: only the clock supplies one (CLOCK-1).

use shared_kernel::{Date, Revision};

/// The universe that a session starts in (START-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartingUniverse {
    Empty,
}

/// A request about the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Starts a session as a watcher, in place of any earlier one.
    Start(StartingUniverse),
    Pause,
    Resume,
    /// Sets the duration of the timeline that elapses per second of wall-clock time.
    SetPace {
        nanoseconds_per_second: u64,
    },
}

/// The state of the session after a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub date: Date,
    pub revision: Revision,
    pub paused: bool,
    pub pace_nanoseconds_per_second: u64,
}

/// Why a request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// A pace of zero: pausing is the request that stops the date.
    ZeroPace,
}

/// Manages the session.
pub trait ForManagingSessions {
    fn manage(&self, request: Request) -> Result<State, Refusal>;
}

impl<Port: ForManagingSessions + ?Sized> ForManagingSessions for &Port {
    fn manage(&self, request: Request) -> Result<State, Refusal> {
        (**self).manage(request)
    }
}
