//! The batch configuration: a session with no person present (documentation/reference/
//! architecture/packages.md). A script writes requests to the standard input and reads the
//! views on the standard output, while the monotonic clock of the host runs the session.

use presentation_application::Presentation;
use presentation_driven_adapter_for_managing_sessions_role::Roles as ManagingRoles;
use presentation_driven_adapter_for_observing_universes_role::Roles as ObservingRoles;
use role_driven_adapter_for_advancing_universes_simulation::Simulation as Connector;
use simulation_application::Simulation;

/// The roles, on the simulation.
pub type Roles = role_application::Roles<Connector<Simulation>>;

/// The presentation of one front end, on the roles.
pub type Front<'roles> = Presentation<ObservingRoles<&'roles Roles>, ManagingRoles<&'roles Roles>>;

/// The roles, with a simulation of their own.
pub fn roles() -> Roles {
    Roles::new(Connector(Simulation::new()))
}

/// A presentation that observes the roles and manages their session.
pub fn front(roles: &Roles) -> Front<'_> {
    Presentation::new(ObservingRoles(roles), ManagingRoles(roles))
}
