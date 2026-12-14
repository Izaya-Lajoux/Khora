//! What the presentation requires to manage the session of the player.

/// A request about the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    StartEmptyUniverse,
    Pause,
    Resume,
    SetPace { nanoseconds_per_second: u64 },
}

/// Why the request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// A pace of zero: pausing is the request that stops the date.
    ZeroPace,
}

/// Manages the session.
pub trait ForManagingSessions {
    fn manage(&self, request: Request) -> Result<(), Refusal>;
}
