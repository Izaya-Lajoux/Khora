//! What the roles require: a universe whose committed revisions they read, in the terms of the
//! roles. An answer comes sealed with its revision, its date and its scope, and a position comes
//! in bits: both are the types of the shared kernel, which this port exposes as they are, so that
//! no copy of them can drift from the original.

use shared_kernel::{Date, MassParameter, PersistentIdentifier, Revision};
pub use shared_kernel::{ExactPosition, Sealed};

/// What the roles ask of a universe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// The facts of the committed revision `revision`, in the container `scope`, for the fields
    /// `fields`.
    Facts {
        revision: Revision,
        scope: PersistentIdentifier,
        fields: Fields,
    },
    /// A preview of an intervention.
    Preview,
    /// The causes of a fact.
    Causes,
    /// A checkpoint of the universe.
    Checkpoint,
}

/// The fields that a request of facts asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    /// Every body of the scope at the revision.
    pub bodies: bool,
    /// The trail of the bodies up to the revision.
    pub trail: bool,
    /// The path that the bodies would follow after the revision.
    pub predicted_path: bool,
}

/// One body at the revision of the answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub identifier: PersistentIdentifier,
    pub mass_parameter: MassParameter,
    pub position: ExactPosition,
    /// In metres per second, in the axes of the frame of the position.
    pub velocity: [f64; 3],
}

/// What the trail of a universe retains: its oldest revision and the date of its oldest row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub oldest: Revision,
    pub date: Date,
}

/// One body in one row of the trail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailBody {
    pub identifier: PersistentIdentifier,
    pub position: ExactPosition,
    /// The segment of the body: two rows of a body join only within one segment, since an event
    /// that changes the body starts the next (OBSERVATION-8).
    pub segment: u64,
}

/// The bodies at one sampled date, with the revision whose commit wrote them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrailRow {
    pub revision: Revision,
    pub date: Date,
    pub bodies: Vec<TrailBody>,
}

/// The rows of the trail up to the revision of the answer, none above it, and the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trail {
    pub window: Window,
    pub rows: Vec<TrailRow>,
}

/// The facts of one revision, every field read at that revision; a field not asked is `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub bodies: Option<Vec<Body>>,
    pub trail: Option<Trail>,
}

/// What the universe does not offer yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unoffered {
    Preview,
    Causes,
    Checkpoint,
    PredictedPath,
}

/// Why the universe did not answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started yet.
    NoUniverse,
    /// A revision whose facts the universe no longer retains for the fields asked: the oldest
    /// that it retains for them is named.
    Expired(Window),
    /// A revision not committed yet: the newest is named.
    NotYetCommitted { newest: Revision },
    /// A scope that names no container of the universe: the root frame is named.
    IncompatibleScope { root: PersistentIdentifier },
    /// A request that the universe does not offer yet.
    NotYetOffered(Unoffered),
}

/// Reads the committed revisions of one universe.
pub trait ForReadingUniverses {
    /// Answers with the facts of one revision, sealed with its revision, its date and its scope.
    fn read(&self, request: Request) -> Result<Sealed<Facts>, Refusal>;
}
