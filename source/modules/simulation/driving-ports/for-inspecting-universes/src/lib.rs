//! What the simulation offers to read a universe: the facts of one committed revision, within a
//! scope, for the fields asked. documentation/reference/architecture/ports.md gives what crosses
//! this port, and what it offers yet.

use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier, Revision, Sealed};

/// What a reader asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// The facts of the committed revision `revision`, in the container `scope`, for the fields
    /// `fields`.
    Facts {
        revision: Revision,
        scope: PersistentIdentifier,
        fields: Fields,
    },
    /// A preview of an intervention: not yet offered.
    Preview,
    /// The causes of a fact: not yet offered.
    Causes,
    /// A checkpoint of the universe: not yet offered.
    Checkpoint,
}

/// The fields that a request of facts asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    /// Every body of the scope at the revision.
    pub bodies: bool,
    /// The trail of the bodies up to the revision (OBSERVATION-7).
    pub trail: bool,
    /// The path that the bodies would follow after the revision (OBSERVATION-7): not yet offered.
    pub predicted_path: bool,
}

/// One body at the revision of the answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub identifier: PersistentIdentifier,
    pub mass_parameter: MassParameter,
    pub position: ExactPosition,
    /// In metres per second, in the axes of the frame of the position. A velocity is not a
    /// position: binary64 holds it in an answer, and no request of this port takes one.
    pub velocity: [f64; 3],
}

/// What the trail retains: its oldest revision and the date of its oldest row.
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
    /// The segment of the body: a number that grows at each event that changes the body. A
    /// reader joins two rows of a body only within one segment (OBSERVATION-8).
    pub segment: u64,
}

/// The bodies at one sampled date, with the revision whose commit wrote them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrailRow {
    pub revision: Revision,
    pub date: Date,
    pub bodies: Vec<TrailBody>,
}

/// The rows of the trail up to the revision of the answer, none above it, with the window that
/// the simulation retains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trail {
    pub window: Window,
    pub rows: Vec<TrailRow>,
}

/// The facts of one revision: every field read at that revision. A field not asked is `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub bodies: Option<Vec<Body>>,
    pub trail: Option<Trail>,
}

/// What the simulation does not offer yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unoffered {
    Preview,
    Causes,
    Checkpoint,
    PredictedPath,
}

/// Why a request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No universe has started.
    NoUniverse,
    /// A revision whose facts the simulation no longer retains for the fields asked: the oldest
    /// that it retains for them is named.
    Expired(Window),
    /// A revision that no commit has published yet: the newest is named.
    NotYetCommitted { newest: Revision },
    /// A scope that names no container of the universe: the root frame is named.
    IncompatibleScope { root: PersistentIdentifier },
    /// A request that the simulation does not offer yet.
    NotYetOffered(Unoffered),
}

/// Reads the committed revisions of a universe.
pub trait ForInspectingUniverses {
    /// Answers with the facts of one revision, sealed with its revision, its date and its scope.
    fn inspect(&self, request: Request) -> Result<Sealed<Facts>, Refusal>;
}

impl<Port: ForInspectingUniverses + ?Sized> ForInspectingUniverses for &Port {
    fn inspect(&self, request: Request) -> Result<Sealed<Facts>, Refusal> {
        (**self).inspect(request)
    }
}
