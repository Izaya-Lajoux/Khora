//! What the roles offer to the monotonic clock of the host, the only source of elapsed time of a
//! session (CLOCK-1).

use shared_kernel::{Date, Revision};

/// The time elapsed since the clock started, as the clock measured it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Elapsed {
    pub nanoseconds: u64,
}

/// Where the universe of the session stands after a reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// The date reached.
    pub date: Date,
    pub revision: Revision,
    /// Whether the session is paused.
    pub paused: bool,
}

/// Why a reading was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No session has started.
    NoSession,
    /// The reading comes before the previous one.
    Backwards,
    /// The universe refused to advance, since none has started: the date reached stays, and
    /// the next reading asks again.
    NoUniverse,
    /// The universe could not take a step towards the date owed: the date reached stays, and
    /// the next reading asks again.
    UnsafeStep,
}

/// Runs the session at the pace that its player asked for.
pub trait ForRunningSessions {
    /// Takes a reading of the clock, and advances the universe by the time that ran.
    fn run(&self, elapsed: Elapsed) -> Result<Progress, Refusal>;
}

impl<Port: ForRunningSessions + ?Sized> ForRunningSessions for &Port {
    fn run(&self, elapsed: Elapsed) -> Result<Progress, Refusal> {
        (**self).run(elapsed)
    }
}
