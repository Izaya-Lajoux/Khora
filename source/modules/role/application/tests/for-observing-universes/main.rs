//! The roles, through their driving port for-observing-universes, with a scripted universe in
//! place of the simulation.

use role_application::Roles;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driving_port_for_managing_sessions::{ForManagingSessions, Request, StartingUniverse};
use role_driving_port_for_observing_universes::{ForObservingUniverses, Refusal};
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};
use shared_kernel::Date;

const SECOND: u64 = 1_000_000_000;

#[test]
fn an_observation_before_any_session_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default());
    assert_eq!(roles.observe(), Err(Refusal::NoSession));
}

#[test]
fn an_observation_states_its_date_and_its_revision() {
    // OBSERVATION-1: every view states the date of its data.
    let roles = Roles::new(ScriptedUniverse::default());
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    roles.run(Elapsed { nanoseconds: 0 }).unwrap();
    roles
        .run(Elapsed {
            nanoseconds: SECOND,
        })
        .unwrap();
    let observation = roles.observe().unwrap();
    assert_eq!(observation.date, Date { units: 86_400 });
    assert_eq!(observation.revision.number, 1);
    assert_eq!(observation.unit_nanoseconds, SECOND);
}

#[test]
fn two_front_ends_observe_one_clock() {
    // CRITERION-ARCHITECTURE-14 (CLOCK-1, CLOCK-2): two front ends read the session that one
    // clock runs; no request of a front end can carry an elapsed time, since the requests of
    // for-managing-sessions hold none, so zero are accepted.
    let roles = Roles::new(ScriptedUniverse::default());
    let first: &dyn ForObservingUniverses = &roles;
    let second: &dyn ForObservingUniverses = &roles;
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    roles.run(Elapsed { nanoseconds: 0 }).unwrap();
    roles
        .run(Elapsed {
            nanoseconds: 2 * SECOND,
        })
        .unwrap();
    // An order from one front end: it changes the pace, not the time measured.
    roles
        .manage(Request::SetPace {
            nanoseconds_per_second: SECOND,
        })
        .unwrap();
    assert_eq!(first.observe(), second.observe());
    assert_eq!(first.observe().unwrap().date, Date { units: 2 * 86_400 });
}
