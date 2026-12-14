//! The connector from the roles to the simulation, for reading: translates each request of the
//! roles into one request of the driving port for-inspecting-universes, and each answer and each
//! refusal back (DEPENDENCY-4). The sealed answer and the exact positions pass as they are: both
//! are types of the shared kernel.

use role_driven_port_for_reading_universes::{
    Body, Facts, Fields, ForReadingUniverses, Refusal, Request, Sealed, Trail, TrailBody, TrailRow,
    Unoffered, Window,
};
use simulation_driving_port_for_inspecting_universes::{
    self as inspecting, ForInspectingUniverses,
};

/// The simulation, as the roles read it.
#[derive(Debug, Default)]
pub struct Simulation<Port>(pub Port);

const fn request(request: Request) -> inspecting::Request {
    match request {
        Request::Facts {
            revision,
            scope,
            fields:
                Fields {
                    bodies,
                    trail,
                    predicted_path,
                },
        } => inspecting::Request::Facts {
            revision,
            scope,
            fields: inspecting::Fields {
                bodies,
                trail,
                predicted_path,
            },
        },
        Request::Preview => inspecting::Request::Preview,
        Request::Causes => inspecting::Request::Causes,
        Request::Checkpoint => inspecting::Request::Checkpoint,
    }
}

const fn window(window: inspecting::Window) -> Window {
    Window {
        oldest: window.oldest,
        date: window.date,
    }
}

fn facts(facts: inspecting::Facts) -> Facts {
    Facts {
        bodies: facts.bodies.map(|bodies| {
            bodies
                .into_iter()
                .map(|body| Body {
                    identifier: body.identifier,
                    mass_parameter: body.mass_parameter,
                    position: body.position,
                    velocity: body.velocity,
                })
                .collect()
        }),
        trail: facts.trail.map(|trail| Trail {
            window: window(trail.window),
            rows: trail
                .rows
                .into_iter()
                .map(|row| TrailRow {
                    revision: row.revision,
                    date: row.date,
                    bodies: row
                        .bodies
                        .into_iter()
                        .map(|body| TrailBody {
                            identifier: body.identifier,
                            position: body.position,
                            segment: body.segment,
                        })
                        .collect(),
                })
                .collect(),
        }),
    }
}

const fn refusal(refusal: inspecting::Refusal) -> Refusal {
    match refusal {
        inspecting::Refusal::NoUniverse => Refusal::NoUniverse,
        inspecting::Refusal::Expired(oldest) => Refusal::Expired(window(oldest)),
        inspecting::Refusal::NotYetCommitted { newest } => Refusal::NotYetCommitted { newest },
        inspecting::Refusal::IncompatibleScope { root } => Refusal::IncompatibleScope { root },
        inspecting::Refusal::NotYetOffered(unoffered) => Refusal::NotYetOffered(match unoffered {
            inspecting::Unoffered::Preview => Unoffered::Preview,
            inspecting::Unoffered::Causes => Unoffered::Causes,
            inspecting::Unoffered::Checkpoint => Unoffered::Checkpoint,
            inspecting::Unoffered::PredictedPath => Unoffered::PredictedPath,
        }),
    }
}

impl<Port: ForInspectingUniverses> ForReadingUniverses for Simulation<Port> {
    fn read(&self, request: Request) -> Result<Sealed<Facts>, Refusal> {
        let answer = self.0.inspect(self::request(request)).map_err(refusal)?;
        let (revision, unit_nanoseconds, scope) =
            (answer.revision(), answer.unit_nanoseconds(), answer.scope());
        let (date, payload) = answer.into_parts();
        Ok(Sealed::new(
            revision,
            date,
            unit_nanoseconds,
            scope,
            facts(payload),
        ))
    }
}
