//! The simulation: evolves its universe along the timeline, with or without a player, and
//! answers with the facts of its committed revisions.

use shared_kernel::{Date, Sealed};
use simulation_domain::trail::{self, TrailError};
use simulation_domain::two_body::TwoBodyError;
use simulation_domain::{AdvanceError, Recipe, StartError, Universe};
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Refusal, UnfitRecipe,
};
use simulation_driving_port_for_inspecting_universes::{
    self as inspecting, Body, Facts, ForInspectingUniverses, Request, Trail, TrailBody, TrailRow,
    Unoffered, Window,
};

/// The simulation of at most one universe.
#[derive(Debug, Default)]
pub struct Simulation {
    universe: Option<Universe>,
}

impl Simulation {
    pub const fn new() -> Self {
        Self { universe: None }
    }
}

fn committed(universe: &Universe) -> Committed {
    Committed {
        date: universe.date(),
        revision: universe.revision(),
        unit_nanoseconds: universe.unit().nanoseconds,
    }
}

const fn recipe(recipe: evolving::Recipe) -> Recipe {
    match recipe {
        evolving::Recipe::Empty => Recipe::Empty,
        evolving::Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis,
            eccentricity,
            seed,
        } => Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis,
            eccentricity,
            seed,
        },
    }
}

const fn unfit(error: StartError) -> UnfitRecipe {
    match error {
        StartError::TwoBody(TwoBodyError::EccentricityOutsideTheEllipse) => {
            UnfitRecipe::EccentricityOutsideTheEllipse
        }
        StartError::TwoBody(TwoBodyError::SemiMajorAxisNotPositive) => {
            UnfitRecipe::SemiMajorAxisNotPositive
        }
        StartError::TwoBody(TwoBodyError::NoMassParameter) => UnfitRecipe::NoMassParameter,
        StartError::TwoBody(TwoBodyError::OrbitBeyondTheFrame) => UnfitRecipe::OrbitBeyondTheFrame,
        StartError::StepBelowTheUnit => UnfitRecipe::StepBelowTheUnit,
    }
}

impl ForEvolvingUniverses for Simulation {
    fn start(&mut self, recipe: evolving::Recipe) -> Result<Committed, UnfitRecipe> {
        let universe = Universe::start(self::recipe(recipe)).map_err(unfit)?;
        Ok(committed(self.universe.insert(universe)))
    }

    fn advance(&mut self, towards: Date) -> Result<Committed, Refusal> {
        let universe = self.universe.as_mut().ok_or(Refusal::NoUniverse)?;
        universe
            .advance_towards(towards)
            .map_err(|AdvanceError::UnsafeStep(_)| Refusal::UnsafeStep)?;
        Ok(committed(universe))
    }
}

/// The facts of a committed revision. The trail retains every revision of its window; the
/// bodies, with their velocities and mass parameters, only the last committed revision, which
/// the universe holds, so a request of bodies at an older revision is refused as expired, naming
/// the last. A request of facts that asks for nothing still names the date of its revision.
impl ForInspectingUniverses for Simulation {
    fn inspect(&self, request: Request) -> Result<Sealed<Facts>, inspecting::Refusal> {
        let (revision, scope, fields) = match request {
            Request::Facts {
                revision,
                scope,
                fields,
            } => (revision, scope, fields),
            Request::Preview => return Err(inspecting::Refusal::NotYetOffered(Unoffered::Preview)),
            Request::Causes => return Err(inspecting::Refusal::NotYetOffered(Unoffered::Causes)),
            Request::Checkpoint => {
                return Err(inspecting::Refusal::NotYetOffered(Unoffered::Checkpoint));
            }
        };
        if fields.predicted_path {
            return Err(inspecting::Refusal::NotYetOffered(Unoffered::PredictedPath));
        }
        let universe = self
            .universe
            .as_ref()
            .ok_or(inspecting::Refusal::NoUniverse)?;
        let root = universe.root_frame();
        if scope != root {
            return Err(inspecting::Refusal::IncompatibleScope { root });
        }
        let reading = universe
            .trail()
            .read(revision)
            .map_err(|error| match error {
                TrailError::Expired(window) => inspecting::Refusal::Expired(self::window(window)),
                TrailError::NotYetCommitted { newest } => {
                    inspecting::Refusal::NotYetCommitted { newest }
                }
            })?;
        // An empty universe has no frame of leaf cells, and no body to place in one.
        let leaf_edge_exponent = universe
            .bodies()
            .map_or(0, |bodies| bodies.frame().leaf_edge_exponent());
        let bodies = if fields.bodies {
            if revision != universe.revision() {
                return Err(inspecting::Refusal::Expired(Window {
                    oldest: universe.revision(),
                    date: universe.date(),
                }));
            }
            let mut answered: Vec<Body> = universe.bodies().map_or_else(Vec::new, |bodies| {
                (0..bodies.len())
                    .filter_map(|index| bodies.body(index))
                    .map(|body| Body {
                        identifier: body.identifier,
                        mass_parameter: body.mass_parameter,
                        position: body.position.exact(root, leaf_edge_exponent),
                        velocity: body.velocity,
                    })
                    .collect()
            });
            // In the sequence of the identifiers, as the rows of the trail.
            answered.sort_unstable_by_key(|body| body.identifier);
            Some(answered)
        } else {
            None
        };
        let trail = fields.trail.then(|| Trail {
            window: window(reading.window),
            rows: reading
                .rows
                .iter()
                .map(|row| TrailRow {
                    revision: row.revision,
                    date: row.date,
                    bodies: row
                        .bodies
                        .iter()
                        .map(|body| TrailBody {
                            identifier: body.identifier(),
                            position: body.exact(root, leaf_edge_exponent),
                            segment: body.segment(),
                        })
                        .collect(),
                })
                .collect(),
        });
        Ok(Sealed::new(
            revision,
            reading.date,
            universe.unit().nanoseconds,
            root,
            Facts { bodies, trail },
        ))
    }
}

const fn window(window: trail::Window) -> Window {
    Window {
        oldest: window.oldest,
        date: window.date,
    }
}
