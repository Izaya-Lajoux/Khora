//! The connector from the roles to the simulation: translates each request of the roles into
//! one request of the driving port for-evolving-universes, and each refusal of the simulation
//! into one refusal of the roles (DEPENDENCY-4).

use role_driven_port_for_advancing_universes::{
    Advanced, ForAdvancingUniverses, Refusal, StartingUniverse, UnfitUniverse,
};
use shared_kernel::Date;
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Recipe, UnfitRecipe,
};

/// The simulation, as the roles see it.
#[derive(Debug, Default)]
pub struct Simulation<Port>(pub Port);

fn advanced(committed: Committed) -> Advanced {
    Advanced {
        date: committed.date,
        revision: committed.revision,
        unit_nanoseconds: committed.unit_nanoseconds,
        root_frame: committed.root_frame,
    }
}

const fn recipe(universe: StartingUniverse) -> Recipe {
    match universe {
        StartingUniverse::Empty => Recipe::Empty,
        StartingUniverse::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
        } => Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
        },
    }
}

const fn unfit(unfit: UnfitRecipe) -> UnfitUniverse {
    match unfit {
        UnfitRecipe::EccentricityOutsideTheEllipse => UnfitUniverse::EccentricityOutsideTheEllipse,
        UnfitRecipe::SemiMajorAxisNotPositive => UnfitUniverse::SemiMajorAxisNotPositive,
        UnfitRecipe::NoMassParameter => UnfitUniverse::NoMassParameter,
        UnfitRecipe::OrbitBeyondTheFrame => UnfitUniverse::OrbitBeyondTheFrame,
        UnfitRecipe::StepBelowTheUnit => UnfitUniverse::StepBelowTheUnit,
    }
}

impl<Port: ForEvolvingUniverses> ForAdvancingUniverses for Simulation<Port> {
    fn start(&mut self, universe: StartingUniverse) -> Result<Advanced, UnfitUniverse> {
        self.0.start(recipe(universe)).map(advanced).map_err(unfit)
    }

    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal> {
        self.0
            .advance(towards)
            .map(advanced)
            .map_err(|refusal| match refusal {
                evolving::Refusal::NoUniverse => Refusal::NoUniverse,
                evolving::Refusal::UnsafeStep => Refusal::UnsafeStep,
            })
    }
}
