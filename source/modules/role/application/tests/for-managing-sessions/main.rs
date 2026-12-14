//! The roles, through their driving port for-managing-sessions, with a scripted universe in place
//! of the simulation.

use role_application::Roles;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driven_adapter_for_reading_universes_test_double::ScriptedFacts;
use role_driven_port_for_advancing_universes as advancing;
use role_driving_port_for_managing_sessions::{
    ForManagingSessions, Refusal, Request, StartingUniverse, UnfitUniverse,
};
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};
use shared_kernel::{Date, MassParameter, PersistentIdentifier};

const SECOND: u64 = 1_000_000_000;

/// A reader of the universe, which no request of this file asks.
fn unread() -> ScriptedFacts {
    ScriptedFacts::started(
        PersistentIdentifier { number: 1 },
        Date { units: 0 },
        Vec::new(),
    )
}

#[test]
fn a_request_before_any_session_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default(), unread());
    assert_eq!(roles.manage(Request::Pause), Err(Refusal::NoSession));
}

#[test]
fn a_session_starts_running_at_one_day_per_second() {
    let roles = Roles::new(ScriptedUniverse::default(), unread());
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
    let roles = Roles::new(ScriptedUniverse::default(), unread());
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
    let roles = Roles::new(ScriptedUniverse::default(), unread());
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

/// A universe that cannot start is refused with its reason, and the earlier session goes on, at
/// its date and its pace.
#[test]
fn a_universe_that_cannot_start_is_refused_and_the_earlier_session_goes_on() {
    let universe = ScriptedUniverse::default()
        .then_unfit(advancing::UnfitUniverse::EccentricityOutsideTheEllipse);
    let roles = Roles::new(universe, unread());
    let started = roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    let primary = MassParameter::new(1.0).unwrap();
    let refused = roles.manage(Request::Start(StartingUniverse::TwoBody {
        primary,
        secondary: primary,
        semi_major_axis_metres: 1,
        eccentricity_millionths: 1_000_000,
        seed: 0,
    }));
    assert_eq!(
        refused,
        Err(Refusal::UnfitUniverse(
            UnfitUniverse::EccentricityOutsideTheEllipse
        ))
    );
    assert_eq!(roles.manage(Request::Resume), Ok(started));
}
