//! The roles, through their driving port for-managing-sessions, with a scripted universe in place
//! of the simulation.

use role_application::Roles;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driving_port_for_managing_sessions::{
    ForManagingSessions, Refusal, Request, StartingUniverse,
};
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};
use shared_kernel::Date;

const SECOND: u64 = 1_000_000_000;

#[test]
fn a_request_before_any_session_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default());
    assert_eq!(roles.manage(Request::Pause), Err(Refusal::NoSession));
}

#[test]
fn a_session_starts_running_at_one_day_per_second() {
    let roles = Roles::new(ScriptedUniverse::default());
    let state = roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    assert!(!state.paused);
    assert_eq!(state.pace_nanoseconds_per_second, 86_400 * SECOND);
    assert_eq!(state.date, Date { units: 0 });
}

#[test]
fn pause_resume_and_pace_change_what_the_clock_advances() {
    // PACE-3: pause, resume and change the pace at any moment.
    let roles = Roles::new(ScriptedUniverse::default());
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    let run = |seconds: u64| {
        roles
            .run(Elapsed {
                nanoseconds: seconds * SECOND,
            })
            .unwrap()
            .date
            .units
    };
    run(0);
    assert!(roles.manage(Request::Pause).unwrap().paused);
    assert_eq!(run(4), 0);
    assert!(!roles.manage(Request::Resume).unwrap().paused);
    let state = roles
        .manage(Request::SetPace {
            nanoseconds_per_second: 60 * SECOND,
        })
        .unwrap();
    assert_eq!(state.pace_nanoseconds_per_second, 60 * SECOND);
    assert_eq!(run(6), 120);
}

#[test]
fn a_pace_of_zero_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default());
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    assert_eq!(
        roles.manage(Request::SetPace {
            nanoseconds_per_second: 0
        }),
        Err(Refusal::ZeroPace)
    );
}
