//! The simulation: evolves its universe along the timeline, with or without a player.

use shared_kernel::Date;
use simulation_domain::{Recipe, Universe};
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Refusal,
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

impl ForEvolvingUniverses for Simulation {
    fn start(&mut self, recipe: evolving::Recipe) -> Committed {
        let universe = Universe::start(match recipe {
            evolving::Recipe::Empty => Recipe::Empty,
        });
        committed(self.universe.insert(universe))
    }

    fn advance(&mut self, towards: Date) -> Result<Committed, Refusal> {
        let universe = self.universe.as_mut().ok_or(Refusal::NoUniverse)?;
        universe.advance_towards(towards);
        Ok(committed(universe))
    }
}
