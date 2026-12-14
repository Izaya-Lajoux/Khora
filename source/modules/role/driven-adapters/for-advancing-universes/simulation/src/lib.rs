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

impl<Port: ForEvolvingUniverses> ForAdvancingUniverses for Simulation<Port> {
    fn start(&mut self, universe: StartingUniverse) -> Advanced {
        advanced(self.0.start(match universe {
            StartingUniverse::Empty => Recipe::Empty,
        }))
    }

    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal> {
        self.0
            .advance(towards)
            .map(advanced)
            .map_err(|refusal| match refusal {
                evolving::Refusal::NoUniverse => Refusal::NoUniverse,
            })
    }
}
