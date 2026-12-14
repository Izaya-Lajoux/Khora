//! The monotonic clock of the host, which runs the session: the only source of elapsed time
//! (CLOCK-1). `Instant` reads a clock that never goes back:
//! <https://doc.rust-lang.org/std/time/struct.Instant.html>

use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions, Progress, Refusal};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How often the clock runs the session: about sixty times per second, the refresh rate of
/// common displays, so that a view never waits long for a new date.
pub const PERIOD: Duration = Duration::from_micros(16_667);

/// Sets its flag when dropped: the front end that holds it stops the clock however it ends, a
/// panic included, so that a scope that waits for the clock thread does not wait forever.
#[derive(Debug)]
pub struct Stop<'flag>(pub &'flag AtomicBool);

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Runs the session at each period, until `stopped` is set.
pub fn run(session: &impl ForRunningSessions, stopped: &AtomicBool) {
    let start = Instant::now();
    while !stopped.load(Ordering::Relaxed) {
        let nanoseconds = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
        // Each outcome waits for the next period, which reads the clock again: before a session
        // starts, after a reading that went back, or after the universe refused to advance. The
        // clock has no one to report to, and the views show the date; the match names each
        // refusal, so that a new one does not pass unseen.
        match session.run(Elapsed { nanoseconds }) {
            Ok(Progress { .. })
            | Err(
                Refusal::NoSession | Refusal::Backwards | Refusal::NoUniverse | Refusal::UnsafeStep,
            ) => {}
        }
        std::thread::sleep(PERIOD);
    }
}
