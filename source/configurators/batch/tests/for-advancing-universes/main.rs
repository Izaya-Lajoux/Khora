//! The contract of the driven port for-advancing-universes of role, held by the connector to the
//! simulation of this configuration and by the test double that the tests of role use in its
//! place: the double must not let a test of role pass on what the simulation would not do.
//! Only a configurator may depend on both, so the contract runs here (DEPENDENCY-2,
//! DEPENDENCY-8).

use role_driven_adapter_for_advancing_universes_simulation::Simulation as Connector;
use role_driven_adapter_for_advancing_universes_test_double::ScriptedUniverse;
use role_driven_port_for_advancing_universes::{
    ForAdvancingUniverses, Refusal, StartingUniverse, UnfitUniverse,
};
use shared_kernel::{Date, MassParameter, Revision};
use simulation_application::simulation;

/// The Sun and the Earth on an orbit of 1 au and eccentricity `eccentricity_millionths`: (GM)☉ and (GM)⊕ of
/// IAU 2015 Resolution B3, <https://arxiv.org/abs/1510.07674>, and the astronomical unit of IAU
/// 2012 Resolution B2, <https://www.iau.org/static/resolutions/IAU2012_English.pdf>.
fn sun_earth(eccentricity_millionths: u32) -> StartingUniverse {
    let [primary, secondary] =
        [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap());
    StartingUniverse::TwoBody {
        primary,
        secondary,
        semi_major_axis_metres: 149_597_870_700,
        eccentricity_millionths,
        seed: 137,
    }
}

/// The contract: no advance before a start; the empty universe starts; a later date is reached
/// with one revision; a date at or before the date reached changes nothing, since the timeline
/// runs one way (TIMELINE-1); a universe of two bodies starts in its place, at its epoch.
fn holds_the_contract(mut universe: impl ForAdvancingUniverses) {
    assert_eq!(
        universe.advance(Date { units: 1 }),
        Err(Refusal::NoUniverse)
    );
    let started = universe.start(StartingUniverse::Empty).unwrap();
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
    let two_body = universe.start(sun_earth(0)).unwrap();
    assert_eq!(
        (two_body.date, two_body.revision),
        (Date { units: 0 }, Revision { number: 0 })
    );
}

#[test]
fn the_simulation_holds_the_contract() {
    holds_the_contract(Connector(simulation().0));
}

#[test]
fn the_test_double_holds_the_contract() {
    holds_the_contract(ScriptedUniverse::default());
}

/// A universe that the simulation cannot hold is refused with its reason, and the earlier one
/// stays; a universe of two bodies reaches the end of its last whole step, 10 steps of 2¹³ s in a
/// day.
#[test]
fn the_simulation_refuses_a_universe_that_it_cannot_hold_and_keeps_the_earlier_one() {
    let mut universe = Connector(simulation().0);
    universe.start(sun_earth(0)).unwrap();
    assert_eq!(
        universe.start(sun_earth(1_000_000)),
        Err(UnfitUniverse::EccentricityOutsideTheEllipse)
    );
    let advanced = universe.advance(Date { units: 86_400 }).unwrap();
    assert_eq!(
        (advanced.date, advanced.revision),
        (Date { units: 81_920 }, Revision { number: 1 })
    );
}
