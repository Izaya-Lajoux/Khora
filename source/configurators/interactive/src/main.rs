//! The interactive configuration: play in a window, while the monotonic clock of the host runs
//! the session (documentation/reference/architecture/packages.md). The window holds the loop of
//! the program, on the main thread, as winit requires on some platforms:
//! <https://docs.rs/winit/0.30/winit/event_loop/struct.EventLoop.html#method.new>

use presentation_application::Presentation;
use presentation_driven_adapter_for_managing_sessions_role::Roles as ManagingRoles;
use presentation_driven_adapter_for_observing_universes_role::Roles as ObservingRoles;
use presentation_driving_adapter_for_playing_sessions_vulkan as window;
use presentation_driving_port_for_playing_sessions::Request;
use role_application::Roles;
use role_driven_adapter_for_advancing_universes_simulation::Simulation as Advancing;
use role_driven_adapter_for_reading_universes_simulation::Simulation as Reading;
use role_driving_adapter_for_running_sessions_monotonic_clock as monotonic_clock;
use simulation_application::simulation;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

fn main() -> ExitCode {
    // One simulation, which the roles advance through one connector, its one writer, and read
    // through the other, a reader of what the writer publishes.
    let (writer, reader) = simulation();
    let roles = Roles::new(Advancing(writer), Reading(reader));
    let stopped = AtomicBool::new(false);
    let played = std::thread::scope(|scope| {
        scope.spawn(|| monotonic_clock::run(&roles, &stopped));
        let _stop = monotonic_clock::Stop(&stopped);
        // The session starts in `two-body-eccentric`: the title shows the distance of the Earth
        // from the Sun at each refresh, and a refusal of the start, as any refusal, shows in the
        // title rather than ending the program.
        window::run(
            &mut Presentation::new(ObservingRoles(&roles), ManagingRoles(&roles)),
            Request::StartTwoBodyEccentric,
        )
    });
    match played {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
