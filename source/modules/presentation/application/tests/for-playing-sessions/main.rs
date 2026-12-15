//! The presentation, through its driving port for-playing-sessions, against recorded
//! observations and refusals, with no window.

use presentation_application::Presentation;
use presentation_driven_adapter_for_managing_sessions_test_double::RecordingSessions;
use presentation_driven_adapter_for_observing_universes_test_double::RecordedObservations;
use presentation_driven_port_for_managing_sessions::{
    Refusal as SessionRefusal, Request as SessionRequest, UnfitUniverse,
};
use presentation_driven_port_for_observing_universes::{
    Observation, ObservedBody, ObservedTrailBody, ObservedTrailRow, Refusal,
};
use presentation_driving_port_for_playing_sessions::{
    Direction, Drawing, DrawnBody, DrawnLine, ForPlayingSessions, Request, Viewpoint,
};
use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier, Revision};

const SECOND: u64 = 1_000_000_000;

fn observation(units: i64, paused: bool) -> Observation {
    Observation {
        date: Date { units },
        revision: Revision { number: 7 },
        unit_nanoseconds: SECOND,
        paused,
        pace_nanoseconds_per_second: 86_400 * SECOND,
        bodies: Vec::new(),
        trail: Vec::new(),
    }
}

#[test]
fn a_view_states_its_date_first() {
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Ok(observation(86_400 + 61, false))]),
        &sessions,
    );
    let view = presentation.play(Request::Look);
    assert_eq!(
        view.lines,
        [
            "date: day 1, 00:01:01",
            "revision: 7",
            "pace: 1 day per second",
            "viewpoint: 0 m east, 0 m north",
        ]
    );
    assert_eq!(view.feedback, None);
}

#[test]
fn requests_about_the_session_go_to_the_roles_and_a_pan_does_not() {
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Ok(observation(0, true))]),
        &sessions,
    );
    for request in [
        Request::StartEmptyUniverse,
        Request::Pan(Direction::Right),
        Request::Pause,
        Request::Resume,
        Request::SetPace {
            seconds_per_second: 60,
        },
    ] {
        presentation.play(request);
    }
    assert_eq!(
        sessions.received(),
        [
            SessionRequest::StartEmptyUniverse,
            SessionRequest::Pause,
            SessionRequest::Resume,
            SessionRequest::SetPace {
                nanoseconds_per_second: 60 * SECOND
            },
        ]
    );
}

#[test]
fn a_toggle_asks_the_roles_for_the_other_state_of_the_session() {
    let toggled = |observation: Result<Observation, Refusal>| {
        let sessions = RecordingSessions::default();
        let mut presentation =
            Presentation::new(RecordedObservations::new(vec![observation]), &sessions);
        presentation.play(Request::TogglePause);
        sessions.received()
    };
    assert_eq!(toggled(Ok(observation(0, true))), [SessionRequest::Resume]);
    assert_eq!(toggled(Ok(observation(0, false))), [SessionRequest::Pause]);
    // With no session, the roles refuse the pause.
    assert_eq!(toggled(Err(Refusal::NoSession)), [SessionRequest::Pause]);
}

#[test]
fn a_pan_moves_the_viewpoint_and_grants_nothing() {
    // VIEWPOINT-1: the pan reaches no role.
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Ok(observation(0, false))]),
        &sessions,
    );
    presentation.play(Request::Pan(Direction::Left));
    let view = presentation.play(Request::Pan(Direction::Up));
    assert_eq!(
        view.viewpoint,
        Viewpoint {
            east_metres: -149_597_870_700,
            north_metres: 149_597_870_700,
        }
    );
    assert!(sessions.received().is_empty());
}

#[test]
fn a_refusal_of_the_roles_shows_as_feedback_with_the_view() {
    let sessions = RecordingSessions::refusing(SessionRefusal::NoSession);
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Err(Refusal::NoSession)]),
        &sessions,
    );
    let view = presentation.play(Request::Pause);
    assert_eq!(
        view.feedback.as_deref(),
        Some("no session: start one in an empty universe")
    );
    assert_eq!(view.lines[0], "no session: start one in an empty universe");
}

#[test]
fn a_pace_of_zero_is_refused_in_words_for_the_player() {
    let sessions = RecordingSessions::refusing(SessionRefusal::ZeroPace);
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Ok(observation(0, false))]),
        &sessions,
    );
    let view = presentation.play(Request::SetPace {
        seconds_per_second: 0,
    });
    assert_eq!(
        view.feedback.as_deref(),
        Some("a pace of zero: pause instead")
    );
}

#[test]
fn a_pace_beyond_what_a_pace_holds_is_refused_before_the_roles() {
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Ok(observation(0, false))]),
        &sessions,
    );
    let view = presentation.play(Request::SetPace {
        seconds_per_second: u64::MAX,
    });
    assert!(view.feedback.is_some());
    assert!(sessions.received().is_empty());
}

/// The lower corner of the cell of indices (`x`, `y`, 0) of a frame of leaf edge 2²⁰ m: its code
/// holds x in every third bit from bit 0, and y from bit 1.
fn position(x: u64, y: u64) -> ExactPosition {
    let code = (0..21)
        .map(|level| ((x >> level) & 1) << (3 * level) | ((y >> level) & 1) << (3 * level + 1))
        .sum();
    ExactPosition::new(PersistentIdentifier { number: 3 }, 20, code, [0; 3]).unwrap()
}

/// A body of identifier `number` and mass parameter `mass_parameter`, at the lower corner of the
/// cell of indices (`x`, 0, 0).
fn body(number: u64, mass_parameter: f32, x: u64) -> ObservedBody {
    ObservedBody {
        identifier: PersistentIdentifier { number },
        mass_parameter: MassParameter::new(mass_parameter).unwrap(),
        position: position(x, 0),
    }
}

/// A row of the trail at `units`, with the bodies `1` and `2` at the cells of indices `first` and
/// `second`.
fn row(units: i64, first: (u64, u64), second: (u64, u64)) -> ObservedTrailRow {
    let at = |number, (x, y)| ObservedTrailBody {
        identifier: PersistentIdentifier { number },
        position: position(x, y),
        segment: 0,
    };
    ObservedTrailRow {
        date: Date { units },
        bodies: vec![at(1, first), at(2, second)],
    }
}

/// The drawing centres on the heaviest body and fits the farthest point at 0.9 of the half side of
/// the view. That point is on the trail, as at apoapsis while the body is at periapsis: body 2
/// started 12 cells north and now lies 9 cells east, so a unit of the view spans 12 / 0.9 cells,
/// the start of its trail lies at 0.9 north and the body at 9 × 0.9 / 12 = 0.675 east; the
/// heaviest stays at the centre.
#[test]
fn a_view_draws_the_bodies_and_their_trail_framed_around_the_heaviest() {
    let sessions = RecordingSessions::default();
    let mut seen = observation(0, false);
    seen.bodies = vec![body(1, 1e20, 1_000), body(2, 1e14, 1_009)];
    seen.trail = vec![
        row(0, (1_000, 0), (1_000, 12)),
        row(60, (1_000, 0), (1_009, 0)),
    ];
    let mut presentation = Presentation::new(RecordedObservations::new(vec![Ok(seen)]), &sessions);
    let drawing = presentation.play(Request::Look).drawing;
    assert_eq!(
        drawing.bodies,
        [
            DrawnBody {
                position: [0.0, 0.0],
                heaviest: true,
            },
            DrawnBody {
                position: [0.675, 0.0],
                heaviest: false,
            },
        ]
    );
    assert_eq!(
        drawing.trail,
        [
            DrawnLine {
                points: vec![[0.0, 0.0], [0.0, 0.0]],
                heaviest: true,
            },
            DrawnLine {
                points: vec![[0.0, 0.9], [0.675, 0.0]],
                heaviest: false,
            },
        ]
    );
}

/// The position, in cells from the centre of the frame, of a body on an ellipse of semi-major
/// axis `semi_major` cells and eccentricity `eccentricity` about a focus at the centre, at the
/// mean anomaly `mean` in radians, periapsis on the axis x: Kepler's equation, solved by Newton.
fn on_ellipse(semi_major: f64, eccentricity: f64, mean: f64) -> (u64, u64) {
    let mut eccentric = mean;
    for _ in 0..32 {
        eccentric -= (eccentric - eccentricity * eccentric.sin() - mean)
            / (1.0 - eccentricity * eccentric.cos());
    }
    let semi_minor = semi_major * (1.0 - eccentricity * eccentricity).sqrt();
    let x = semi_major * (eccentric.cos() - eccentricity);
    let y = semi_minor * eccentric.sin();
    let centre = f64::from(1_u32 << 20);
    // Positive and below 2²¹ cells, which `position` holds.
    ((centre + x).round() as u64, (centre + y).round() as u64)
}

/// Everything drawn falls inside the view, the trail as the bodies: an orbit of eccentricity
/// 0.5, after a turn and a quarter, seen just before periapsis, whose trail holds apoapsis three
/// times as far from the heaviest as the body. A frame fitted to the bodies alone leaves
/// apoapsis at 2.7 half sides from the centre.
#[test]
fn everything_drawn_falls_inside_the_view() {
    let (semi_major, eccentricity) = (100_000.0, 0.5);
    let centre = 1_u64 << 20;
    let steps = 500_u32;
    let end = -0.05;
    let start = end - 1.25 * std::f64::consts::TAU;
    let orbit: Vec<(u64, u64)> = (0..=steps)
        .map(|step| {
            let mean = start + (end - start) * f64::from(step) / f64::from(steps);
            on_ellipse(semi_major, eccentricity, mean)
        })
        .collect();
    let sessions = RecordingSessions::default();
    let mut seen = observation(0, false);
    let (x, y) = orbit[orbit.len() - 1];
    seen.bodies = vec![
        ObservedBody {
            position: position(centre, centre),
            ..body(1, 1e20, 0)
        },
        ObservedBody {
            position: position(x, y),
            ..body(2, 1e14, 0)
        },
    ];
    seen.trail = (0..)
        .zip(&orbit)
        .map(|(step, &at)| row(60 * step, (centre, centre), at))
        .collect();
    let mut presentation = Presentation::new(RecordedObservations::new(vec![Ok(seen)]), &sessions);
    let drawing = presentation.play(Request::Look).drawing;
    assert_eq!(drawing.trail.len(), 2, "a line for each body");
    let drawn: Vec<[f32; 2]> = drawing
        .bodies
        .iter()
        .map(|body| body.position)
        .chain(
            drawing
                .trail
                .iter()
                .flat_map(|line| line.points.iter().copied()),
        )
        .collect();
    let outside: Vec<&[f32; 2]> = drawn
        .iter()
        .filter(|[x, y]| x.abs() > 1.0 || y.abs() > 1.0)
        .collect();
    assert_eq!(outside, Vec::<&[f32; 2]>::new());
}

/// With no observation, the view draws nothing.
#[test]
fn a_view_with_no_session_draws_nothing() {
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Err(Refusal::NoSession)]),
        &sessions,
    );
    assert_eq!(presentation.play(Request::Look).drawing, Drawing::default());
}

/// Each body but the heaviest reads at its distance from the heaviest: 142 667 cells of 2²⁰ m are
/// 149 597 192 192 m, 0.999 995 au.
#[test]
fn a_view_writes_the_distance_of_each_body_from_the_heaviest() {
    let sessions = RecordingSessions::default();
    let mut seen = observation(0, false);
    seen.bodies = vec![body(1, 1e20, 1_000), body(2, 1e14, 1_000 + 142_667)];
    let mut presentation = Presentation::new(RecordedObservations::new(vec![Ok(seen)]), &sessions);
    let view = presentation.play(Request::Look);
    assert_eq!(view.lines[3], "body 2: 0.999995 au from body 1");
    assert_eq!(view.lines.len(), 5);
}

/// The player starts `two-body-eccentric`: the roles receive its recipe in exact numbers, and a
/// refusal of it reads in words.
#[test]
fn a_universe_of_two_bodies_starts_through_the_roles_and_its_refusal_reads_in_words() {
    let sessions = RecordingSessions::refusing(SessionRefusal::UnfitUniverse(
        UnfitUniverse::OrbitBeyondTheFrame,
    ));
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Err(Refusal::NoSession)]),
        &sessions,
    );
    let view = presentation.play(Request::StartTwoBodyEccentric);
    assert_eq!(
        view.feedback.as_deref(),
        Some("an orbit too wide to hold its bodies precisely")
    );
    let [
        SessionRequest::StartTwoBody {
            primary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
            ..
        },
    ] = sessions.received()[..]
    else {
        panic!("{:?}", sessions.received());
    };
    assert_eq!(
        (semi_major_axis_metres, eccentricity_millionths, seed),
        (149_597_870_700, 600_000, 137)
    );
    assert_eq!(primary.cubic_metres_per_square_second(), 1.327_124_4e20_f32);
}

#[test]
fn an_observation_that_the_universe_does_not_answer_reads_in_words() {
    let sessions = RecordingSessions::default();
    let mut presentation = Presentation::new(
        RecordedObservations::new(vec![Err(Refusal::Unanswered)]),
        &sessions,
    );
    let view = presentation.play(Request::Look);
    assert_eq!(
        view.lines[0],
        "the universe did not answer for its last revision"
    );
}
