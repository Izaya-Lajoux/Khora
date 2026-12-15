//! What the roles offer to observe the universe of a session: what the role may perceive.

use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier, Revision};

/// One body as the role perceives it. Its position stays exact: the presentation alone rounds it
/// for display (POSITION-3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObservedBody {
    pub identifier: PersistentIdentifier,
    pub mass_parameter: MassParameter,
    pub position: ExactPosition,
}

/// One body in one row of the trail, at its exact position (POSITION-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedTrailBody {
    pub identifier: PersistentIdentifier,
    pub position: ExactPosition,
    /// The segment of the body: two rows of a body join only within one segment, since an event
    /// that changes the body starts the next (OBSERVATION-8).
    pub segment: u64,
}

/// The bodies at one sampled date of the trail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedTrailRow {
    pub date: Date,
    pub bodies: Vec<ObservedTrailBody>,
}

/// One permitted projection of the universe, with its date and its revision (OBSERVATION-1):
/// every body and the trail are read at that revision.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
    pub paused: bool,
    pub pace_nanoseconds_per_second: u64,
    /// The bodies, in the sequence of their identifiers.
    pub bodies: Vec<ObservedBody>,
    /// The rows of the trail that the universe retains up to the revision, from the oldest
    /// (OBSERVATION-7).
    pub trail: Vec<ObservedTrailRow>,
}

/// Why an observation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// The universe did not answer with the facts of the revision reached.
    Unanswered,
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
