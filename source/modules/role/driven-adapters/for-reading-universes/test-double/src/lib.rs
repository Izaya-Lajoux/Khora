//! A universe with scripted facts, in place of the simulation: it answers the facts committed to
//! it, as the simulation retains them, and refuses as the simulation does. The tests of
//! configurator-batch hold it to the same contract as the simulation.

use role_driven_port_for_reading_universes::{
    Body, Facts, ForReadingUniverses, Refusal, Request, Sealed, Trail, TrailBody, TrailRow,
    Unoffered, Window,
};
use shared_kernel::{Date, PersistentIdentifier, Revision};

/// The revisions committed so far, each with its date, the rows of trail that its commit wrote
/// and, for the last, its bodies, in a root frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptedFacts {
    root: PersistentIdentifier,
    unit_nanoseconds: u64,
    /// The dates of the revisions, the first at revision 0: no revision expires.
    dates: Vec<Date>,
    rows: Vec<TrailRow>,
    bodies: Vec<Body>,
}

impl ScriptedFacts {
    /// A universe started at revision 0 and the date `date`, in the root frame `root`, with a unit
    /// of a second: its bodies `bodies` and a first row of trail that places them.
    pub fn started(root: PersistentIdentifier, date: Date, bodies: Vec<Body>) -> Self {
        let mut started = Self {
            root,
            unit_nanoseconds: 1_000_000_000,
            dates: Vec::new(),
            rows: Vec::new(),
            bodies: Vec::new(),
        };
        started.commit(date, bodies);
        started
    }

    /// Commits the next revision at the date `date`, with its bodies `bodies` and a row of trail
    /// that places them, its head.
    pub fn commit(&mut self, date: Date, bodies: Vec<Body>) {
        let revision = Revision {
            number: self.dates.len() as u64,
        };
        self.dates.push(date);
        self.rows.push(TrailRow {
            revision,
            date,
            bodies: bodies
                .iter()
                .map(|body| TrailBody {
                    identifier: body.identifier,
                    position: body.position,
                    segment: 0,
                })
                .collect(),
        });
        self.bodies = bodies;
    }
}

impl ForReadingUniverses for ScriptedFacts {
    fn read(&self, request: Request) -> Result<Sealed<Facts>, Refusal> {
        let (revision, scope, fields) = match request {
            Request::Facts {
                revision,
                scope,
                fields,
            } => (revision, scope, fields),
            Request::Preview => return Err(Refusal::NotYetOffered(Unoffered::Preview)),
            Request::Causes => return Err(Refusal::NotYetOffered(Unoffered::Causes)),
            Request::Checkpoint => return Err(Refusal::NotYetOffered(Unoffered::Checkpoint)),
        };
        if fields.predicted_path {
            return Err(Refusal::NotYetOffered(Unoffered::PredictedPath));
        }
        if scope != self.root {
            return Err(Refusal::IncompatibleScope { root: self.root });
        }
        let newest = Revision {
            number: self.dates.len() as u64 - 1,
        };
        let date = usize::try_from(revision.number)
            .ok()
            .and_then(|index| self.dates.get(index))
            .copied()
            .ok_or(Refusal::NotYetCommitted { newest })?;
        let bodies = if fields.bodies {
            if revision != newest {
                return Err(Refusal::Expired(Window {
                    oldest: newest,
                    date: self.dates[self.dates.len() - 1],
                }));
            }
            Some(self.bodies.clone())
        } else {
            None
        };
        let trail = fields.trail.then(|| Trail {
            window: Window {
                oldest: Revision { number: 0 },
                date: self.dates[0],
            },
            rows: self
                .rows
                .iter()
                .filter(|row| row.revision <= revision)
                .cloned()
                .collect(),
        });
        Ok(Sealed::new(
            revision,
            date,
            self.unit_nanoseconds,
            self.root,
            Facts { bodies, trail },
        ))
    }
}
