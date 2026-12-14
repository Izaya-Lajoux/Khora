//! What the presentation requires to manage the session of the player.

use shared_kernel::MassParameter;

/// A request about the session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    StartEmptyUniverse,
    /// Starts a session in a universe of two bodies at the periapsis of one Kepler orbit.
    StartTwoBody {
        primary: MassParameter,
        secondary: MassParameter,
        /// The semi-major axis of the relative orbit, in whole metres.
        semi_major_axis_metres: u64,
        /// The eccentricity in millionths, below 1 000 000.
        eccentricity_millionths: u32,
        seed: u64,
    },
    Pause,
    Resume,
    SetPace {
        nanoseconds_per_second: u64,
    },
}

/// Why a universe could not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitUniverse {
    EccentricityOutsideTheEllipse,
    SemiMajorAxisNotPositive,
    NoMassParameter,
    OrbitBeyondTheFrame,
    StepBelowTheUnit,
}

/// Why the request was refused.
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
    fn manage(&self, request: Request) -> Result<(), Refusal>;
}
