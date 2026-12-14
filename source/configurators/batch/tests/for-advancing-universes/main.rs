//! The contract of the driven port for-advancing-universes of role, held by the connector to the
//! simulation of this configuration and by the test double that the tests of role use in its
//! place: the double must not let a test of role pass on what the simulation would not do.
//! Only a configurator may depend on both, so the contract runs here (DEPENDENCY-2,
//! DEPENDENCY-8).

use role_driven_adapter_for_advancing_universes_simulation::Simulation as Connector;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driven_port_for_advancing_universes::{ForAdvancingUniverses, Refusal, StartingUniverse};
use shared_kernel::{Date, Revision};
use simulation_application::Simulation;

/// The contract: no advance before a start; a later date is reached with one revision; a date at
/// or before the date reached changes nothing, since the timeline runs one way (TIMELINE-1).
fn holds_the_contract(mut universe: impl ForAdvancingUniverses) {
    assert_eq!(
        universe.advance(Date { units: 1 }),
        Err(Refusal::NoUniverse)
    );
    let started = universe.start(StartingUniverse::Empty);
    let date = |units: i64| Date {
        units: started.date.units + units,
    };
    let revision = |commits: u64| Revision {
        number: started.revision.number + commits,
    };
    let later = universe.advance(date(10)).unwrap();
    assert_eq!((later.date, later.revision), (date(10), revision(1)));
    for towards in [date(10), date(5)] {
        let kept = universe.advance(towards).unwrap();
        assert_eq!((kept.date, kept.revision), (date(10), revision(1)));
    }
    assert_eq!(universe.advance(date(11)).unwrap().revision, revision(2));
}

#[test]
fn the_simulation_holds_the_contract() {
    holds_the_contract(Connector(Simulation::new()));
}

#[test]
fn the_test_double_holds_the_contract() {
    holds_the_contract(ScriptedUniverse::default());
}
