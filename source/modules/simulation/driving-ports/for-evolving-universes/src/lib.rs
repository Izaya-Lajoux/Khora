//! What the simulation offers to evolve a universe: start it, then advance it towards a date.
//! documentation/reference/architecture/ports.md gives what crosses this port.

use shared_kernel::{Date, MassParameter, PersistentIdentifier, Revision};

/// What a universe starts from. A recipe carries no position, and no floating-point number but
/// the mass parameter of each body: a binary32 that the shared kernel states exactly, the value
/// that the simulation computes with (ADR 0038). What enters the simulation is exact, so a value
/// that another module rounded for display cannot reach a computation through it (POSITION-3,
/// CRITERION-UNIVERSE-8).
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
        /// The semi-major axis of the relative orbit, in whole metres: the astronomical unit is
        /// one, 149 597 870 700 m (IAU 2012 Resolution B2).
        semi_major_axis_metres: u64,
        /// The eccentricity in millionths, below 1 000 000.
        eccentricity_millionths: u32,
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
    /// The container whose frame holds every body: the scope in which to inspect the universe.
    pub root_frame: PersistentIdentifier,
}

/// Why the simulation refused a recipe; the earlier universe, if any, stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnfitRecipe {
    /// An eccentricity of one or more: no ellipse.
    EccentricityOutsideTheEllipse,
    /// A semi-major axis of zero.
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
