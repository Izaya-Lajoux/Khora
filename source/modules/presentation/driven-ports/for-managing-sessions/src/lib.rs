//! What the presentation requires to manage the session of the player.

/// A request about the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    StartEmptyUniverse,
    Pause,
    Resume,
    SetPace { nanoseconds_per_second: u64 },
}

/// Why the request was refused, in words for the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(pub String);

/// Manages the session.
pub trait ForManagingSessions {
    fn manage(&self, request: Request) -> Result<(), Refusal>;
}
