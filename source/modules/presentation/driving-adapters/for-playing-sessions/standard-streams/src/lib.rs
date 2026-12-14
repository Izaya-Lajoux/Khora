//! A front end on the standard streams: one request per line of input, and the view that
//! answers it on the output, for a person at a terminal or a script.
//!
//! The requests:
//!
//! ```text
//! start                     start a session in an empty universe
//! start two-body-eccentric  start a session in two-body-eccentric: the Sun and the Earth on an
//!                           orbit of 1 au and eccentricity 0.6
//! pause | resume
//! pace <seconds>            seconds of the timeline per second of wall-clock time
//! pan left|right|up|down    move the viewpoint one step
//! look                      show the view again
//! ```
//!
//! Each view ends with an empty line, so that a script reads one view at a time.

use presentation_driving_port_for_playing_sessions::{
    Direction, ForPlayingSessions, Request, View,
};
use std::io::{self, BufRead, Write};

/// The request that a line asks for.
fn request(line: &str) -> Result<Request, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    Ok(match words[..] {
        ["start"] => Request::StartEmptyUniverse,
        ["start", "two-body-eccentric"] => Request::StartTwoBodyEccentric,
        ["pause"] => Request::Pause,
        ["resume"] => Request::Resume,
        ["look"] => Request::Look,
        ["pace", seconds] => Request::SetPace {
            seconds_per_second: seconds
                .parse()
                .map_err(|error| format!("`{seconds}` is no whole number of seconds: {error}"))?,
        },
        ["pan", direction] => Request::Pan(match direction {
            "left" => Direction::Left,
            "right" => Direction::Right,
            "up" => Direction::Up,
            "down" => Direction::Down,
            _ => {
                return Err(format!(
                    "`{direction}` is no direction: left, right, up or down"
                ));
            }
        }),
        _ => {
            return Err(format!(
                "`{line}` is no request: start, start two-body-eccentric, pause, resume, pace <seconds>, pan <direction> or look"
            ));
        }
    })
}

/// The text that answers one line of input.
pub fn answer(session: &mut impl ForPlayingSessions, line: &str) -> String {
    let mut text = String::new();
    match request(line) {
        Ok(request) => {
            let View {
                lines, feedback, ..
            } = session.play(request);
            if let Some(feedback) = feedback {
                text.push_str(&format!("refused: {feedback}\n"));
            }
            for line in lines {
                text.push_str(&line);
                text.push('\n');
            }
        }
        Err(error) => text.push_str(&format!("error: {error}\n")),
    }
    text.push('\n');
    text
}

/// Answers each line of the input, until it ends; a blank line asks for nothing.
pub fn run(
    session: &mut impl ForPlayingSessions,
    input: impl BufRead,
    mut output: impl Write,
) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        output.write_all(answer(session, &line).as_bytes())?;
        output.flush()?;
    }
    Ok(())
}
