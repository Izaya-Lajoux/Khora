//! The contract of the driven port for-reading-universes of role, held by the connector to the
//! simulation of this configuration and by the test double that the tests of role may use in its
//! place: the double must not let a test of role pass on what the simulation would not do.
//! Only a configurator may depend on both, so the contract runs here (DEPENDENCY-2,
//! DEPENDENCY-8).

use role_driven_adapter_for_advancing_universes_simulation::Simulation as Advancing;
use role_driven_adapter_for_reading_universes_simulation::Simulation as Reading;
use role_driven_adapter_for_reading_universes_test_double::ScriptedFacts;
use role_driven_port_for_advancing_universes::{ForAdvancingUniverses, StartingUniverse};
use role_driven_port_for_reading_universes::{
    Facts, Fields, ForReadingUniverses, Refusal, Request, Unoffered, Window,
};
use shared_kernel::{Date, MassParameter, PersistentIdentifier, Revision};
use simulation_application::{Reader, simulation};

fn facts(revision: u64, scope: PersistentIdentifier, bodies: bool, trail: bool) -> Request {
    Request::Facts {
        revision: Revision { number: revision },
        scope,
        fields: Fields {
            bodies,
            trail,
            predicted_path: false,
        },
    }
}

/// The contract, on a universe of two revisions in the root frame `root`: each answer is sealed
/// with the revision, the date and the scope asked, and holds no row of trail above its revision;
/// the last row of an answer is the head of its revision, at its date, and the bodies of the last
/// revision stand where its head places them; the bodies of an older revision are expired, naming
/// the last; a later revision is not yet committed, naming the last; a scope other than the root
/// is incompatible, naming the root; and the requests not yet offered are refused as such.
fn holds_the_contract(universe: &impl ForReadingUniverses, root: PersistentIdentifier) {
    let last = universe.read(facts(1, root, true, true)).unwrap();
    assert_eq!(
        (last.revision(), last.scope()),
        (Revision { number: 1 }, root)
    );
    let (last_date, Facts { bodies, trail }) = last.into_parts();
    let (bodies, trail) = (bodies.unwrap(), trail.unwrap());
    assert_eq!(trail.window.oldest, Revision { number: 0 });
    let head = &trail.rows[trail.rows.len() - 1];
    assert_eq!(
        (head.revision, head.date),
        (Revision { number: 1 }, last_date)
    );
    let placed: Vec<_> = head
        .bodies
        .iter()
        .map(|body| (body.identifier, body.position))
        .collect();
    let answered: Vec<_> = bodies
        .iter()
        .map(|body| (body.identifier, body.position))
        .collect();
    assert_eq!(placed, answered);

    let first = universe.read(facts(0, root, false, true)).unwrap();
    assert_eq!(first.revision(), Revision { number: 0 });
    let (first_date, first_facts) = first.into_parts();
    assert_eq!(first_facts.bodies, None);
    let rows = first_facts.trail.unwrap().rows;
    assert!(
        rows.iter()
            .all(|row| row.revision == Revision { number: 0 })
    );
    assert_eq!(rows[rows.len() - 1].date, first_date);

    assert_eq!(
        universe.read(facts(0, root, true, false)),
        Err(Refusal::Expired(Window {
            oldest: Revision { number: 1 },
            date: last_date,
        }))
    );
    assert_eq!(
        universe.read(facts(2, root, false, true)),
        Err(Refusal::NotYetCommitted {
            newest: Revision { number: 1 }
        })
    );
    let elsewhere = PersistentIdentifier {
        number: root.number + 1,
    };
    assert_eq!(
        universe.read(facts(1, elsewhere, false, true)),
        Err(Refusal::IncompatibleScope { root })
    );
    let predicted_path = Request::Facts {
        revision: Revision { number: 1 },
        scope: root,
        fields: Fields {
            predicted_path: true,
            ..Fields::default()
        },
    };
    for (request, unoffered) in [
        (Request::Preview, Unoffered::Preview),
        (Request::Causes, Unoffered::Causes),
        (Request::Checkpoint, Unoffered::Checkpoint),
        (predicted_path, Unoffered::PredictedPath),
    ] {
        assert_eq!(
            universe.read(request),
            Err(Refusal::NotYetOffered(unoffered))
        );
    }
}

/// The roles start the Sun and the Earth on a circle of 1 au, and advance it by a day: revision
/// 1. The root frame takes the identifier after those of the two bodies.
#[test]
fn the_simulation_holds_the_contract() {
    let [primary, secondary] =
        [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap());
    let (writer, reader) = simulation();
    let mut advancing = Advancing(writer);
    advancing
        .start(StartingUniverse::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres: 149_597_870_700,
            eccentricity_millionths: 0,
            seed: 137,
        })
        .unwrap();
    advancing.advance(Date { units: 86_400 }).unwrap();
    holds_the_contract(&Reading(&reader), PersistentIdentifier { number: 3 });
}

/// The double, scripted with the bodies of the simulation at its two revisions, as a test of role
/// would script it.
#[test]
fn the_test_double_holds_the_contract() {
    let root = PersistentIdentifier { number: 3 };
    let [primary, secondary] =
        [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap());
    let (writer, reader) = simulation();
    let mut advancing = Advancing(writer);
    advancing
        .start(StartingUniverse::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres: 149_597_870_700,
            eccentricity_millionths: 0,
            seed: 137,
        })
        .unwrap();
    let bodies_at = |reader: &Reader, revision: u64| {
        Reading(reader)
            .read(facts(revision, root, true, false))
            .unwrap()
            .into_parts()
    };
    let (start, at_start) = bodies_at(&reader, 0);
    let mut scripted = ScriptedFacts::started(root, start, at_start.bodies.unwrap());
    advancing.advance(Date { units: 86_400 }).unwrap();
    let (date, after) = bodies_at(&reader, 1);
    scripted.commit(date, after.bodies.unwrap());
    holds_the_contract(&scripted, root);
}
