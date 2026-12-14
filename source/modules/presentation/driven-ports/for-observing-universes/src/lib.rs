//! What the presentation requires to show the universe: what the player may perceive of it.

use shared_kernel::{Date, Revision};

/// One observation, with its date and its revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
    pub paused: bool,
    pub pace_nanoseconds_per_second: u64,
}

/// Why there is nothing to observe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
}

/// Observes the universe of the session.
pub trait ForObservingUniverses {
    fn observe(&self) -> Result<Observation, Refusal>;
}
