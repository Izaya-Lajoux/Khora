//! The roles, through their driving port for-running-sessions, with a scripted universe in place
//! of the simulation.

use role_application::Roles;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driven_adapter_for_reading_universes_test_double::ScriptedFacts;
use role_driven_port_for_advancing_universes as advancing;
use role_driving_port_for_managing_sessions::{ForManagingSessions, Request, StartingUniverse};
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions, Refusal};
use shared_kernel::{Date, PersistentIdentifier};

const SECOND: u64 = 1_000_000_000;

/// A reader of the universe, which no request of this file asks.
fn unread() -> ScriptedFacts {
    ScriptedFacts::started(
        PersistentIdentifier { number: 1 },
        Date { units: 0 },
        Vec::new(),
    )
}
const DAY: i64 = 86_400;

fn at(seconds: u64) -> Elapsed {
    Elapsed {
        nanoseconds: seconds * SECOND,
    }
}

fn started(universe: ScriptedUniverse) -> Roles<ScriptedUniverse, ScriptedFacts> {
    let roles = Roles::new(universe, unread());
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    roles
}

#[test]
fn a_reading_before_any_session_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default(), unread());
    assert_eq!(roles.run(at(1)), Err(Refusal::NoSession));
}

#[test]
fn the_date_advances_with_no_input_by_the_time_run_times_the_pace() {
    // TIMELINE-3: the player does nothing; the clock alone moves the date.
    let roles = started(ScriptedUniverse::default());
    let dates: Vec<Date> = [10, 11, 13]
        .into_iter()
        .map(|seconds| roles.run(at(seconds)).unwrap().date)
        .collect();
    assert_eq!(
        dates,
        [
            Date { units: 0 },
            Date { units: DAY },
            Date { units: 3 * DAY },
        ]
    );
}

#[test]
fn a_paused_session_asks_nothing_of_the_universe() {
    // PACE-6: while paused, the simulation does not advance.
    let universe = ScriptedUniverse::default();
    let requests = universe.requests();
    let roles = started(universe);
    roles.run(at(0)).unwrap();
    roles.manage(Request::Pause).unwrap();
    let paused = roles.run(at(5)).unwrap();
    assert_eq!(paused.date, Date { units: 0 });
    assert!(paused.paused);
    assert_eq!(*requests.lock().unwrap(), [None]);
}

#[test]
fn a_refused_advance_keeps_the_date_reached_and_the_next_reading_asks_again() {
    let universe = ScriptedUniverse::refusing(advancing::Refusal::NoUniverse);
    let requests = universe.requests();
    let roles = started(universe);
    roles.run(at(0)).unwrap();
    for seconds in [1, 2] {
        assert_eq!(roles.run(at(seconds)), Err(Refusal::NoUniverse));
    }
    assert_eq!(
        roles.manage(Request::Pause).unwrap().date,
        Date { units: 0 }
    );
    assert_eq!(requests.lock().unwrap().len(), 3);
}

#[test]
fn a_reading_that_goes_back_is_refused() {
    let roles = started(ScriptedUniverse::default());
    roles.run(at(2)).unwrap();
    assert_eq!(roles.run(at(1)), Err(Refusal::Backwards));
}

/// A step that the universe cannot take, such as a drift out of its frame: the reading is refused
/// with it, the date reached stays, and the next reading asks again.
#[test]
fn a_step_that_the_universe_cannot_take_is_refused_and_the_date_reached_stays() {
    let universe = ScriptedUniverse::refusing(advancing::Refusal::UnsafeStep);
    let requests = universe.requests();
    let roles = started(universe);
    roles.run(at(0)).unwrap();
    for seconds in [1, 2] {
        assert_eq!(roles.run(at(seconds)), Err(Refusal::UnsafeStep));
    }
    assert_eq!(
        roles.manage(Request::Pause).unwrap().date,
        Date { units: 0 }
    );
    assert_eq!(requests.lock().unwrap().len(), 3);
}
