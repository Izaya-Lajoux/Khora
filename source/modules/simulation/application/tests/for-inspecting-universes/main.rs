//! The simulation, through its driving port for-inspecting-universes, with no session.

use shared_kernel::{Date, MassParameter, PersistentIdentifier, Revision};
use simulation_application::{Reader, Writer, simulation};
use simulation_driving_port_for_evolving_universes::{ForEvolvingUniverses, Recipe};
use simulation_driving_port_for_inspecting_universes::{
    Fields, ForInspectingUniverses, Refusal, Request, Unoffered, Window,
};

/// The astronomical unit in metres, exact: IAU 2012 Resolution B2,
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>.
const ASTRONOMICAL_UNIT: u64 = 149_597_870_700;

/// The root frame of a universe of two bodies: the identifier after those of its bodies, 1 and 2.
const ROOT: PersistentIdentifier = PersistentIdentifier { number: 3 };

/// (GM)☉ and (GM)⊕, those of `sun-earth` in documentation/reference/test-strategy/fixtures.md:
/// IAU 2015 Resolution B3, <https://arxiv.org/abs/1510.07674>.
fn sun_and_earth() -> [MassParameter; 2] {
    [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap())
}

/// The Sun and the Earth on a circle of 1 au, with the seed of the fixtures: a step of 2¹³ s, and
/// a sample every 8 steps, the largest power of two within the dynamical time, 5.0 × 10⁶ s, over
/// 64. The writer, and one reader.
fn sun_earth() -> (Writer, Reader) {
    let [primary, secondary] = sun_and_earth();
    let (mut writer, reader) = simulation();
    writer
        .start(Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres: ASTRONOMICAL_UNIT,
            eccentricity_millionths: 0,
            seed: 137,
        })
        .unwrap();
    (writer, reader)
}

fn asking(revision: u64, bodies: bool, trail: bool) -> Request {
    Request::Facts {
        revision: Revision { number: revision },
        scope: ROOT,
        fields: Fields {
            bodies,
            trail,
            predicted_path: false,
        },
    }
}

/// After a day, 10 steps, the answer at revision 1 holds both bodies in the root frame, with
/// their mass parameters and velocities, and the trail of the start, of step 8 and of step 10,
/// whose head holds the positions of the bodies, bit for bit.
#[test]
fn the_facts_of_the_last_revision_give_every_body_in_its_exact_position_and_the_trail() {
    let (mut writer, reader) = sun_earth();
    writer.advance(Date { units: 86_400 }).unwrap();
    let answer = reader.inspect(asking(1, true, true)).unwrap();
    assert_eq!(answer.revision(), Revision { number: 1 });
    assert_eq!(answer.scope(), ROOT);
    assert_eq!(answer.unit_nanoseconds(), 1_000_000_000);
    let (date, facts) = answer.into_parts();
    assert_eq!(date, Date { units: 81_920 });
    let bodies = facts.bodies.unwrap();
    let identifiers: Vec<u64> = bodies.iter().map(|body| body.identifier.number).collect();
    assert_eq!(identifiers, [1, 2]);
    assert_eq!(
        bodies
            .iter()
            .map(|body| body.mass_parameter)
            .collect::<Vec<_>>(),
        sun_and_earth()
    );
    assert!(bodies.iter().all(|body| body.position.frame() == ROOT));
    // The Earth moves at about 29.8 km/s.
    let speed = bodies[1]
        .velocity
        .iter()
        .map(|each| each * each)
        .sum::<f64>()
        .sqrt();
    assert!((29_000.0..31_000.0).contains(&speed), "{speed}");
    let trail = facts.trail.unwrap();
    assert_eq!(
        trail.window,
        Window {
            oldest: Revision { number: 0 },
            date: Date { units: 0 },
        }
    );
    let dates: Vec<i64> = trail.rows.iter().map(|row| row.date.units).collect();
    assert_eq!(dates, [0, 8 * 8_192, 10 * 8_192]);
    let head = &trail.rows[trail.rows.len() - 1];
    let positions: Vec<_> = head.bodies.iter().map(|body| body.position).collect();
    assert_eq!(
        positions,
        bodies.iter().map(|body| body.position).collect::<Vec<_>>()
    );
}

/// After a second day, revision 1 still answers its trail as it was, no row above it, at its own
/// date; its bodies, which the simulation retains only at the last revision, are refused as
/// expired, naming revision 2.
#[test]
fn every_field_of_an_answer_is_read_at_its_revision() {
    let (mut writer, reader) = sun_earth();
    writer.advance(Date { units: 86_400 }).unwrap();
    let before = reader.inspect(asking(1, false, true)).unwrap();
    writer.advance(Date { units: 2 * 86_400 }).unwrap();
    let after = reader.inspect(asking(1, false, true)).unwrap();
    assert_eq!(after, before);
    let (date, facts) = after.into_parts();
    assert_eq!(date, Date { units: 81_920 });
    let rows = facts.trail.unwrap().rows;
    assert!(
        rows.iter()
            .all(|row| row.revision <= Revision { number: 1 })
    );
    assert_eq!(
        reader.inspect(asking(1, true, false)),
        Err(Refusal::Expired(Window {
            oldest: Revision { number: 2 },
            date: Date { units: 21 * 8_192 },
        }))
    );
}

#[test]
fn a_revision_not_yet_committed_is_refused_naming_the_newest() {
    let (_writer, reader) = sun_earth();
    assert_eq!(
        reader.inspect(asking(1, false, true)),
        Err(Refusal::NotYetCommitted {
            newest: Revision { number: 0 }
        })
    );
}

#[test]
fn a_scope_other_than_the_root_frame_is_refused_naming_it() {
    let (_writer, reader) = sun_earth();
    // The Earth is a body, not a container.
    let request = Request::Facts {
        revision: Revision { number: 0 },
        scope: PersistentIdentifier { number: 2 },
        fields: Fields::default(),
    };
    assert_eq!(
        reader.inspect(request),
        Err(Refusal::IncompatibleScope { root: ROOT })
    );
}

#[test]
fn previews_causes_checkpoints_and_predicted_paths_are_not_yet_offered() {
    let (_writer, reader) = sun_earth();
    let predicted_path = Request::Facts {
        revision: Revision { number: 0 },
        scope: ROOT,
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
            reader.inspect(request),
            Err(Refusal::NotYetOffered(unoffered))
        );
    }
}

/// An empty universe answers no body, in its root frame, 1, and a trail of dates without bodies.
#[test]
fn an_empty_universe_answers_no_body_and_inspecting_before_any_start_is_refused() {
    let (mut writer, reader) = simulation();
    assert_eq!(
        reader.inspect(asking(0, true, true)),
        Err(Refusal::NoUniverse)
    );
    writer.start(Recipe::Empty).unwrap();
    writer.advance(Date { units: 10 }).unwrap();
    let request = Request::Facts {
        revision: Revision { number: 1 },
        scope: PersistentIdentifier { number: 1 },
        fields: Fields {
            bodies: true,
            trail: true,
            predicted_path: false,
        },
    };
    let (date, facts) = reader.inspect(request).unwrap().into_parts();
    assert_eq!(date, Date { units: 10 });
    assert_eq!(facts.bodies, Some(Vec::new()));
    let rows = facts.trail.unwrap().rows;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.bodies.is_empty()));
}
