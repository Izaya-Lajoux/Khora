//! The batch configuration, with a test double of the monotonic clock: the test calls the port
//! for-running-sessions with declared readings, in place of the clock adapter.

use presentation_driving_adapter_for_playing_sessions_standard_streams::answer;
use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};

const MILLISECOND: u64 = 1_000_000;
/// The pace at which a session starts: one day per second.
const PACE_SECONDS_PER_SECOND: u64 = 86_400;

/// One step of the declared clock, with the request that the script sends after it.
struct Step {
    reading_milliseconds: u64,
    request: Option<&'static str>,
}

const fn step(reading_milliseconds: u64, request: Option<&'static str>) -> Step {
    Step {
        reading_milliseconds,
        request,
    }
}

/// The date of the view, as its first line writes it.
fn date_line(view: &str) -> &str {
    view.lines().next().unwrap_or_default()
}

/// `date: day D, hh:mm:ss` for a count of seconds.
fn written(seconds: u64) -> String {
    format!(
        "date: day {}, {:02}:{:02}:{:02}",
        seconds / 86_400,
        seconds % 86_400 / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    )
}

#[test]
fn criterion_universe_31_the_date_is_the_time_run_times_the_pace() {
    // CRITERION-UNIVERSE-31: the empty universe, at one day per second, paused at one declared
    // step and resumed at a later one. The unit of its dates is the second, so the reference is
    // the time measured while the universe ran, times the pace, in whole seconds.
    let roles = configurator_batch::roles();
    let mut front = configurator_batch::front(&roles);
    answer(&mut front, "start");
    let steps = [
        step(0, None),
        step(250, None),
        step(1_000, None),
        // 1 ms is 86.4 s of the timeline: the date counts its whole seconds.
        step(1_001, None),
        step(1_500, Some("pause")),
        step(2_500, None),
        step(4_000, Some("resume")),
        step(4_250, None),
        step(6_000, None),
    ];
    let mut running = true;
    let mut ran_milliseconds = 0;
    let mut previous = 0;
    for Step {
        reading_milliseconds,
        request,
    } in steps
    {
        let progress = roles
            .run(Elapsed {
                nanoseconds: reading_milliseconds * MILLISECOND,
            })
            .unwrap();
        if running {
            ran_milliseconds += reading_milliseconds - previous;
        }
        previous = reading_milliseconds;
        let expected = ran_milliseconds * PACE_SECONDS_PER_SECOND / 1_000;
        assert_eq!(
            progress.date.units,
            i64::try_from(expected).unwrap(),
            "at {reading_milliseconds} ms"
        );
        assert_eq!(date_line(&answer(&mut front, "look")), written(expected));
        if let Some(request) = request {
            answer(&mut front, request);
            running = request == "resume";
        }
    }
    // Unchanged from the pause to the resume: 1.5 s ran before the pause.
    assert_eq!(ran_milliseconds, 1_500 + 2_000);
}

#[test]
fn a_script_reads_one_view_per_request() {
    let roles = configurator_batch::roles();
    let mut front = configurator_batch::front(&roles);
    let mut output = Vec::new();
    presentation_driving_adapter_for_playing_sessions_standard_streams::run(
        &mut front,
        &b"look\nstart\n\npan right\nfly\n"[..],
        &mut output,
    )
    .unwrap();
    let output = String::from_utf8(output).unwrap();
    let views: Vec<&str> = output.split_terminator("\n\n").collect();
    assert_eq!(views.len(), 4);
    assert!(views[0].starts_with("no session"));
    assert!(views[1].starts_with("date: day 0, 00:00:00"));
    assert!(views[2].ends_with("viewpoint: 149597870700 m east, 0 m north"));
    assert!(views[3].starts_with("error: `fly` is no request"));
}

/// The Earth starts at the periapsis of `two-body-eccentric`, a (1 − e) = 0.4 au from the Sun,
/// and the distance that the view writes moves as the clock runs the session: 10 s at one day per
/// second, 10 days.
#[test]
fn a_view_of_two_body_eccentric_writes_the_distance_of_the_earth_from_the_sun() {
    let roles = configurator_batch::roles();
    let mut front = configurator_batch::front(&roles);
    let distance = |view: &str| {
        view.lines()
            .find(|line| line.starts_with("body 2: "))
            .unwrap_or_else(|| panic!("no distance in {view}"))
            .to_owned()
    };
    let started = answer(&mut front, "start two-body-eccentric");
    assert_eq!(distance(&started), "body 2: 0.400000 au from body 1");
    for seconds in [0, 10] {
        roles
            .run(Elapsed {
                nanoseconds: seconds * 1_000 * MILLISECOND,
            })
            .unwrap();
    }
    let later = answer(&mut front, "look");
    assert!(later.starts_with("date: day 9, 23:"), "{later}");
    assert_ne!(distance(&later), distance(&started));
}
