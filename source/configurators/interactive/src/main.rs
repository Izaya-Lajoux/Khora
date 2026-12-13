//! The interactive configuration: play in a window, while the monotonic clock of the host runs
//! the session (documentation/reference/architecture/packages.md). The window holds the loop of
//! the program, on the main thread, as winit requires on some platforms:
//! <https://docs.rs/winit/0.30/winit/event_loop/struct.EventLoop.html#method.new>

use presentation_application::Presentation;
use presentation_driven_adapter_for_managing_sessions_role::Roles as ManagingRoles;
use presentation_driven_adapter_for_observing_universes_role::Roles as ObservingRoles;
use presentation_driving_adapter_for_playing_sessions_vulkan as window;
use role_application::Roles;
use role_driven_adapter_for_advancing_universes_simulation::Simulation as Connector;
use role_driving_adapter_for_running_sessions_monotonic_clock as monotonic_clock;
use simulation_application::Simulation;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

fn main() -> ExitCode {
    let roles = Roles::new(Connector(Simulation::new()));
    let stopped = AtomicBool::new(false);
    let played = std::thread::scope(|scope| {
        scope.spawn(|| monotonic_clock::run(&roles, &stopped));
        let _stop = monotonic_clock::Stop(&stopped);
        window::run(&mut Presentation::new(
            ObservingRoles(&roles),
            ManagingRoles(&roles),
        ))
    });
    match played {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
