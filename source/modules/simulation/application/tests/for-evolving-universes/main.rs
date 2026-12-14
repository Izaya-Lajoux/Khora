//! The simulation, through its driving port for-evolving-universes, with no session.

use shared_kernel::{Date, MassParameter, Revision};
use simulation_application::Simulation;
use simulation_driving_port_for_evolving_universes::{
    Committed, ForEvolvingUniverses, Recipe, Refusal, UnfitRecipe,
};

#[test]
fn an_empty_universe_starts_at_its_epoch_and_reaches_each_date_asked() {
    let mut simulation = Simulation::new();
    let started = simulation.start(Recipe::Empty).unwrap();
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

/// The astronomical unit in metres, exact: IAU 2012 Resolution B2,
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>.
const ASTRONOMICAL_UNIT: f64 = 149_597_870_700.0;

/// Two bodies on an orbit of semi-major axis `semi_major_axis` in metres and eccentricity
/// `eccentricity`, with the seed of the fixtures.
fn two_body(
    [primary, secondary]: [MassParameter; 2],
    semi_major_axis: f64,
    eccentricity: f64,
) -> Recipe {
    Recipe::TwoBody {
        primary,
        secondary,
        semi_major_axis,
        eccentricity,
        seed: 137,
    }
}

/// (GM)☉ and (GM)⊕, those of `sun-earth` in documentation/reference/test-strategy/fixtures.md:
/// IAU 2015 Resolution B3, <https://arxiv.org/abs/1510.07674>.
fn sun_and_earth() -> [MassParameter; 2] {
    [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap())
}

/// A universe of two bodies takes the step of its recipe, 2¹³ s for `sun-earth`, and reaches the
/// end of the last whole step before each date asked: a day holds 10 steps, 81 920 s.
#[test]
fn a_universe_of_two_bodies_reaches_the_last_whole_step_before_each_date_asked() {
    let mut simulation = Simulation::new();
    let started = simulation
        .start(two_body(sun_and_earth(), ASTRONOMICAL_UNIT, 0.0))
        .unwrap();
    assert_eq!(started.date, Date { units: 0 });
    assert_eq!(started.unit_nanoseconds, 1_000_000_000);
    let before_one_step = simulation.advance(Date { units: 8_191 }).unwrap();
    assert_eq!(before_one_step, started);
    let advanced = simulation.advance(Date { units: 86_400 }).unwrap();
    assert_eq!(advanced.date, Date { units: 81_920 });
    assert_eq!(advanced.revision, Revision { number: 1 });
}

/// A recipe refused leaves the earlier universe in place.
#[test]
fn a_recipe_that_the_simulation_cannot_hold_is_refused() {
    let mut simulation = Simulation::new();
    let started = simulation.start(Recipe::Empty).unwrap();
    let solar =
        |semi_major_axis, eccentricity| two_body(sun_and_earth(), semi_major_axis, eccentricity);
    let refused = [
        (
            solar(ASTRONOMICAL_UNIT, 1.0),
            UnfitRecipe::EccentricityOutsideTheEllipse,
        ),
        (
            solar(ASTRONOMICAL_UNIT, -0.5),
            UnfitRecipe::EccentricityOutsideTheEllipse,
        ),
        (solar(0.0, 0.0), UnfitRecipe::SemiMajorAxisNotPositive),
        (
            two_body([MassParameter::ZERO; 2], ASTRONOMICAL_UNIT, 0.0),
            UnfitRecipe::NoMassParameter,
        ),
        // 100 au: twice its apoapsis lies beyond the 2⁴⁴ m of a frame of 2²⁴ m.
        (
            solar(100.0 * ASTRONOMICAL_UNIT, 0.0),
            UnfitRecipe::OrbitBeyondTheFrame,
        ),
        // 1 km: a dynamical time of about 2.7 × 10⁻⁶ s, far below the second of the date.
        (solar(1_000.0, 0.0), UnfitRecipe::StepBelowTheUnit),
    ];
    for (recipe, unfit) in refused {
        assert_eq!(
            simulation.start(recipe),
            Err(Refusal::UnfitRecipe(unfit)),
            "{recipe:?}"
        );
    }
    assert_eq!(simulation.advance(Date { units: 0 }), Ok(started));
}
