//! What the roles offer to observe the universe of a session: what the role may perceive.

use shared_kernel::{Date, Revision};

/// One permitted projection of the universe, with its date and its revision (OBSERVATION-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
    pub paused: bool,
    pub pace_nanoseconds_per_second: u64,
}

/// Why an observation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
}

/// Observes the universe of the session.
pub trait ForObservingUniverses {
    fn observe(&self) -> Result<Observation, Refusal>;
}

impl<Port: ForObservingUniverses + ?Sized> ForObservingUniverses for &Port {
    fn observe(&self) -> Result<Observation, Refusal> {
        (**self).observe()
    }
}
