//! What the presentation requires to show the universe: what the player may perceive of it.

use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier, Revision};

/// One body that the player perceives, at its exact position: the presentation rounds it for
/// display, and only there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObservedBody {
    pub identifier: PersistentIdentifier,
    pub mass_parameter: MassParameter,
    pub position: ExactPosition,
}

/// One body in one row of the trail, at its exact position: the presentation rounds it for
/// display, and only there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedTrailBody {
    pub identifier: PersistentIdentifier,
    pub position: ExactPosition,
    /// The segment of the body: two rows of a body join only within one segment (OBSERVATION-8).
    pub segment: u64,
}

/// The bodies at one sampled date of the trail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedTrailRow {
    pub date: Date,
    pub bodies: Vec<ObservedTrailBody>,
}

/// One observation, with its date and its revision.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub date: Date,
    pub revision: Revision,
    /// The length of the unit of the dates, in nanoseconds.
    pub unit_nanoseconds: u64,
    pub paused: bool,
    pub pace_nanoseconds_per_second: u64,
    /// The bodies at the revision, in the sequence of their identifiers.
    pub bodies: Vec<ObservedBody>,
    /// The rows of the trail up to the revision, from the oldest (OBSERVATION-7).
    pub trail: Vec<ObservedTrailRow>,
}

/// Why there is nothing to observe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// The universe did not answer for the revision that the session reached.
    Unanswered,
}

/// Observes the universe of the session.
pub trait ForObservingUniverses {
    fn observe(&self) -> Result<Observation, Refusal>;
}
