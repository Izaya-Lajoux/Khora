//! The connector from the roles to the simulation: translates each request of the roles into
//! one request of the driving port for-evolving-universes (DEPENDENCY-4).

use role_driven_port_for_advancing_universes::{
    Advanced, ForAdvancingUniverses, Refusal, StartingUniverse,
};
use shared_kernel::Date;
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Recipe,
};

/// The simulation, as the roles see it.
#[derive(Debug, Default)]
pub struct Simulation<Port>(pub Port);

fn advanced(committed: Committed) -> Advanced {
    Advanced {
        date: committed.date,
        revision: committed.revision,
        unit_nanoseconds: committed.unit_nanoseconds,
    }
}

/// The roles start only the empty universe, which the simulation never refuses and which owes no
/// step, so neither a recipe refused nor a step refused can reach them. The roles will name both
/// once they offer a universe with bodies.
impl<Port: ForEvolvingUniverses> ForAdvancingUniverses for Simulation<Port> {
    fn start(&mut self, universe: StartingUniverse) -> Advanced {
        let recipe = match universe {
            StartingUniverse::Empty => Recipe::Empty,
        };
        self.0.start(recipe).map_or_else(
            |refusal| unreachable!("the simulation refused the empty universe: {refusal:?}"),
            advanced,
        )
    }

    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal> {
        self.0
            .advance(towards)
            .map(advanced)
            .map_err(|refusal| match refusal {
                evolving::Refusal::NoUniverse => Refusal::NoUniverse,
                evolving::Refusal::UnfitRecipe(_) | evolving::Refusal::UnsafeStep => {
                    unreachable!("the empty universe refused a step: {refusal:?}")
                }
            })
    }
}
