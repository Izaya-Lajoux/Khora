//! The fixtures of the orbits of documentation/reference/test-strategy/fixtures.md, `sun-earth`,
//! `two-body-eccentric` and `pair-by-hand`, and what the criteria observe on them: the energy,
//! the momenta and the relative orbit. They serve the tests of this package until a recipe of the
//! universe builds the same bodies.
//!
//! Each fixture starts at its barycentre, at the origin of its frame, with barycentric
//! velocities, and takes the leaf edge of its frame from its own scale (`SOLAR_LEAF_EDGE_EXPONENT`,
//! `PAIR_BY_HAND_LEAF_EDGE_EXPONENT`): CELL-3 is a maximum, not the edge of every frame.

use crate::bodies::{Bodies, Body};
use crate::gravity::shortest_dynamical_time;
use crate::integrator::{Integrator, ReferenceState, STEP_ACCURACY, Step, chosen_step};
use crate::reference_frame::{CellKey, ORIGIN_INDEX, Position, ReferenceFrame};
use shared_kernel::{Date, MassParameter, PersistentIdentifier};
use std::f64::consts::TAU;

/// The body that the secondary orbits: the Sun, or body A of `pair-by-hand`.
pub(crate) const PRIMARY: PersistentIdentifier = PersistentIdentifier { number: 1 };
/// The Earth, or body B of `pair-by-hand`.
pub(crate) const SECONDARY: PersistentIdentifier = PersistentIdentifier { number: 2 };

/// (GM)☉ and (GM)⊕ in m³ s⁻², exact: IAU 2015 Resolution B3, <https://arxiv.org/abs/1510.07674>.
pub(crate) const SOLAR_MASS_PARAMETER: f64 = 1.327_124_4e20;
pub(crate) const TERRESTRIAL_MASS_PARAMETER: f64 = 3.986_004e14;
/// The astronomical unit in metres, exact: IAU 2012 Resolution B2,
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>.
pub(crate) const ASTRONOMICAL_UNIT: f64 = 149_597_870_700.0;
const SECONDS_PER_DAY: f64 = 86_400.0;

/// The seed of the universe of every fixture of orbits, the seed of `cloud` (fixtures.md), with
/// which the measurements of the logbook started.
pub(crate) const SEED: u64 = 137;

/// The leaf edge of the solar fixtures, 2²⁰ m: 16 times below the 2²⁴ m of CELL-3, so an offset
/// resolves 1/16 m, 16 times within TOLERANCE-POSITION, and the frame spans 2⁴⁰ m, about 7.3 au,
/// on either side of its origin.
pub(crate) const SOLAR_LEAF_EDGE_EXPONENT: i32 = 20;
/// The leaf edge of `pair-by-hand`, 2⁻¹⁸ of its unit of length, with the margin of the solar
/// fixtures. Its separation of 1 plays the part of 1 au: TOLERANCE-POSITION, 1 m, is 6.7 × 10⁻¹² of
/// 1 au, so CELL-3 scales to 2²⁴ × 6.7 × 10⁻¹², about 1.1 × 10⁻⁴, whose largest power of two is
/// 2⁻¹⁴, and 16 times below it lies 2⁻¹⁸. The frame spans 4 units on either side of its origin.
pub(crate) const PAIR_BY_HAND_LEAF_EDGE_EXPONENT: i32 = -18;

/// The steps that `chosen_step` gives the fixtures, as exponents of their unit, pinned: 2¹³ s for
/// `sun-earth`, whose dynamical time is about 5.0 × 10⁶ s; 2¹¹ s for `two-body-eccentric`, whose
/// dynamical time at periapsis is about 1.3 × 10⁶ s; and 2⁸ units, 4 096 steps per orbit, for
/// `pair-by-hand`, whose dynamical time is 1. CRITERION-GRAVITY-5 runs `pair-by-hand` at the 1 024
/// and 512 steps per orbit of its definition instead, exponents 10 and 11.
pub(crate) const SUN_EARTH_STEP_EXPONENT: u32 = 13;
pub(crate) const TWO_BODY_ECCENTRIC_STEP_EXPONENT: u32 = 11;
pub(crate) const PAIR_BY_HAND_STEP_EXPONENT: u32 = 8;

/// A body of a fixture, from the barycentre, in the units of length and time of the fixture.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Initial {
    pub(crate) identifier: PersistentIdentifier,
    pub(crate) position: [f64; 3],
    pub(crate) velocity: [f64; 3],
    pub(crate) mass_parameter: MassParameter,
}

/// A fixture of two bodies on one orbit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fixture {
    pub(crate) name: &'static str,
    /// The primary, then the secondary.
    pub(crate) bodies: [Initial; 2],
    pub(crate) leaf_edge_exponent: i32,
    /// The time of one unit of the date, in the time unit of the fixture.
    pub(crate) unit: f64,
    /// The period of the two-body formula, T = 2π √(a³ / (μ₁ + μ₂)), in the time unit of the
    /// fixture.
    pub(crate) period: f64,
    pub(crate) orbits: u32,
    /// The pinned step, as an exponent of the unit.
    pub(crate) step_exponent: u32,
}

/// The primary and the secondary at the periapsis of an orbit of semi-major axis `semi_major_axis`
/// and eccentricity `eccentricity`, the secondary on the axis x and moving along y, around their
/// barycentre at the origin. The speed at periapsis, √(μ (1 + e) / `r_p`), follows from the mass
/// parameters in binary32, which the bodies carry.
fn kepler_pair(
    primary: MassParameter,
    secondary: MassParameter,
    semi_major_axis: f64,
    eccentricity: f64,
) -> [Initial; 2] {
    let [primary_weight, secondary_weight] =
        [primary, secondary].map(|each| f64::from(each.cubic_metres_per_square_second()));
    let total = primary_weight + secondary_weight;
    let periapsis = semi_major_axis * (1.0 - eccentricity);
    let speed = (total * (1.0 + eccentricity) / periapsis).sqrt();
    let share = |weight: f64| weight / total;
    [
        Initial {
            identifier: PRIMARY,
            position: [-share(secondary_weight) * periapsis, 0.0, 0.0],
            velocity: [0.0, -share(secondary_weight) * speed, 0.0],
            mass_parameter: primary,
        },
        Initial {
            identifier: SECONDARY,
            position: [share(primary_weight) * periapsis, 0.0, 0.0],
            velocity: [0.0, share(primary_weight) * speed, 0.0],
            mass_parameter: secondary,
        },
    ]
}

fn solar(name: &'static str, eccentricity: f64, step_exponent: u32) -> Fixture {
    let [sun, earth] = [SOLAR_MASS_PARAMETER, TERRESTRIAL_MASS_PARAMETER]
        .map(|value| MassParameter::new(value as f32).unwrap());
    Fixture {
        name,
        bodies: kepler_pair(sun, earth, ASTRONOMICAL_UNIT, eccentricity),
        leaf_edge_exponent: SOLAR_LEAF_EDGE_EXPONENT,
        // The second of a universe whose unit is 10⁹ ns.
        unit: 1.0,
        // The formula with the exact values; their binary32 forms shift it by about 10⁻⁸.
        period: TAU
            * (ASTRONOMICAL_UNIT.powi(3) / (SOLAR_MASS_PARAMETER + TERRESTRIAL_MASS_PARAMETER))
                .sqrt(),
        orbits: 100,
        step_exponent,
    }
}

/// `sun-earth`: (GM)☉ and (GM)⊕ on a circular orbit of radius 1 au, over 100 orbits.
pub(crate) fn sun_earth() -> Fixture {
    solar("sun-earth", 0.0, SUN_EARTH_STEP_EXPONENT)
}

/// `two-body-eccentric`: the same bodies, a = 1 au, e = 0.6, from periapsis, over 100 orbits.
pub(crate) fn two_body_eccentric() -> Fixture {
    solar("two-body-eccentric", 0.6, TWO_BODY_ECCENTRIC_STEP_EXPONENT)
}

/// `pair-by-hand`: two mass parameters of ½, A at (−½, 0) with velocity (0, −½), B at (½, 0)
/// with velocity (0, ½), in natural units: a relative circle of radius 1 and period 2π. The unit
/// of the date is 2π/2²⁰, so an orbit lasts 2²⁰ units, a quarter period 2¹⁸, and 1 024 steps per
/// orbit are steps of 2¹⁰ units.
pub(crate) fn pair_by_hand() -> Fixture {
    let half = MassParameter::new(0.5).unwrap();
    Fixture {
        name: "pair-by-hand",
        bodies: [
            Initial {
                identifier: PRIMARY,
                position: [-0.5, 0.0, 0.0],
                velocity: [0.0, -0.5, 0.0],
                mass_parameter: half,
            },
            Initial {
                identifier: SECONDARY,
                position: [0.5, 0.0, 0.0],
                velocity: [0.0, 0.5, 0.0],
                mass_parameter: half,
            },
        ],
        leaf_edge_exponent: PAIR_BY_HAND_LEAF_EDGE_EXPONENT,
        unit: TAU / 1_048_576.0,
        period: TAU,
        orbits: 100,
        step_exponent: PAIR_BY_HAND_STEP_EXPONENT,
    }
}

/// The position at `coordinates` from the origin of `frame`: the whole edges in the key, the
/// remainder rounded to the nearest binary32 offset, a remainder that rounds to 1 carrying into
/// the next cell (CELL-4).
pub(crate) fn position_in(frame: ReferenceFrame, coordinates: [f64; 3]) -> Position {
    let edge = frame.leaf_edge();
    let (mut indices, mut offset) = ([0; 3], [0.0; 3]);
    for axis in 0..3 {
        let cells = coordinates[axis] / edge;
        let whole = cells.floor();
        let mut remainder = (cells - whole) as f32;
        let mut index = whole + f64::from(ORIGIN_INDEX);
        if remainder >= 1.0 {
            remainder = 0.0;
            index += 1.0;
        }
        indices[axis] = index as u32;
        offset[axis] = remainder;
    }
    Position::new(CellKey::from_indices(indices).unwrap(), offset).unwrap()
}

impl Fixture {
    pub(crate) fn frame(&self) -> ReferenceFrame {
        ReferenceFrame::new(self.leaf_edge_exponent).unwrap()
    }

    /// The stored state of the fixture in its own frame.
    pub(crate) fn bodies(&self) -> Bodies {
        self.bodies_in(self.frame())
    }

    /// The stored state of the fixture in `frame`, at the same places from its origin: a frame
    /// placed elsewhere in its parent moves the fixture by whole cells of the parent.
    pub(crate) fn bodies_in(&self, frame: ReferenceFrame) -> Bodies {
        let bodies = self.bodies.map(|initial| Body {
            identifier: initial.identifier,
            position: position_in(frame, initial.position),
            velocity: initial.velocity,
            mass_parameter: initial.mass_parameter,
        });
        Bodies::new(frame, bodies).unwrap()
    }

    /// The step of 2^`exponent` units of the fixture.
    pub(crate) fn step_of(&self, exponent: u32) -> Step {
        Step::new(self.unit, exponent).unwrap()
    }

    /// The pinned step of the fixture.
    pub(crate) fn step(&self) -> Step {
        self.step_of(self.step_exponent)
    }

    /// The stored state of the fixture, advanced by `step` from the date 0.
    pub(crate) fn integrator(&self, step: Step) -> Integrator<Bodies> {
        Integrator::new(self.bodies(), step, SEED, Date { units: 0 })
    }

    /// The reference in binary64, from the same stored state, advanced by `step`.
    pub(crate) fn reference(&self, step: Step) -> Integrator<ReferenceState> {
        let state = ReferenceState::from_bodies(&self.bodies());
        Integrator::new(state, step, SEED, Date { units: 0 })
    }

    /// The steps of the run of `orbits` orbits at `step`, rounded to the nearest whole step.
    pub(crate) fn steps_for(&self, orbits: f64, step: Step) -> u64 {
        (orbits * self.period / step.duration()).round() as u64
    }
}

/// A state that the criteria observe, in binary64.
pub(crate) trait Snapshot {
    fn snapshot(&self) -> ReferenceState;
}

impl Snapshot for Bodies {
    fn snapshot(&self) -> ReferenceState {
        ReferenceState::from_bodies(self)
    }
}

impl Snapshot for ReferenceState {
    fn snapshot(&self) -> ReferenceState {
        self.clone()
    }
}

/// The quantities that an isolated group conserves, weighted by mass parameters (notation.md):
/// `E_μ`, `P_μ` and `L_μ`, the momenta in the barycentric frame, with the scales of SAMPLING-4.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Observed {
    pub(crate) energy: f64,
    pub(crate) momentum: [f64; 3],
    pub(crate) angular_momentum: [f64; 3],
    /// Σ μ |v|.
    pub(crate) momentum_scale: f64,
    /// Σ μ |r × v|.
    pub(crate) angular_momentum_scale: f64,
}

pub(crate) fn norm(vector: [f64; 3]) -> f64 {
    (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt()
}

pub(crate) fn difference(one: [f64; 3], other: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| one[axis] - other[axis])
}

pub(crate) fn cross(one: [f64; 3], other: [f64; 3]) -> [f64; 3] {
    [
        one[1] * other[2] - one[2] * other[1],
        one[2] * other[0] - one[0] * other[2],
        one[0] * other[1] - one[1] * other[0],
    ]
}

/// The conserved quantities of `state`, in binary64.
pub(crate) fn observe(state: &ReferenceState) -> Observed {
    let (positions, velocities) = (state.positions(), state.velocities());
    let weights = state.mass_parameters();
    let total: f64 = weights.iter().sum();
    let weighted_mean = |vectors: &[[f64; 3]]| -> [f64; 3] {
        std::array::from_fn(|axis| {
            vectors
                .iter()
                .zip(weights)
                .map(|(vector, weight)| weight * vector[axis])
                .sum::<f64>()
                / total
        })
    };
    let (barycentre, drift) = (weighted_mean(positions), weighted_mean(velocities));
    let mut observed = Observed {
        energy: 0.0,
        momentum: [0.0; 3],
        angular_momentum: [0.0; 3],
        momentum_scale: 0.0,
        angular_momentum_scale: 0.0,
    };
    for (index, ((position, velocity), weight)) in
        positions.iter().zip(velocities).zip(weights).enumerate()
    {
        let speed = norm(*velocity);
        observed.energy += 0.5 * weight * speed * speed;
        for (other, other_weight) in positions[index + 1..].iter().zip(&weights[index + 1..]) {
            observed.energy -= weight * other_weight / norm(difference(*other, *position));
        }
        let moment = cross(
            difference(*position, barycentre),
            difference(*velocity, drift),
        );
        for axis in 0..3 {
            observed.momentum[axis] += weight * velocity[axis];
            observed.angular_momentum[axis] += weight * moment[axis];
        }
        observed.momentum_scale += weight * speed;
        observed.angular_momentum_scale += weight * norm(moment);
    }
    observed
}

/// The position and the velocity of the body `identifier` in `state`.
pub(crate) fn body_of(
    state: &ReferenceState,
    identifier: PersistentIdentifier,
) -> ([f64; 3], [f64; 3]) {
    let index = state
        .identifiers()
        .iter()
        .position(|each| *each == identifier)
        .unwrap();
    (state.positions()[index], state.velocities()[index])
}

/// The position and the velocity of the secondary relative to the primary.
pub(crate) fn relative(state: &ReferenceState) -> ([f64; 3], [f64; 3]) {
    let (primary, secondary) = (body_of(state, PRIMARY), body_of(state, SECONDARY));
    (
        difference(secondary.0, primary.0),
        difference(secondary.1, primary.1),
    )
}

mod tests {
    use super::*;

    /// The recipe of the step still gives the pinned step of each fixture.
    #[test]
    fn the_recipe_of_the_step_gives_the_pinned_step_of_each_fixture() {
        for fixture in [sun_earth(), two_body_eccentric(), pair_by_hand()] {
            let bodies = fixture.bodies();
            let time = shortest_dynamical_time(&bodies).unwrap();
            let step = chosen_step(&bodies, fixture.unit).unwrap();
            println!(
                "{}: shortest dynamical time {time:.6e}, η τ {:.6e}, step 2^{} units = {:.6e}, \
                 {:.1} steps per orbit",
                fixture.name,
                STEP_ACCURACY * time,
                step.exponent(),
                step.duration(),
                fixture.period / step.duration()
            );
            assert_eq!(step, fixture.step(), "{}", fixture.name);
        }
    }

    /// STEP-1 in the natural units of `pair-by-hand`: 2¹⁰ units of 2π/2²⁰ last 2π/1 024, bit for
    /// bit, and a quarter period is the integer date 2¹⁸.
    #[test]
    fn a_step_of_two_to_the_ten_units_of_pair_by_hand_lasts_two_pi_over_1024_exactly() {
        let fixture = pair_by_hand();
        assert_eq!(
            fixture.step_of(10).duration().to_bits(),
            (TAU / 1_024.0).to_bits()
        );
        assert_eq!(
            fixture.step_of(11).duration().to_bits(),
            (TAU / 512.0).to_bits()
        );
        assert_eq!(fixture.step_of(10).units() * 1_024, 1 << 20);
        assert_eq!(
            (fixture.unit * f64::from(1_u32 << 18)).to_bits(),
            (TAU / 4.0).to_bits()
        );
    }

    /// The two-body formula gives `sun-earth` a period of 365.256 35 days (gravity.md), to its
    /// last digit, from the exact mass parameters and from their binary32 forms alike.
    #[test]
    fn the_period_of_sun_earth_from_the_formula_is_365_256_35_days() {
        let days = sun_earth().period / SECONDS_PER_DAY;
        let stored = [SOLAR_MASS_PARAMETER, TERRESTRIAL_MASS_PARAMETER]
            .map(|value| f64::from(value as f32))
            .iter()
            .sum::<f64>();
        let from_binary32 = TAU * (ASTRONOMICAL_UNIT.powi(3) / stored).sqrt() / SECONDS_PER_DAY;
        println!(
            "{days:.9} days from the exact values, {from_binary32:.9} days from binary32, a \
             relative difference of {:.2e}",
            (from_binary32 / days - 1.0).abs()
        );
        assert!((days - 365.256_35).abs() < 5e-6);
        assert!((from_binary32 - 365.256_35).abs() < 5e-6);
    }

    /// Each fixture starts with its barycentre at the origin and no momentum, within the rounding
    /// of its positions; `pair-by-hand` holds its analytic values exactly: `E_μ` = −⅛, `P_μ` = 0 and
    /// Σ μ |v| = ½.
    #[test]
    fn the_fixtures_start_at_their_barycentre() {
        for fixture in [sun_earth(), two_body_eccentric(), pair_by_hand()] {
            let state = ReferenceState::from_bodies(&fixture.bodies());
            let observed = observe(&state);
            let total: f64 = state.mass_parameters().iter().sum();
            let barycentre: [f64; 3] = std::array::from_fn(|axis| {
                state
                    .positions()
                    .iter()
                    .zip(state.mass_parameters())
                    .map(|(position, weight)| weight * position[axis])
                    .sum::<f64>()
                    / total
            });
            let (separation, _) = relative(&state);
            println!(
                "{}: barycentre {:.3e} of the separation, momentum {:.3e} of Σ μ |v|",
                fixture.name,
                norm(barycentre) / norm(separation),
                norm(observed.momentum) / observed.momentum_scale
            );
            assert!(norm(barycentre) <= 1e-12 * norm(separation));
            assert!(norm(observed.momentum) <= 1e-15 * observed.momentum_scale);
        }
        let observed = observe(&ReferenceState::from_bodies(&pair_by_hand().bodies()));
        assert_eq!(observed.energy, -0.125);
        assert_eq!(observed.momentum, [0.0; 3]);
        assert_eq!(observed.momentum_scale, 0.5);
    }
}
