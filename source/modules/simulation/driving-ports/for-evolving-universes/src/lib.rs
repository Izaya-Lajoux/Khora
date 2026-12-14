//! What the simulation offers to evolve a universe: start it, then advance it towards a date.
//! documentation/reference/architecture/ports.md gives what crosses this port.

use shared_kernel::{Date, MassParameter, Revision};

/// What a universe starts from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Recipe {
    /// A universe with no body (START-1).
    Empty,
    /// Two bodies started at the periapsis of one Kepler orbit, their barycentre at rest at the
    /// origin of their frame, in a frame that the simulation chooses from the orbit.
    TwoBody {
        /// The body that the secondary orbits.
        primary: MassParameter,
        secondary: MassParameter,
        /// The semi-major axis of the relative orbit, in metres.
        semi_major_axis: f64,
        /// In [0, 1).
        eccentricity: f64,
        /// The seed of the universe, which keys the draws that round its state.
        seed: u64,
    },
}

/// What a commit published.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Committed {
    /// The date reached.
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
}

/// Why the simulation refused a recipe; the earlier universe, if any, stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitRecipe {
    /// An eccentricity outside [0, 1).
    EccentricityOutsideTheEllipse,
    /// A semi-major axis at or below zero, or not a number.
    SemiMajorAxisNotPositive,
    /// Two mass parameters of zero: nothing pulls.
    NoMassParameter,
    /// An orbit that no frame of the simulation holds to its tolerance of position.
    OrbitBeyondTheFrame,
    /// An orbit so fast that its step would fall below one unit of the date.
    StepBelowTheUnit,
}

/// Why the simulation refused to advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started yet.
    NoUniverse,
    /// A step that the simulation could not take, such as a drift that would carry a body out of
    /// its frame; the universe stays at its last committed revision.
    UnsafeStep,
}

/// Evolves one universe. Each request names in its type the refusals that it can meet, so that
/// a connector translates each of them, and none that cannot occur.
pub trait ForEvolvingUniverses {
    /// Starts a universe from its recipe, in place of any earlier one. The empty universe is
    /// never refused: it holds nothing that a recipe could get wrong (START-1).
    fn start(&mut self, recipe: Recipe) -> Result<Committed, UnfitRecipe>;

    /// Advances the universe towards the date, and tells the date reached: the target, or the
    /// last date before it at which the universe holds a state, such as the end of its last whole
    /// step.
    fn advance(&mut self, towards: Date) -> Result<Committed, Refusal>;
}
