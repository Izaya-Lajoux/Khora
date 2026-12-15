//! The roles, through their driving port for-observing-universes, with a scripted universe in
//! place of the simulation.

use role_application::Roles;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driven_adapter_for_reading_universes_test_double::ScriptedFacts;
use role_driven_port_for_reading_universes::Body;
use role_driving_port_for_managing_sessions::{ForManagingSessions, Request, StartingUniverse};
use role_driving_port_for_observing_universes::{
    ForObservingUniverses, ObservedBody, ObservedTrailBody, ObservedTrailRow, Refusal,
};
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};
use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier};

const SECOND: u64 = 1_000_000_000;

/// The root frame of the scripted universe, as `ScriptedUniverse` names it.
const ROOT: PersistentIdentifier = PersistentIdentifier { number: 1 };

/// A body of identifier `number`, at the cell of code `code` of a frame of leaf edge 2²⁰ m.
fn body(number: u64, code: u64) -> Body {
    Body {
        identifier: PersistentIdentifier { number },
        mass_parameter: MassParameter::new(1.0).unwrap(),
        position: ExactPosition::new(ROOT, 20, code, [0; 3]).unwrap(),
        velocity: [0.0; 3],
    }
}

/// The facts of a universe of two bodies, at revision 0 and the date 0, then at each later date
/// of `dates`, one revision each, the second body one cell further at each.
fn facts(dates: &[i64]) -> ScriptedFacts {
    let mut facts = ScriptedFacts::started(ROOT, Date { units: 0 }, vec![body(2, 0), body(3, 8)]);
    for (cells, units) in (1..).zip(dates) {
        facts.commit(Date { units: *units }, vec![body(2, 0), body(3, 8 + cells)]);
    }
    facts
}

#[test]
fn an_observation_before_any_session_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default(), facts(&[]));
    assert_eq!(roles.observe(), Err(Refusal::NoSession));
}

/// OBSERVATION-1: every view states the date of its data, and the bodies that it holds are those
/// of its revision.
#[test]
fn an_observation_states_its_date_and_its_revision_and_holds_the_bodies_of_that_revision() {
    let roles = Roles::new(ScriptedUniverse::default(), facts(&[86_400]));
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
    let observed = |each: Body| ObservedBody {
        identifier: each.identifier,
        mass_parameter: each.mass_parameter,
        position: each.position,
    };
    assert_eq!(
        observation.bodies,
        [observed(body(2, 0)), observed(body(3, 9))]
    );
}

/// OBSERVATION-7: the observation holds the rows of the trail up to its revision, from the oldest,
/// each body at its exact position and in its segment, read in the same answer as the bodies.
#[test]
fn an_observation_holds_the_trail_up_to_its_revision() {
    let roles = Roles::new(ScriptedUniverse::default(), facts(&[86_400]));
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    roles.run(Elapsed { nanoseconds: 0 }).unwrap();
    roles
        .run(Elapsed {
            nanoseconds: SECOND,
        })
        .unwrap();
    let row = |units, bodies: [Body; 2]| ObservedTrailRow {
        date: Date { units },
        bodies: bodies
            .map(|each| ObservedTrailBody {
                identifier: each.identifier,
                position: each.position,
                segment: 0,
            })
            .to_vec(),
    };
    assert_eq!(
        roles.observe().unwrap().trail,
        [
            row(0, [body(2, 0), body(3, 8)]),
            row(86_400, [body(2, 0), body(3, 9)]),
        ]
    );
}

/// The universe has no facts for the revision that the session reached: the observation is
/// refused rather than drawn from another revision.
#[test]
fn an_observation_that_the_universe_does_not_answer_is_refused() {
    let roles = Roles::new(ScriptedUniverse::default(), facts(&[]));
    roles
        .manage(Request::Start(StartingUniverse::Empty))
        .unwrap();
    roles.run(Elapsed { nanoseconds: 0 }).unwrap();
    roles
        .run(Elapsed {
            nanoseconds: SECOND,
        })
        .unwrap();
    assert_eq!(roles.observe(), Err(Refusal::Unanswered));
}

#[test]
fn two_front_ends_observe_one_clock() {
    // CRITERION-ARCHITECTURE-14 (CLOCK-1, CLOCK-2): two front ends read the session that one
    // clock runs; no request of a front end can carry an elapsed time, since the requests of
    // for-managing-sessions hold none, so zero are accepted.
    let roles = Roles::new(ScriptedUniverse::default(), facts(&[2 * 86_400]));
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
