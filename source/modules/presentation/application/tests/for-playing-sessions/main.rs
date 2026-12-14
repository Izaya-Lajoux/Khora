//! The presentation, through its driving port for-playing-sessions, against recorded
//! observations and refusals, with no window.

use presentation_application::Presentation;
use presentation_driven_adapter_for_managing_sessions_test_double::RecordingSessions;
use presentation_driven_adapter_for_observing_universes_test_double::RecordedObservations;
use presentation_driven_port_for_managing_sessions::{
    Refusal as SessionRefusal, Request as SessionRequest, UnfitUniverse,
};
use presentation_driven_port_for_observing_universes::{Observation, ObservedBody, Refusal};
use presentation_driving_port_for_playing_sessions::{
    Direction, ForPlayingSessions, Request, Viewpoint,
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

/// A body of identifier `number` and mass parameter `mass_parameter`, at the lower corner of the
/// cell of indices (`x`, 0, 0) of a frame of leaf edge 2²⁰ m: its code holds x in every third bit.
fn body(number: u64, mass_parameter: f32, x: u64) -> ObservedBody {
    let code = (0..21).map(|level| ((x >> level) & 1) << (3 * level)).sum();
    ObservedBody {
        identifier: PersistentIdentifier { number },
        mass_parameter: MassParameter::new(mass_parameter).unwrap(),
        position: ExactPosition::new(PersistentIdentifier { number: 3 }, 20, code, [0; 3]).unwrap(),
    }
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
