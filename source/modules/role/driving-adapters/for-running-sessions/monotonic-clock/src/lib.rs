//! The monotonic clock of the host, which runs the session: the only source of elapsed time
//! (CLOCK-1). `Instant` reads a clock that never goes back:
//! <https://doc.rust-lang.org/std/time/struct.Instant.html>

use role_driving_port_for_running_sessions::{Elapsed, ForRunningSessions};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How often the clock runs the session: about sixty times per second, the refresh rate of
/// common displays, so that a view never waits long for a new date.
pub const PERIOD: Duration = Duration::from_micros(16_667);

/// Runs the session at each period, until `stopped` is set.
pub fn run(session: &impl ForRunningSessions, stopped: &AtomicBool) {
    let start = Instant::now();
    while !stopped.load(Ordering::Relaxed) {
        let nanoseconds = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
        // Before a session starts, or on a refused reading, the next period tries again.
        let _ = session.run(Elapsed { nanoseconds });
        std::thread::sleep(PERIOD);
    }
}
