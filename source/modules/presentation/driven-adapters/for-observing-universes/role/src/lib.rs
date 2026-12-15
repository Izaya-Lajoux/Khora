//! The connector from the presentation to the roles, for observations (DEPENDENCY-4).

use presentation_driven_port_for_observing_universes::{
    ForObservingUniverses, Observation, ObservedBody, ObservedTrailBody, ObservedTrailRow, Refusal,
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
                bodies: observation
                    .bodies
                    .into_iter()
                    .map(|body| ObservedBody {
                        identifier: body.identifier,
                        mass_parameter: body.mass_parameter,
                        position: body.position,
                    })
                    .collect(),
                trail: observation
                    .trail
                    .into_iter()
                    .map(|row| ObservedTrailRow {
                        date: row.date,
                        bodies: row
                            .bodies
                            .into_iter()
                            .map(|body| ObservedTrailBody {
                                identifier: body.identifier,
                                position: body.position,
                                segment: body.segment,
                            })
                            .collect(),
                    })
                    .collect(),
            }),
            Err(role::Refusal::NoSession) => Err(Refusal::NoSession),
            Err(role::Refusal::Unanswered) => Err(Refusal::Unanswered),
        }
    }
}
