//! What the presentation offers to a front end: play a session, one request at a time, and see
//! the view after each one.

/// A direction on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// A request of the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Starts a session in an empty universe, as a watcher.
    StartEmptyUniverse,
    /// Starts a session in `two-body-eccentric`, as a watcher: the Sun and the Earth on an orbit
    /// of 1 au and eccentricity 0.6, from periapsis (documentation/reference/test-strategy/
    /// fixtures.md).
    StartTwoBodyEccentric,
    /// Moves the viewpoint one step.
    Pan(Direction),
    Pause,
    Resume,
    /// Resumes the session if it is paused, and pauses it otherwise.
    TogglePause,
    /// Sets how many seconds of the timeline elapse per second of wall-clock time.
    SetPace {
        seconds_per_second: u64,
    },
    /// Refreshes the view, with no other change.
    Look,
}

/// Where the player observes from, in metres from the origin of the universe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Viewpoint {
    pub east_metres: i64,
    pub north_metres: i64,
}

/// What the player sees after a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The text of the view, one line each: the date of its data first (OBSERVATION-1).
    pub lines: Vec<String>,
    pub viewpoint: Viewpoint,
    /// Why the request was not done, when it was not.
    pub feedback: Option<String>,
}

/// Plays a session.
pub trait ForPlayingSessions {
    fn play(&mut self, request: Request) -> View;
}
