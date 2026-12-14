//! What the roles require: a universe that starts and advances, in the terms of the roles.

use shared_kernel::{Date, Revision};

/// The universe to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartingUniverse {
    Empty,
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

/// Why the universe did not advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started yet.
    NoUniverse,
}

/// Starts and advances one universe.
pub trait ForAdvancingUniverses {
    fn start(&mut self, universe: StartingUniverse) -> Advanced;

    /// Advances the universe towards the date, and tells the date reached.
    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal>;
}
