//! What the roles offer to manage a session: start it, pause it, resume it and set its pace.
//! No request carries an elapsed time: only the clock supplies one (CLOCK-1).

use shared_kernel::{Date, MassParameter, Revision};

/// The universe that a session starts in (START-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StartingUniverse {
    Empty,
    /// Two bodies at the periapsis of one Kepler orbit.
    TwoBody {
        /// The body that the secondary orbits.
        primary: MassParameter,
        secondary: MassParameter,
        /// The semi-major axis of the relative orbit, in whole metres.
        semi_major_axis_metres: u64,
        /// The eccentricity in millionths, below 1 000 000.
        eccentricity_millionths: u32,
        /// The seed of the universe.
        seed: u64,
    },
}

/// A request about the session.
#[derive(Clone, Copy, Debug, PartialEq)]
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

/// Why the universe asked for could not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitUniverse {
    /// An eccentricity of one or more: no ellipse.
    EccentricityOutsideTheEllipse,
    /// A semi-major axis of zero.
    SemiMajorAxisNotPositive,
    /// Two mass parameters of zero: nothing pulls.
    NoMassParameter,
    /// An orbit too wide for the universe to place its bodies to its tolerance of position.
    OrbitBeyondTheFrame,
    /// An orbit too fast for the dates of the universe to mark each of its steps.
    StepBelowTheUnit,
}

/// Why a request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// A pace of zero: pausing is the request that stops the date.
    ZeroPace,
    /// A universe that cannot start: the earlier session, if any, goes on.
    UnfitUniverse(UnfitUniverse),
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
