//! The recipe of a universe of two bodies on one Kepler orbit: two mass parameters, a semi-major
//! axis in metres and an eccentricity, started at periapsis around their barycentre, at rest at
//! the origin of their frame. The fixtures of orbits of documentation/reference/test-strategy/
//! fixtures.md, `sun-earth`, `two-body-eccentric` and `pair-by-hand`, are built by this recipe.
//!
//! The recipe chooses the leaf edge of its frame from the orbit, as the fixtures chose theirs.
//! CELL-3 bounds the edge of a frame that holds bodies at 2²⁴ m, where the step of an offset is
//! the 1 m of TOLERANCE-POSITION; it is a maximum, not the edge of every frame. The solar fixtures
//! keep a margin of 2⁴ under it, 2²⁰ m for an orbit of 1 au, so an offset resolves 1/16 m. An
//! orbit smaller than 1 au keeps the relative resolution of that orbit: `pair-by-hand`, of
//! semi-major axis 1, scales CELL-3 by 1/(1 au) to 2²⁴ × 6.7 × 10⁻¹², about 1.1 × 10⁻⁴, whose
//! largest power of two is 2⁻¹⁴, and takes 2⁻¹⁸ with the same margin. The rule is therefore:
//!
//! 1. The fine edge is 2⁻⁴ of the largest power of two not above 2²⁴ m × min(1, a / 1 au).
//! 2. If the frame of that edge, 2²⁰ edges on either side of its origin, does not hold twice the
//!    apoapsis of the relative orbit, a (1 + e), the edge doubles until it does.
//! 3. An edge beyond 2²⁴ m, or below the normal range of binary64, refuses the orbit.
//!
//! Each body stays within its share of the separation from the barycentre, so within the
//! apoapsis of the relative orbit; the factor of two leaves the errors of the scheme room before
//! a drift would leave the frame. A larger orbit needs a frame of frames (POSITION-1).

use crate::bodies::{Bodies, Body, LARGEST_LEAF_EDGE_EXPONENT};
use crate::reference_frame::{
    CELLS_PER_AXIS, CellKey, FrameError, LEVELS, ORIGIN_INDEX, Position, ReferenceFrame,
    power_of_two,
};
use shared_kernel::{MassParameter, PersistentIdentifier};

/// The body that the secondary orbits.
pub const PRIMARY: PersistentIdentifier = PersistentIdentifier { number: 1 };
/// The body that orbits the primary.
pub const SECONDARY: PersistentIdentifier = PersistentIdentifier { number: 2 };

/// The astronomical unit in metres, exact: IAU 2012 Resolution B2,
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>.
pub const ASTRONOMICAL_UNIT: f64 = 149_597_870_700.0;

/// The margin of the leaf edge under the bound of CELL-3, as an exponent of two: that of the
/// solar fixtures, 2²⁰ m under 2²⁴ m.
const MARGIN_EXPONENT: i32 = 4;

/// Why the recipe refuses an orbit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwoBodyError {
    /// An eccentricity outside [0, 1): no ellipse, or not a number.
    EccentricityOutsideTheEllipse,
    /// A semi-major axis at or below zero, or not a number.
    SemiMajorAxisNotPositive,
    /// Two mass parameters of zero: nothing pulls.
    NoMassParameter,
    /// An orbit that no frame within CELL-3 holds, by the rule of the module, or whose two bodies
    /// would start at one position of the frame.
    OrbitBeyondTheFrame,
}

/// A body of the recipe before it enters its frame, from the barycentre, in metres and metres
/// per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InitialBody {
    pub identifier: PersistentIdentifier,
    pub position: [f64; 3],
    pub velocity: [f64; 3],
    pub mass_parameter: MassParameter,
}

/// Two bodies at the periapsis of one Kepler orbit, in the frame that the recipe chooses.
#[derive(Clone, Debug, PartialEq)]
pub struct TwoBody {
    initial: [InitialBody; 2],
    bodies: Bodies,
}

impl TwoBody {
    /// The primary and the secondary at the periapsis of an orbit of semi-major axis
    /// `semi_major_axis` in metres and eccentricity `eccentricity`, the secondary on the axis x
    /// and moving along y, around their barycentre at the origin of their frame, at rest. The
    /// speed at periapsis, √(μ (1 + e) / `r_p`), follows from the mass parameters in binary32,
    /// which the bodies carry.
    pub fn new(
        primary: MassParameter,
        secondary: MassParameter,
        semi_major_axis: f64,
        eccentricity: f64,
    ) -> Result<Self, TwoBodyError> {
        if !(0.0..1.0).contains(&eccentricity) {
            return Err(TwoBodyError::EccentricityOutsideTheEllipse);
        }
        if semi_major_axis.is_nan() || semi_major_axis <= 0.0 {
            return Err(TwoBodyError::SemiMajorAxisNotPositive);
        }
        let [primary_weight, secondary_weight] =
            [primary, secondary].map(|each| f64::from(each.cubic_metres_per_square_second()));
        let total = primary_weight + secondary_weight;
        if total == 0.0 {
            return Err(TwoBodyError::NoMassParameter);
        }
        let frame = ReferenceFrame::new(leaf_edge_exponent(semi_major_axis, eccentricity)?)
            .map_err(|_beyond: FrameError| TwoBodyError::OrbitBeyondTheFrame)?;
        let periapsis = semi_major_axis * (1.0 - eccentricity);
        let speed = (total * (1.0 + eccentricity) / periapsis).sqrt();
        let share = |weight: f64| weight / total;
        let initial = [
            InitialBody {
                identifier: PRIMARY,
                position: [-share(secondary_weight) * periapsis, 0.0, 0.0],
                velocity: [0.0, -share(secondary_weight) * speed, 0.0],
                mass_parameter: primary,
            },
            InitialBody {
                identifier: SECONDARY,
                position: [share(primary_weight) * periapsis, 0.0, 0.0],
                velocity: [0.0, share(primary_weight) * speed, 0.0],
                mass_parameter: secondary,
            },
        ];
        // A speed that is not finite gives a velocity that `Bodies::new` refuses in `bodies_in`.
        let bodies = bodies_in(&initial, frame)?;
        let positions = bodies.positions();
        if positions[0] == positions[1] {
            return Err(TwoBodyError::OrbitBeyondTheFrame);
        }
        Ok(Self { initial, bodies })
    }

    /// The primary, then the secondary, before they enter the frame.
    pub const fn initial(&self) -> [InitialBody; 2] {
        self.initial
    }

    /// The frame that the recipe chose.
    pub const fn frame(&self) -> ReferenceFrame {
        self.bodies.frame()
    }

    /// The stored state of the recipe in its own frame.
    pub const fn bodies(&self) -> &Bodies {
        &self.bodies
    }

    /// The stored state of the recipe in `frame`, at the same places from its origin: a frame
    /// placed elsewhere in its parent moves the bodies by whole cells of the parent.
    pub fn bodies_in(&self, frame: ReferenceFrame) -> Result<Bodies, TwoBodyError> {
        bodies_in(&self.initial, frame)
    }
}

/// The exponent of the leaf edge of the frame of an orbit, by the rule of the module.
fn leaf_edge_exponent(semi_major_axis: f64, eccentricity: f64) -> Result<i32, TwoBodyError> {
    let scaled =
        power_of_two(LARGEST_LEAF_EDGE_EXPONENT) * (semi_major_axis / ASTRONOMICAL_UNIT).min(1.0);
    if !scaled.is_normal() {
        return Err(TwoBodyError::OrbitBeyondTheFrame);
    }
    // The exponent of a normal binary64 is the floor of its base-2 logarithm, exactly: IEEE
    // 754-2019, section 3.4, and <https://doc.rust-lang.org/std/primitive.f64.html#method.to_bits>.
    let fine = ((scaled.to_bits() >> 52) & 0x7FF) as i32 - 1023 - MARGIN_EXPONENT;
    let held = 2.0 * semi_major_axis * (1.0 + eccentricity);
    // The frame spans 2²⁰ edges on either side of its origin.
    let half_span_cells = LEVELS as i32 - 1;
    (fine..=LARGEST_LEAF_EDGE_EXPONENT)
        .find(|exponent| held < power_of_two(exponent + half_span_cells))
        .ok_or(TwoBodyError::OrbitBeyondTheFrame)
}

/// `initial` in `frame`.
fn bodies_in(initial: &[InitialBody; 2], frame: ReferenceFrame) -> Result<Bodies, TwoBodyError> {
    let bodies = initial
        .iter()
        .map(|each| {
            Ok(Body {
                identifier: each.identifier,
                position: position_in(frame, each.position)
                    .map_err(|_outside: FrameError| TwoBodyError::OrbitBeyondTheFrame)?,
                velocity: each.velocity,
                mass_parameter: each.mass_parameter,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Bodies::new(frame, bodies).map_err(|_refused| TwoBodyError::OrbitBeyondTheFrame)
}

/// The position at `coordinates` in metres from the origin of `frame`: the whole edges in the key,
/// the remainder rounded to the nearest binary32 offset, a remainder that rounds to 1 carrying
/// into the next cell (CELL-4), or the refusal of a position beyond the cells of the frame.
pub fn position_in(frame: ReferenceFrame, coordinates: [f64; 3]) -> Result<Position, FrameError> {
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
        // A coordinate that is not finite fails this test too.
        if !(0.0..f64::from(CELLS_PER_AXIS)).contains(&index) {
            return Err(FrameError::IndexOutsideTheFrame);
        }
        indices[axis] = index as u32;
        offset[axis] = remainder;
    }
    Position::new(CellKey::from_indices(indices)?, offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mass(value: f32) -> MassParameter {
        MassParameter::new(value).unwrap()
    }

    /// The rule of the leaf edge: 2²⁰ m from 1 au up to the orbits that a frame of 2²⁰ m holds,
    /// then coarser up to 2²⁴ m; finer below 1 au, with the relative resolution of 1 au.
    #[test]
    fn the_recipe_chooses_the_leaf_edge_from_the_orbit() {
        let sun = mass(1.327_124_4e20);
        let earth = mass(3.986_004e14);
        let edge = |axis: f64, eccentricity: f64| {
            TwoBody::new(sun, earth, axis, eccentricity)
                .map(|orbit| orbit.frame().leaf_edge_exponent())
        };
        assert_eq!(edge(ASTRONOMICAL_UNIT, 0.0), Ok(20));
        assert_eq!(edge(ASTRONOMICAL_UNIT, 0.6), Ok(20));
        assert_eq!(edge(0.5 * ASTRONOMICAL_UNIT, 0.0), Ok(19));
        // Twice an apoapsis of 5.2 au, beyond the 2⁴⁰ m of a frame of 2²⁰ m: 2²¹ m.
        assert_eq!(edge(5.2 * ASTRONOMICAL_UNIT, 0.0), Ok(21));
        // Twice an apoapsis of 100 au, beyond the 2⁴⁴ m of a frame of 2²⁴ m.
        assert_eq!(
            edge(100.0 * ASTRONOMICAL_UNIT, 0.0),
            Err(TwoBodyError::OrbitBeyondTheFrame)
        );
        let half = mass(0.5);
        assert_eq!(
            TwoBody::new(half, half, 1.0, 0.0).map(|orbit| orbit.frame().leaf_edge_exponent()),
            Ok(-18)
        );
    }

    #[test]
    fn the_recipe_refuses_an_orbit_that_is_no_ellipse_or_that_nothing_pulls() {
        let one = mass(1.0);
        for eccentricity in [-0.1, 1.0, 1.5, f64::NAN] {
            assert_eq!(
                TwoBody::new(one, one, 1.0, eccentricity),
                Err(TwoBodyError::EccentricityOutsideTheEllipse),
                "{eccentricity}"
            );
        }
        for axis in [0.0, -1.0, f64::NAN] {
            assert_eq!(
                TwoBody::new(one, one, axis, 0.0),
                Err(TwoBodyError::SemiMajorAxisNotPositive),
                "{axis}"
            );
        }
        assert_eq!(
            TwoBody::new(MassParameter::ZERO, MassParameter::ZERO, 1.0, 0.0),
            Err(TwoBodyError::NoMassParameter)
        );
        assert!(TwoBody::new(one, MassParameter::ZERO, 1.0, 0.0).is_ok());
        assert_eq!(
            TwoBody::new(one, one, f64::INFINITY, 0.0),
            Err(TwoBodyError::OrbitBeyondTheFrame)
        );
        assert_eq!(
            TwoBody::new(one, one, 1e-320, 0.0),
            Err(TwoBodyError::OrbitBeyondTheFrame)
        );
    }

    /// Each body stays within half the frame at the apoapsis of the relative orbit.
    #[test]
    fn the_frame_holds_twice_the_apoapsis() {
        let one = mass(1.0);
        for (axis, eccentricity) in [(1.0, 0.0), (1.0, 0.9), (2e12, 0.6), (1e12, 0.0)] {
            let orbit = TwoBody::new(one, one, axis, eccentricity).unwrap();
            let half_span = orbit.frame().leaf_edge() * f64::from(ORIGIN_INDEX);
            assert!(
                2.0 * axis * (1.0 + eccentricity) < half_span,
                "{axis} {eccentricity}"
            );
        }
    }
}
