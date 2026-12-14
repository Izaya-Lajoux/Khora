//! The roles: bind a player to a universe through a session, and run that session on the clock
//! of the host.

use role_domain::{ClockFault, Pace, Reading, Session};
use role_driven_port_for_advancing_universes::{
    self as advancing, Advanced, ForAdvancingUniverses, StartingUniverse,
};
use role_driving_port_for_managing_sessions::{self as managing, ForManagingSessions};
use role_driving_port_for_observing_universes::{
    self as observing, ForObservingUniverses, Observation,
};
use role_driving_port_for_running_sessions::{
    self as running, Elapsed, ForRunningSessions, Progress,
};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The roles of one player, on one universe at a time.
///
/// The clock and the front ends call it from different threads, so it keeps its state behind
/// one lock: one writer at a time (OWNERSHIP-1).
#[derive(Debug)]
pub struct Roles<Universe> {
    state: Mutex<State<Universe>>,
}

#[derive(Debug)]
struct State<Universe> {
    universe: Universe,
    session: Option<(Session, Advanced)>,
}

impl<Universe> Roles<Universe> {
    pub const fn new(universe: Universe) -> Self {
        Self {
            state: Mutex::new(State {
                universe,
                session: None,
            }),
        }
    }

    /// The state, even after a panic of another thread that held it: each request leaves it
    /// whole, since a request writes it only once its outcome is known.
    fn state(&self) -> MutexGuard<'_, State<Universe>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<Universe: ForAdvancingUniverses> ForRunningSessions for Roles<Universe> {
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

impl<Universe: ForAdvancingUniverses> ForManagingSessions for Roles<Universe> {
    fn manage(&self, request: managing::Request) -> Result<managing::State, managing::Refusal> {
        let mut state = self.state();
        let State { universe, session } = &mut *state;
        let (session, reached) = match request {
            managing::Request::Start(managing::StartingUniverse::Empty) => {
                // The roles offer only the empty universe, which no universe refuses (START-1):
                // the contract of for-advancing-universes, in the tests of configurator-batch,
                // holds the simulation and its test double to it.
                let started = universe
                    .start(StartingUniverse::Empty)
                    .unwrap_or_else(|unfit| {
                        unreachable!("the empty universe was refused: {unfit:?}")
                    });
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

impl<Universe> ForObservingUniverses for Roles<Universe> {
    fn observe(&self) -> Result<Observation, observing::Refusal> {
        let state = self.state();
        let (session, reached) = state
            .session
            .as_ref()
            .ok_or(observing::Refusal::NoSession)?;
        Ok(Observation {
            date: reached.date,
            revision: reached.revision,
            unit_nanoseconds: reached.unit_nanoseconds,
            paused: session.is_paused(),
            pace_nanoseconds_per_second: session.pace().nanoseconds_per_second,
        })
    }
}
