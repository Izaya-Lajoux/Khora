//! The simulation: evolves its universe along the timeline, with or without a player.

use shared_kernel::Date;
use simulation_domain::two_body::TwoBodyError;
use simulation_domain::{AdvanceError, Recipe, StartError, Universe};
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Refusal, UnfitRecipe,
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
    fn start(&mut self, recipe: evolving::Recipe) -> Result<Committed, Refusal> {
        let universe = Universe::start(self::recipe(recipe))
            .map_err(|error| Refusal::UnfitRecipe(unfit(error)))?;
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
