//! The roles: bind a player to a universe through a session, run that session on the clock of
//! the host, and let the player observe the universe.

use role_domain::{ClockFault, Pace, Reading, Session};
use role_driven_port_for_advancing_universes::{
    self as advancing, Advanced, ForAdvancingUniverses, StartingUniverse, UnfitUniverse,
};
use role_driven_port_for_reading_universes::{self as reading, Fields, ForReadingUniverses};
use role_driving_port_for_managing_sessions::{self as managing, ForManagingSessions};
use role_driving_port_for_observing_universes::{
    self as observing, ForObservingUniverses, Observation, ObservedBody, ObservedTrailBody,
    ObservedTrailRow,
};
use role_driving_port_for_running_sessions::{
    self as running, Elapsed, ForRunningSessions, Progress,
};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The roles of one player, on one universe at a time, which they advance through `Universe` and
/// read through `Reader`.
///
/// The clock and the front ends call it from different threads, so it keeps its state behind
/// one lock: one writer at a time (OWNERSHIP-1). An observation reads the universe under the same
/// lock, so the revision that it reads is the one that the session reached.
#[derive(Debug)]
pub struct Roles<Universe, Reader> {
    state: Mutex<State<Universe>>,
    reader: Reader,
}

#[derive(Debug)]
struct State<Universe> {
    universe: Universe,
    session: Option<(Session, Advanced)>,
}

impl<Universe, Reader> Roles<Universe, Reader> {
    pub const fn new(universe: Universe, reader: Reader) -> Self {
        Self {
            state: Mutex::new(State {
                universe,
                session: None,
            }),
            reader,
        }
    }

    /// The state, even after a panic of another thread that held it: each request leaves it
    /// whole, since a request writes it only once its outcome is known.
    fn state(&self) -> MutexGuard<'_, State<Universe>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<Universe: ForAdvancingUniverses, Reader> ForRunningSessions for Roles<Universe, Reader> {
    fn run(&self, elapsed: Elapsed) -> Result<Progress, running::Refusal> {
        let mut state = self.state();
        let State { universe, session } = &mut *state;
        let (session, reached) = session.as_mut().ok_or(running::Refusal::NoSession)?;
        let owed = session
            .read_clock(Reading {
                nanoseconds: elapsed.nanoseconds,
            })
            .map_err(|ClockFault::Backwards| running::Refusal::Backwards)?;
        // While paused, nothing is owed beyond the date reached, so the universe is not called
        // at all (PACE-6).
        if owed > reached.date {
            // A refusal leaves the date reached as it was, and the next reading asks again.
            *reached = universe.advance(owed).map_err(|refusal| match refusal {
                advancing::Refusal::NoUniverse => running::Refusal::NoUniverse,
                advancing::Refusal::UnsafeStep => running::Refusal::UnsafeStep,
            })?;
        }
        Ok(Progress {
            date: reached.date,
            revision: reached.revision,
            paused: session.is_paused(),
        })
    }
}

/// The universe that the roles ask for, in the terms of their driven port.
const fn starting(universe: managing::StartingUniverse) -> StartingUniverse {
    match universe {
        managing::StartingUniverse::Empty => StartingUniverse::Empty,
        managing::StartingUniverse::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
        } => StartingUniverse::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
        },
    }
}

const fn unfit(unfit: UnfitUniverse) -> managing::UnfitUniverse {
    match unfit {
        UnfitUniverse::EccentricityOutsideTheEllipse => {
            managing::UnfitUniverse::EccentricityOutsideTheEllipse
        }
        UnfitUniverse::SemiMajorAxisNotPositive => {
            managing::UnfitUniverse::SemiMajorAxisNotPositive
        }
        UnfitUniverse::NoMassParameter => managing::UnfitUniverse::NoMassParameter,
        UnfitUniverse::OrbitBeyondTheFrame => managing::UnfitUniverse::OrbitBeyondTheFrame,
        UnfitUniverse::StepBelowTheUnit => managing::UnfitUniverse::StepBelowTheUnit,
    }
}

impl<Universe: ForAdvancingUniverses, Reader> ForManagingSessions for Roles<Universe, Reader> {
    fn manage(&self, request: managing::Request) -> Result<managing::State, managing::Refusal> {
        let mut state = self.state();
        let State { universe, session } = &mut *state;
        let (session, reached) = match request {
            managing::Request::Start(asked) => {
                // A universe refused leaves the earlier session, if any, as it was.
                let started = universe
                    .start(starting(asked))
                    .map_err(|refused| managing::Refusal::UnfitUniverse(unfit(refused)))?;
                session.insert((
                    Session::new(started.date, started.unit_nanoseconds),
                    started,
                ))
            }
            managing::Request::Pause => {
                let current = current_session(session)?;
                current.0.pause();
                current
            }
            managing::Request::Resume => {
                let current = current_session(session)?;
                current.0.resume();
                current
            }
            managing::Request::SetPace {
                nanoseconds_per_second,
            } => {
                let current = current_session(session)?;
                if nanoseconds_per_second == 0 {
                    return Err(managing::Refusal::ZeroPace);
                }
                current.0.set_pace(Pace {
                    nanoseconds_per_second,
                });
                current
            }
        };
        Ok(managing::State {
            date: reached.date,
            revision: reached.revision,
            paused: session.is_paused(),
            pace_nanoseconds_per_second: session.pace().nanoseconds_per_second,
        })
    }
}

/// The session that every request but a start needs.
fn current_session(
    session: &mut Option<(Session, Advanced)>,
) -> Result<&mut (Session, Advanced), managing::Refusal> {
    session.as_mut().ok_or(managing::Refusal::NoSession)
}

/// A watcher perceives every body of the universe, in its root frame, and the trail of the bodies,
/// both read in one answer, at one revision. Any refusal of the universe leaves the observation
/// unanswered: the revision asked is the one that the session reached, in the frame that the start
/// named, and the trail retains it, so none is expected.
impl<Universe, Reader: ForReadingUniverses> ForObservingUniverses for Roles<Universe, Reader> {
    fn observe(&self) -> Result<Observation, observing::Refusal> {
        let state = self.state();
        let (session, reached) = state
            .session
            .as_ref()
            .ok_or(observing::Refusal::NoSession)?;
        let (_, facts) = self
            .reader
            .read(reading::Request::Facts {
                revision: reached.revision,
                scope: reached.root_frame,
                fields: Fields {
                    bodies: true,
                    trail: true,
                    ..Fields::default()
                },
            })
            .map_err(|_refusal| observing::Refusal::Unanswered)?
            .into_parts();
        let bodies = facts
            .bodies
            .unwrap_or_default()
            .into_iter()
            .map(|body| ObservedBody {
                identifier: body.identifier,
                mass_parameter: body.mass_parameter,
                position: body.position,
            })
            .collect();
        let trail = facts
            .trail
            .map_or_else(Vec::new, |trail| trail.rows)
            .into_iter()
            .map(|row| ObservedTrailRow {
                date: row.date,
                bodies: row
                    .bodies
                    .into_iter()
                    .map(|body| ObservedTrailBody {
                        identifier: body.identifier,
                        position: body.position,
                        segment: body.segment,
                    })
                    .collect(),
            })
            .collect();
        Ok(Observation {
            date: reached.date,
            revision: reached.revision,
            unit_nanoseconds: reached.unit_nanoseconds,
            paused: session.is_paused(),
            pace_nanoseconds_per_second: session.pace().nanoseconds_per_second,
            bodies,
            trail,
        })
    }
}
