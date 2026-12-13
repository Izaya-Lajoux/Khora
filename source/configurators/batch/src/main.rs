//! Runs the batch configuration on the standard streams, until the input ends.

use presentation_driving_adapter_for_playing_sessions_standard_streams as standard_streams;
use role_driving_adapter_for_running_sessions_monotonic_clock as monotonic_clock;
use std::io;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

fn main() -> ExitCode {
    let roles = configurator_batch::roles();
    let stopped = AtomicBool::new(false);
    let played = std::thread::scope(|scope| {
        scope.spawn(|| monotonic_clock::run(&roles, &stopped));
        let played = standard_streams::run(
            &mut configurator_batch::front(&roles),
            io::stdin().lock(),
            io::stdout().lock(),
        );
        stopped.store(true, Ordering::Relaxed);
        played
    });
    match played {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
