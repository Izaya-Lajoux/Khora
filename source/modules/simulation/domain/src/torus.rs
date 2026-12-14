//! The tori of the galactic populations: ADR 0037.
//!
//! A torus gives the position and the velocity of a member at its angles, from Fourier series in
//! the radial anomaly, built from an orbit that DOP853 integrates. The module `planar` holds the
//! tori of planar orbits in the potential of flat rotation; the module `meridional` holds the
//! tori of orbits in three dimensions, in an axisymmetric potential, through their motion in the
//! meridional plane. This module holds what the two share: the binary angles, the integration and
//! the series.
//!
//! DOP853 is the reference integrator that builds and checks the tori. The comparison with the
//! kick-drift-kick integrator of Khôra (ADR 0022) comes with CRITERION-GALAXY-27, once that
//! integrator exists.

pub mod meridional;
pub mod planar;

use ode_solvers::dop_shared::IntegrationError;
use ode_solvers::{Dop853, OutputType, SVector, System};
use std::f64::consts::TAU;

/// The tolerances of DOP853, those of the measurement of the logbook of 2026-12-13.
const RELATIVE_TOLERANCE: f64 = 1e-13;
const ABSOLUTE_TOLERANCE: f64 = 1e-15;
/// The most iterations of Newton's method, which the bisection keeps within its bracket.
const MOST_ITERATIONS: usize = 64;
/// The last correction of the radial anomaly, in radians, below which Newton's method stops; it
/// converges quadratically, so the anomaly is then far more accurate than that.
const ANOMALY_TOLERANCE: f64 = 1e-12;
/// One turn in units of a binary angle: 2⁶⁴, the square of 2³², exact in a double.
const TURN: f64 = 4_294_967_296.0 * 4_294_967_296.0;

/// An angle on 64 bits, in units of 2⁻⁶⁴ turn, so that sums wrap exactly through the modular
/// arithmetic of integers: <https://en.wikipedia.org/wiki/Binary_angular_measurement>.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BinaryAngle {
    pub units: u64,
}

impl BinaryAngle {
    /// The nearest binary angle, the angle reduced to one turn.
    pub fn from_radians(radians: f64) -> Self {
        // The cast saturates, so a fraction that rounds up to one turn gives its last unit.
        Self {
            units: ((radians / TAU).rem_euclid(1.0) * TURN).round() as u64,
        }
    }

    /// The angle in radians, from 0 to 2π.
    pub fn radians(self) -> f64 {
        self.units as f64 * (TAU / TURN)
    }

    /// The angle after `ticks` ticks at `rate` per tick: θ = θ₀ + Ω t in wrapping integers.
    #[must_use]
    pub const fn advanced(self, rate: Self, ticks: u64) -> Self {
        Self {
            units: self.units.wrapping_add(rate.units.wrapping_mul(ticks)),
        }
    }
}

/// The times and the states of DOP853 from `from` to `to`, the start included: those of its
/// accepted steps, or with `output` every `output` of time, through its dense output.
fn integrate<const N: usize, F: System<f64, SVector<f64, N>>>(
    system: F,
    start: SVector<f64, N>,
    from: f64,
    to: f64,
    output: Option<f64>,
) -> Result<(Vec<f64>, Vec<SVector<f64, N>>), IntegrationError> {
    let mut solver = Dop853::new(
        system,
        from,
        to,
        output.unwrap_or(to - from),
        start,
        RELATIVE_TOLERANCE,
        ABSOLUTE_TOLERANCE,
    );
    solver.set_output(if output.is_some() {
        OutputType::Dense
    } else {
        OutputType::Sparse
    });
    solver.integrate()?;
    Ok((solver.x_out().clone(), solver.y_out().clone()))
}

/// The state at `to`, from `start` at `from`.
fn state_at<const N: usize, F: System<f64, SVector<f64, N>>>(
    system: F,
    start: SVector<f64, N>,
    from: f64,
    to: f64,
) -> Result<SVector<f64, N>, IntegrationError> {
    if to > from {
        let (_, states) = integrate(system, start, from, to, None)?;
        Ok(states.last().copied().unwrap_or(start))
    } else {
        Ok(start)
    }
}

/// The root of a function that increases, `gap(x)` with its derivative, within `low..=high`, from
/// `start`: Newton's method, with a bisection for a step that leaves the bracket, as `rtsafe`
/// does: Press et al., Numerical Recipes, third edition, section 9.4.
fn increasing_root(
    gap: impl Fn(f64) -> (f64, f64),
    start: f64,
    (mut low, mut high): (f64, f64),
) -> f64 {
    let mut x = start;
    for _ in 0..MOST_ITERATIONS {
        let (value, slope) = gap(x);
        if value < 0.0 {
            low = x;
        } else {
            high = x;
        }
        let newton = x - value / slope;
        let next = if (low..=high).contains(&newton) {
            newton
        } else {
            f64::midpoint(low, high)
        };
        if (next - x).abs() <= ANOMALY_TOLERANCE {
            return next;
        }
        x = next;
    }
    x
}

/// (k, sin k u, cos k u) for k = 1, 2, …, each from the last by a rotation through u, which
/// saves a sine and a cosine per harmonic: Press et al., Numerical Recipes, third edition,
/// section 5.4. The series take plain products and sums, not `f64::mul_add`, which calls a
/// library function on a target without a fused multiply-add instruction, as the baseline of
/// x86-64 is: <https://doc.rust-lang.org/std/primitive.f64.html#method.mul_add>.
fn harmonics(u: f64) -> impl Iterator<Item = (f64, f64, f64)> {
    let (sin, cos) = u.sin_cos();
    std::iter::successors(Some((1.0, sin, cos)), move |&(k, sin_k, cos_k)| {
        Some((
            k + 1.0,
            sin_k * cos + cos_k * sin,
            cos_k * cos - sin_k * sin,
        ))
    })
}

/// a₀ + Σₖ aₖ cos(k u), and its derivative in u.
fn cosine_series(coefficients: &[f64], u: f64) -> (f64, f64) {
    let Some((first, rest)) = coefficients.split_first() else {
        return (0.0, 0.0);
    };
    rest.iter()
        .zip(harmonics(u))
        .fold((*first, 0.0), |(value, slope), (a, (k, sin_k, cos_k))| {
            (value + a * cos_k, slope - k * a * sin_k)
        })
}

/// Σₖ bₖ sin(k u), from k = 1, and its derivative in u.
fn sine_series(coefficients: &[f64], u: f64) -> (f64, f64) {
    coefficients
        .iter()
        .zip(harmonics(u))
        .fold((0.0, 0.0), |(value, slope), (b, (k, sin_k, cos_k))| {
            (value + b * sin_k, slope + k * b * cos_k)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn binary_angles_wrap_exactly() {
        let last = BinaryAngle { units: u64::MAX };
        assert_eq!(last.advanced(BinaryAngle { units: 2 }, 1).units, 1);
        assert_eq!(
            BinaryAngle::from_radians(-PI / 2.0),
            BinaryAngle::from_radians(3.0 * PI / 2.0)
        );
    }
}
