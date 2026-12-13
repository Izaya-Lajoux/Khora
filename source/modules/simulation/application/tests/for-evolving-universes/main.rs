//! The simulation, through its driving port for-evolving-universes, with no session.

use shared_kernel::{Date, Revision};
use simulation_application::Simulation;
use simulation_driving_port_for_evolving_universes::{
    Committed, ForEvolvingUniverses, Recipe, Refusal,
};

#[test]
fn an_empty_universe_starts_at_its_epoch_and_reaches_each_date_asked() {
    let mut simulation = Simulation::new();
    let started = simulation.start(Recipe::Empty);
    assert_eq!(
        started,
        Committed {
            date: Date { units: 0 },
            revision: Revision { number: 0 },
            unit_nanoseconds: 1_000_000_000,
        }
    );
    let advanced = simulation.advance(Date { units: 86_400 }).unwrap();
    assert_eq!(advanced.date, Date { units: 86_400 });
    assert_eq!(advanced.revision, Revision { number: 1 });
}

#[test]
fn advancing_before_any_start_is_refused() {
    assert_eq!(
        Simulation::new().advance(Date { units: 1 }),
        Err(Refusal::NoUniverse)
    );
}
