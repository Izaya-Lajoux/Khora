//! The connector from the presentation to the roles, for observations (DEPENDENCY-4).

use presentation_driven_port_for_observing_universes::{
    ForObservingUniverses, Observation, Refusal,
};
use role_driving_port_for_observing_universes as role;

/// The roles, as the presentation observes them.
#[derive(Debug)]
pub struct Roles<Port>(pub Port);

impl<Port: role::ForObservingUniverses> ForObservingUniverses for Roles<Port> {
    fn observe(&self) -> Result<Observation, Refusal> {
        match self.0.observe() {
            Ok(observation) => Ok(Observation {
                date: observation.date,
                revision: observation.revision,
                unit_nanoseconds: observation.unit_nanoseconds,
                paused: observation.paused,
                pace_nanoseconds_per_second: observation.pace_nanoseconds_per_second,
            }),
            Err(role::Refusal::NoSession) => Err(Refusal(
                "no session: start one in an empty universe".to_owned(),
            )),
        }
    }
}
