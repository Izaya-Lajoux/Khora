//! What the simulation offers to evolve a universe: start it, then advance it towards a date.
//! documentation/reference/architecture/ports.md gives what crosses this port.

use shared_kernel::{Date, Revision};

/// What a universe starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipe {
    /// A universe with no body (START-1).
    Empty,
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

/// Why the simulation refused a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started yet.
    NoUniverse,
}

/// Evolves one universe.
pub trait ForEvolvingUniverses {
    /// Starts a universe from its recipe, in place of any earlier one.
    fn start(&mut self, recipe: Recipe) -> Committed;

    /// Advances the universe towards the date, and tells the date reached.
    fn advance(&mut self, towards: Date) -> Result<Committed, Refusal>;
}
