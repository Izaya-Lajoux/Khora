//! What the roles require: a universe that starts and advances, in the terms of the roles.

use shared_kernel::{Date, MassParameter, Revision};

/// The universe to start (START-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StartingUniverse {
    Empty,
    /// Two bodies at the periapsis of one Kepler orbit.
    TwoBody {
        /// The body that the secondary orbits.
        primary: MassParameter,
        secondary: MassParameter,
        /// The semi-major axis of the relative orbit, in metres.
        semi_major_axis: f64,
        /// In [0, 1).
        eccentricity: f64,
        /// The seed of the universe.
        seed: u64,
    },
}

/// Where the universe stands after a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Advanced {
    /// The date reached.
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
}

/// Why a universe did not start; the earlier universe, if any, stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitUniverse {
    /// An eccentricity outside [0, 1): no ellipse.
    EccentricityOutsideTheEllipse,
    /// A semi-major axis at or below zero, or not a number.
    SemiMajorAxisNotPositive,
    /// Two mass parameters of zero: nothing pulls.
    NoMassParameter,
    /// An orbit too wide for the universe to place its bodies to its tolerance of position.
    OrbitBeyondTheFrame,
    /// An orbit too fast for the dates of the universe to mark each of its steps.
    StepBelowTheUnit,
}

/// Why the universe did not advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started yet.
    NoUniverse,
    /// A step that the universe could not take; it stays at the date reached.
    UnsafeStep,
}

/// Starts and advances one universe.
pub trait ForAdvancingUniverses {
    /// Starts the universe, in place of any earlier one. The empty universe is never refused: it
    /// holds nothing that a recipe could get wrong (START-1).
    fn start(&mut self, universe: StartingUniverse) -> Result<Advanced, UnfitUniverse>;

    /// Advances the universe towards the date, and tells the date reached.
    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal>;
}
