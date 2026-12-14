//! Planar tori in the potential of flat rotation `Φ = v₀² ln R`, with `v₀ = 1`: ADR 0037.
//!
//! Lengths are in any unit of radius and speeds in `v₀`; the potential is free of scale, so a
//! torus holds in every unit of radius. A torus is built from launch conditions in the plane: a
//! radius and an angular momentum about the axis, with no radial speed, so that the launch is a
//! turning point of the radius. DOP853 integrates the orbit in the time of Sundman `s`, with
//! `dt = R ds`, from the launch to the other turning point; the radial anomaly `u` is that time
//! rescaled to 2π per radial period. Three Fourier series in `u` then hold the orbit, with the
//! radial angle `θ_R` and the azimuthal angle `θ_φ` zero at the launch:
//!
//! - `R(u) = a₀ + Σ aₖ cos(k u)`;
//! - `θ_R(u) = u + Σ bₖ sin(k u)`;
//! - `φ(u) = θ_φ + Σ cₖ sin(k u)`.
//!
//! The radial anomaly cuts the terms of an orbit of eccentricity 0.90 from 76 to 4 at 1e-4 of its
//! mean radius: documentation/logbook/2026-12-13-the-fourier-terms-that-an-orbit-needs.md. The
//! orbit is symmetric under the reversal of time about its launch, so `R` is even in `u` and the
//! two residuals are odd: cosines and sines suffice.
//!
//! DOP853 is the reference integrator that builds and checks the tori. The comparison with the
//! kick-drift-kick integrator of Khôra (ADR 0022) comes with CRITERION-GALAXY-27, once that
//! integrator exists.

use ode_solvers::dop_shared::IntegrationError;
use ode_solvers::{Dop853, OutputType, System, Vector4};
use std::f64::consts::{PI, TAU};

/// The tolerances of DOP853, those of the measurement of the logbook.
const RELATIVE_TOLERANCE: f64 = 1e-13;
const ABSOLUTE_TOLERANCE: f64 = 1e-15;
/// The samples of half a radial period, launch excluded. The fit takes every other sample, so
/// 256 in a period; the residual takes them all, so the midpoints between two fitted samples too.
const HALF_PERIOD_SAMPLES: usize = 256;
/// The most harmonics of a series: a quarter of the fitted samples, far from aliasing.
const MOST_HARMONICS: usize = HALF_PERIOD_SAMPLES / 4;
/// The time of Sundman within which the radius must turn. That time is free of scale in this
/// potential (`R → λR`, `t → λt`), and half a radial period lasts a few units of it.
const SUNDMAN_HORIZON: f64 = 1e3;
/// The most iterations of Newton's method, which the bisection keeps within its bracket.
const MOST_ITERATIONS: usize = 64;
/// The last correction of the radial anomaly, in radians, below which Newton's method stops; it
/// converges quadratically, so the anomaly is then far more accurate than that.
const ANOMALY_TOLERANCE: f64 = 1e-12;
/// One turn in units of a binary angle: 2⁶⁴, the square of 2³², exact in a double.
const TURN: f64 = 4_294_967_296.0 * 4_294_967_296.0;

/// The state of the orbit in the time of Sundman: R, `v_R`, φ, t.
type State = Vector4<f64>;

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

/// The two angles of a planar torus, both zero at its launch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Angles {
    pub radial: BinaryAngle,
    pub azimuthal: BinaryAngle,
}

impl Angles {
    /// The angles after `ticks` ticks at `rates` per tick.
    #[must_use]
    pub const fn advanced(self, rates: Self, ticks: u64) -> Self {
        Self {
            radial: self.radial.advanced(rates.radial, ticks),
            azimuthal: self.azimuthal.advanced(rates.azimuthal, ticks),
        }
    }
}

/// A position and a velocity in the plane, about the centre of the potential.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSpacePoint {
    pub position: [f64; 2],
    pub velocity: [f64; 2],
}

/// The largest gaps between a torus and the integration that built it, over its samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Residual {
    /// In units of the mean radius, the mean of the two turning radii.
    pub position: f64,
    /// In units of `v₀`, the circular speed.
    pub velocity: f64,
}

/// The harmonics that each series keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harmonics {
    pub radius: usize,
    pub radial_angle: usize,
    pub azimuth: usize,
}

/// Why a torus cannot be built.
#[derive(Debug)]
pub enum BuildError {
    /// The radius does not turn within the horizon: a circular orbit has no radial anomaly.
    NoTurningPoint,
    /// DOP853 failed.
    Integration(IntegrationError),
    /// A series needs more harmonics than `MOST_HARMONICS` to hold the residual within the
    /// tolerance.
    TooManyHarmonics,
}

impl From<IntegrationError> for BuildError {
    fn from(error: IntegrationError) -> Self {
        Self::Integration(error)
    }
}

/// A planar torus: its frequencies and its three series in the radial anomaly.
#[derive(Clone, Debug, PartialEq)]
pub struct Torus {
    angular_momentum: f64,
    energy: f64,
    radial_frequency: f64,
    azimuthal_frequency: f64,
    /// a₀, a₁, …: the radius.
    radius: Vec<f64>,
    /// b₁, b₂, …: the radial angle less the anomaly.
    radial_angle: Vec<f64>,
    /// c₁, c₂, …: the azimuth less the azimuthal angle.
    azimuth: Vec<f64>,
    residual: Residual,
}

impl Torus {
    /// The torus of the orbit launched at `radius` with `angular_momentum` and no radial speed,
    /// whose residual stays within `tolerance`: in units of the mean radius for the position, of
    /// `v₀` for the velocity. Each series keeps the fewest harmonics that hold it, in its value
    /// and its derivative, within a tolerance of its own at every sample: in units of the mean
    /// radius for the radius, in radians for the angles.
    pub fn build(radius: f64, angular_momentum: f64, tolerance: f64) -> Result<Self, BuildError> {
        let launch = State::new(radius, 0.0, 0.0, 0.0);
        let turn = turning_point(angular_momentum, launch)?;
        let samples = half_period(angular_momentum, launch, turn)?;
        let other = samples[HALF_PERIOD_SAMPLES];
        let radial_frequency = PI / other[3];
        let azimuthal_frequency = other[2] / other[3];
        // The second half of the period mirrors the first about the other turning point.
        let period: Vec<State> = (0..2 * HALF_PERIOD_SAMPLES)
            .map(|i| {
                samples.get(i).copied().unwrap_or_else(|| {
                    let mirror = samples[2 * HALF_PERIOD_SAMPLES - i];
                    State::new(
                        mirror[0],
                        -mirror[1],
                        2.0 * other[2] - mirror[2],
                        2.0 * other[3] - mirror[3],
                    )
                })
            })
            .collect();
        let anomalies: Vec<f64> = (0..period.len()).map(anomaly_of_sample).collect();
        let mean_radius = f64::midpoint(radius, other[0]);
        // The values of each series and their derivatives in u, with ds/du = turn/π.
        let sundman_per_anomaly = turn / PI;
        let radii = Samples::new(&period, |state, _| {
            (
                state[0] / mean_radius,
                state[0] * state[1] * sundman_per_anomaly / mean_radius,
            )
        });
        let radial_angles = Samples::new(&period, |state, u| {
            (
                radial_frequency * state[3] - u,
                radial_frequency * state[0] * sundman_per_anomaly - 1.0,
            )
        });
        let azimuths = Samples::new(&period, |state, _| {
            (
                state[2] - azimuthal_frequency * state[3],
                (angular_momentum / state[0] - azimuthal_frequency * state[0])
                    * sundman_per_anomaly,
            )
        });
        let radius_coefficients = coefficients(&radii.values, &anomalies).0;
        let radial_angle_coefficients = coefficients(&radial_angles.values, &anomalies).1;
        let azimuth_coefficients = coefficients(&azimuths.values, &anomalies).1;
        // The velocity comes from the derivatives of the series, divided by dθ_R/du, which falls
        // to about R_p/R_a near the pericentre; series that hold their values and derivatives
        // within a tolerance can then miss it in the velocity. The tolerance of the series halves
        // until the torus holds the integration within `tolerance` in position and in velocity,
        // or a series needs more than `MOST_HARMONICS` harmonics.
        let mut series_tolerance = tolerance;
        for _ in 0..MOST_ITERATIONS {
            let mut torus = Self {
                angular_momentum,
                energy: angular_momentum.powi(2) / (2.0 * radius.powi(2)) + radius.ln(),
                radial_frequency,
                azimuthal_frequency,
                radius: cut(
                    &radius_coefficients,
                    &radii,
                    &anomalies,
                    series_tolerance,
                    cosine_series,
                )?
                .into_iter()
                .map(|coefficient| coefficient * mean_radius)
                .collect(),
                radial_angle: cut(
                    &radial_angle_coefficients[1..],
                    &radial_angles,
                    &anomalies,
                    series_tolerance,
                    sine_series,
                )?,
                azimuth: cut(
                    &azimuth_coefficients[1..],
                    &azimuths,
                    &anomalies,
                    series_tolerance,
                    sine_series,
                )?,
                residual: Residual {
                    position: 0.0,
                    velocity: 0.0,
                },
            };
            torus.residual = torus.residual_against(&period, mean_radius);
            if torus.residual.position <= tolerance && torus.residual.velocity <= tolerance {
                return Ok(torus);
            }
            series_tolerance /= 2.0;
        }
        Err(BuildError::TooManyHarmonics)
    }

    pub const fn angular_momentum(&self) -> f64 {
        self.angular_momentum
    }

    /// The energy per unit mass, `v²/2 + ln R`, of the launch.
    pub const fn energy(&self) -> f64 {
        self.energy
    }

    /// `Ω_R` and `Ω_φ`, in radians per unit of time.
    pub const fn frequencies(&self) -> [f64; 2] {
        [self.radial_frequency, self.azimuthal_frequency]
    }

    pub const fn residual(&self) -> Residual {
        self.residual
    }

    pub const fn harmonics(&self) -> Harmonics {
        Harmonics {
            radius: self.radius.len() - 1,
            radial_angle: self.radial_angle.len(),
            azimuth: self.azimuth.len(),
        }
    }

    /// The angles that the torus advances in one tick of `tick` units of time.
    pub fn rates(&self, tick: f64) -> Angles {
        Angles {
            radial: BinaryAngle::from_radians(self.radial_frequency * tick),
            azimuthal: BinaryAngle::from_radians(self.azimuthal_frequency * tick),
        }
    }

    /// The position and the velocity at `angles`.
    pub fn evaluate(&self, angles: Angles) -> PhaseSpacePoint {
        self.evaluate_radians(angles.radial.radians(), angles.azimuthal.radians())
    }

    /// The velocity comes from the series, v = Σᵢ Ωᵢ ∂x/∂θᵢ (ADR 0037), so that the state stays
    /// on its torus: with `dθ_R/du` from the series of the radial angle,
    /// `v_R = Ω_R (dR/du) / (dθ_R/du)` and `dφ/dt = Ω_φ + Ω_R (dφ/du) / (dθ_R/du)`.
    fn evaluate_radians(&self, radial_angle: f64, azimuthal_angle: f64) -> PhaseSpacePoint {
        let u = self.anomaly(radial_angle);
        let (radius, radius_slope) = cosine_series(&self.radius, u);
        let (_, shift_slope) = sine_series(&self.radial_angle, u);
        let (twist, twist_slope) = sine_series(&self.azimuth, u);
        let radial_angle_slope = 1.0 + shift_slope;
        let radial_velocity = self.radial_frequency * radius_slope / radial_angle_slope;
        let tangential_velocity = radius
            * (self.azimuthal_frequency + self.radial_frequency * twist_slope / radial_angle_slope);
        let (sin, cos) = (azimuthal_angle + twist).sin_cos();
        PhaseSpacePoint {
            position: [radius * cos, radius * sin],
            velocity: [
                radial_velocity * cos - tangential_velocity * sin,
                radial_velocity * sin + tangential_velocity * cos,
            ],
        }
    }

    /// The radial anomaly u at which `θ_R(u)` equals `radial_angle`, as Kepler's equation is
    /// solved. `θ_R(u) − u` stays within the sum of the |bₖ|, which brackets the root; a step of
    /// Newton that leaves the bracket falls back to bisection, as `rtsafe` does: Press et al.,
    /// Numerical Recipes, third edition, section 9.4.
    fn anomaly(&self, radial_angle: f64) -> f64 {
        let reach: f64 = self.radial_angle.iter().map(|b| b.abs()).sum();
        let (mut low, mut high) = (radial_angle - reach, radial_angle + reach);
        let mut u = radial_angle;
        for _ in 0..MOST_ITERATIONS {
            let (shift, shift_slope) = sine_series(&self.radial_angle, u);
            let gap = u + shift - radial_angle;
            if gap < 0.0 {
                low = u;
            } else {
                high = u;
            }
            let newton = u - gap / (1.0 + shift_slope);
            let next = if (low..=high).contains(&newton) {
                newton
            } else {
                f64::midpoint(low, high)
            };
            if (next - u).abs() <= ANOMALY_TOLERANCE {
                return next;
            }
            u = next;
        }
        u
    }

    /// The largest gaps between the torus at the angles of each sample and the sample.
    fn residual_against(&self, period: &[State], mean_radius: f64) -> Residual {
        period.iter().fold(
            Residual {
                position: 0.0,
                velocity: 0.0,
            },
            |largest, state| {
                let (radius, azimuth, time) = (state[0], state[2], state[3]);
                let torus = self.evaluate_radians(
                    self.radial_frequency * time,
                    self.azimuthal_frequency * time,
                );
                let (sin, cos) = azimuth.sin_cos();
                let tangential_velocity = self.angular_momentum / radius;
                let position = [radius * cos, radius * sin];
                let velocity = [
                    state[1] * cos - tangential_velocity * sin,
                    state[1] * sin + tangential_velocity * cos,
                ];
                Residual {
                    position: largest
                        .position
                        .max(distance(torus.position, position) / mean_radius),
                    velocity: largest.velocity.max(distance(torus.velocity, velocity)),
                }
            },
        )
    }
}

/// The equations of a planar orbit in the time of Sundman, `dt = R ds`, for the state R, `v_R`,
/// φ, t: `dR/ds = R v_R`, `dv_R/ds = L²/R² − 1`, `dφ/ds = L/R`, `dt/ds = R`.
#[derive(Clone, Copy)]
struct Sundman {
    angular_momentum: f64,
    /// Whether the integration stops at the first step past the next turning point.
    stop_at_turn: bool,
    /// The radial acceleration at the launch, whose sign `v_R` keeps until the turn.
    launch_acceleration: f64,
}

impl Sundman {
    fn radial_acceleration(&self, state: &State) -> f64 {
        (self.angular_momentum / state[0]).powi(2) - 1.0
    }
}

impl System<f64, State> for Sundman {
    fn system(&self, _s: f64, y: &State, dy: &mut State) {
        let radius = y[0];
        dy[0] = radius * y[1];
        dy[1] = self.radial_acceleration(y);
        dy[2] = self.angular_momentum / radius;
        dy[3] = radius;
    }

    fn solout(&mut self, _s: f64, y: &State, _dy: &State) -> bool {
        self.stop_at_turn && y[1] * self.launch_acceleration < 0.0
    }
}

/// The times and the states of the accepted steps of DOP853 from `from` to `to`, the start
/// included.
fn integrate<F: System<f64, State>>(
    system: F,
    start: State,
    from: f64,
    to: f64,
) -> Result<(Vec<f64>, Vec<State>), IntegrationError> {
    let mut solver = Dop853::new(
        system,
        from,
        to,
        to - from,
        start,
        RELATIVE_TOLERANCE,
        ABSOLUTE_TOLERANCE,
    );
    solver.set_output(OutputType::Sparse);
    solver.integrate()?;
    Ok((solver.x_out().clone(), solver.y_out().clone()))
}

/// The state at `to`, from `start` at `from`.
fn state_at<F: System<f64, State>>(
    system: F,
    start: State,
    from: f64,
    to: f64,
) -> Result<State, IntegrationError> {
    if to > from {
        let (_, states) = integrate(system, start, from, to)?;
        Ok(states.last().copied().unwrap_or(start))
    } else {
        Ok(start)
    }
}

/// The time of Sundman of the turning point after the launch: the first step at which `v_R`
/// changes sign, then Newton's method on `v_R(s) = 0`, whose derivative the equations give.
fn turning_point(angular_momentum: f64, launch: State) -> Result<f64, BuildError> {
    let mut free = Sundman {
        angular_momentum,
        stop_at_turn: false,
        launch_acceleration: 0.0,
    };
    free.launch_acceleration = free.radial_acceleration(&launch);
    let stopping = Sundman {
        stop_at_turn: true,
        ..free
    };
    let (times, states) = integrate(stopping, launch, 0.0, SUNDMAN_HORIZON)?;
    let ([.., from, _], [.., before, after]) = (times.as_slice(), states.as_slice()) else {
        return Err(BuildError::NoTurningPoint);
    };
    if after[1] * free.launch_acceleration >= 0.0 {
        return Err(BuildError::NoTurningPoint);
    }
    let mut time = from - before[1] / free.radial_acceleration(before);
    for _ in 0..MOST_ITERATIONS {
        let state = state_at(free, *before, *from, time)?;
        let next = time - state[1] / free.radial_acceleration(&state);
        // Below the tolerance of the integrator, a correction is noise.
        if (next - time).abs() <= RELATIVE_TOLERANCE * time {
            return Ok(next);
        }
        time = next;
    }
    Ok(time)
}

/// The states at the times of Sundman `turn j / HALF_PERIOD_SAMPLES`, for j from 0 to
/// `HALF_PERIOD_SAMPLES`: from the launch to the other turning point.
fn half_period(angular_momentum: f64, launch: State, turn: f64) -> Result<Vec<State>, BuildError> {
    let free = Sundman {
        angular_momentum,
        stop_at_turn: false,
        launch_acceleration: 0.0,
    };
    let mut samples = vec![launch];
    for j in 1..=HALF_PERIOD_SAMPLES {
        let from = turn * (j - 1) as f64 / HALF_PERIOD_SAMPLES as f64;
        let to = turn * j as f64 / HALF_PERIOD_SAMPLES as f64;
        let last = samples[j - 1];
        samples.push(state_at(free, last, from, to)?);
    }
    Ok(samples)
}

/// The radial anomaly of the sample `i`: π per half period.
fn anomaly_of_sample(i: usize) -> f64 {
    PI * i as f64 / HALF_PERIOD_SAMPLES as f64
}

/// The coefficients of the cosines and of the sines, harmonics 0 to `MOST_HARMONICS`, of the
/// trigonometric interpolation of the even samples, which are uniform in the anomaly, by a direct
/// discrete Fourier transform: Press et al., Numerical Recipes, third edition, section 12.1.
fn coefficients(values: &[f64], anomalies: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let fitted = values.len() / 2;
    let mut cosines = vec![0.0; MOST_HARMONICS + 1];
    let mut sines = vec![0.0; MOST_HARMONICS + 1];
    for (value, u) in values.iter().zip(anomalies).step_by(2) {
        cosines[0] += value;
        for ((_, sin_k, cos_k), (cosine, sine)) in
            harmonics(*u).zip(cosines[1..].iter_mut().zip(&mut sines[1..]))
        {
            *cosine += value * cos_k;
            *sine += value * sin_k;
        }
    }
    let scale = 2.0 / fitted as f64;
    cosines[0] /= fitted as f64;
    for coefficient in cosines[1..].iter_mut().chain(&mut sines) {
        *coefficient *= scale;
    }
    (cosines, sines)
}

/// The values of a function of the radial anomaly at the samples, and its derivatives there,
/// which the equations of the orbit give.
struct Samples {
    values: Vec<f64>,
    slopes: Vec<f64>,
}

impl Samples {
    fn new(period: &[State], function: impl Fn(&State, f64) -> (f64, f64)) -> Self {
        let (values, slopes) = period
            .iter()
            .enumerate()
            .map(|(i, state)| function(state, anomaly_of_sample(i)))
            .unzip();
        Self { values, slopes }
    }
}

/// The fewest leading `coefficients` whose `series` stays within `tolerance` of every sample, in
/// its value and in its derivative, from which the velocity comes.
fn cut(
    coefficients: &[f64],
    samples: &Samples,
    anomalies: &[f64],
    tolerance: f64,
    series: fn(&[f64], f64) -> (f64, f64),
) -> Result<Vec<f64>, BuildError> {
    (1..=coefficients.len())
        .map(|count| &coefficients[..count])
        .find(|kept| {
            samples
                .values
                .iter()
                .zip(&samples.slopes)
                .zip(anomalies)
                .all(|((value, slope), u)| {
                    let (kept_value, kept_slope) = series(kept, *u);
                    (kept_value - value).abs() <= tolerance
                        && (kept_slope - slope).abs() <= tolerance
                })
        })
        .map(<[f64]>::to_vec)
        .ok_or(BuildError::TooManyHarmonics)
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

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    /// The eccentricities `(R_a − R_p)/(R_a + R_p)` of the measurement of the logbook.
    const ECCENTRICITIES: [f64; 7] = [0.05, 0.10, 0.20, 0.30, 0.50, 0.70, 0.90];
    /// The smaller tolerance of the logbook, in units of the mean radius, or radians.
    const TOLERANCE: f64 = 1e-7;
    /// TOLERANCE-PHASE, documentation/reference/specification/gravity.md.
    const TOLERANCE_PHASE: f64 = 1.0;
    /// TOLERANCE-ENERGY, documentation/reference/specification/gravity.md.
    const TOLERANCE_ENERGY: f64 = 1e-5;
    const PERIODS: u64 = 100;
    const TICKS_PER_PERIOD: u64 = 1 << 20;
    /// The nearest tick to an eighth of the golden ratio less one, of a radial period: by the
    /// three-gap theorem, the comparisons then spread evenly over the radial phase, about 1,300
    /// of them over 100 periods: <https://en.wikipedia.org/wiki/Three-gap_theorem>.
    const TICKS_PER_COMPARISON: u64 = 81_007;
    /// The radial angles at which the energy of the states is checked, uniform over a turn from
    /// the launch, here the pericentre.
    const RADIAL_ANGLES: u32 = 1 << 14;

    /// The potential in Cartesian coordinates, for the state x, y, `v_x`, `v_y`: the reference
    /// shares no equation with the polar form that builds the torus.
    struct Cartesian;

    impl System<f64, State> for Cartesian {
        fn system(&self, _t: f64, y: &State, dy: &mut State) {
            let squared_radius = y[0].mul_add(y[0], y[1] * y[1]);
            dy[0] = y[2];
            dy[1] = y[3];
            dy[2] = -y[0] / squared_radius;
            dy[3] = -y[1] / squared_radius;
        }
    }

    /// The torus launched at the pericentre of the orbit whose turning radii are 1 ∓ e, so of
    /// mean radius 1, as in the logbook: the two turning radii share one energy.
    fn torus_of_eccentricity(e: f64) -> Torus {
        let (pericentre, apocentre) = (1.0 - e, 1.0 + e);
        let squared =
            2.0 * (apocentre / pericentre).ln() / (pericentre.powi(-2) - apocentre.powi(-2));
        Torus::build(pericentre, squared.sqrt(), TOLERANCE).unwrap()
    }

    fn energy(point: PhaseSpacePoint) -> f64 {
        let [x, y] = point.position;
        let [v_x, v_y] = point.velocity;
        0.5 * v_x.mul_add(v_x, v_y * v_y) + x.hypot(y).ln()
    }

    /// The relative gap between the energy of a state of the torus and the energy of its launch,
    /// with the zero of the potential at the mean radius.
    fn energy_gap(torus: &Torus, point: PhaseSpacePoint) -> f64 {
        ((energy(point) - torus.energy()) / torus.energy()).abs()
    }

    /// The phase is the gap between the two positions over the radius of the reference, in
    /// degrees: the angle that the gap spans from the centre. It bounds the gap in azimuth and
    /// counts a gap in radius as an angle too. Near the pericentre it is stricter than the phase
    /// along the orbit, the lag over the period times 360 degrees: the azimuth turns fastest
    /// there, so a given lag spans its largest angle. The comparisons start at the pericentre
    /// and one radian after it.
    #[test]
    fn each_torus_keeps_the_phase_and_the_energy_of_its_orbit_over_100_periods() {
        for (e, radial) in ECCENTRICITIES
            .into_iter()
            .flat_map(|e| [(e, 0.0), (e, 1.0)])
        {
            let torus = torus_of_eccentricity(e);
            let tick = TAU / torus.frequencies()[0] / TICKS_PER_PERIOD as f64;
            let rates = torus.rates(tick);
            let start = Angles {
                radial: BinaryAngle::from_radians(radial),
                azimuthal: BinaryAngle::from_radians(2.0),
            };
            let first = torus.evaluate(start);
            let mut reference = State::new(
                first.position[0],
                first.position[1],
                first.velocity[0],
                first.velocity[1],
            );
            let (mut phase, mut energy_gap) = (0.0_f64, 0.0_f64);
            let comparisons = PERIODS * TICKS_PER_PERIOD / TICKS_PER_COMPARISON + 1;
            for comparison in 1..=comparisons {
                let ticks = comparison * TICKS_PER_COMPARISON;
                reference = state_at(
                    Cartesian,
                    reference,
                    (ticks - TICKS_PER_COMPARISON) as f64 * tick,
                    ticks as f64 * tick,
                )
                .unwrap();
                let point = torus.evaluate(start.advanced(rates, ticks));
                let position = [reference[0], reference[1]];
                let gap = distance(point.position, position) / position[0].hypot(position[1]);
                phase = phase.max(gap.to_degrees());
                energy_gap = energy_gap.max(self::energy_gap(&torus, point));
            }
            let harmonics = torus.harmonics();
            let residual = torus.residual();
            println!(
                "e = {e:.2}, from {radial} radian: harmonics {}, {}, {}; residual {:.1e}, \
                 {:.1e}; phase {phase:.2e} degree; energy {energy_gap:.2e}",
                harmonics.radius,
                harmonics.radial_angle,
                harmonics.azimuth,
                residual.position,
                residual.velocity,
            );
            assert!(residual.position <= TOLERANCE && residual.velocity <= TOLERANCE);
            assert!(phase <= TOLERANCE_PHASE, "phase at e = {e}: {phase} degree");
            assert!(
                energy_gap <= TOLERANCE_ENERGY,
                "energy at e = {e}: {energy_gap}"
            );
        }
    }

    /// The energy of the states of each torus at radial angles uniform over a turn, the
    /// pericentre included, where the speed and the gap of a velocity weigh the most.
    #[test]
    fn the_states_of_each_torus_keep_its_energy_at_every_radial_angle() {
        for e in ECCENTRICITIES {
            let torus = torus_of_eccentricity(e);
            let (gap, worst) = (0..RADIAL_ANGLES)
                .map(|j| {
                    let radial = TAU * f64::from(j) / f64::from(RADIAL_ANGLES);
                    let angles = Angles {
                        radial: BinaryAngle::from_radians(radial),
                        azimuthal: BinaryAngle::default(),
                    };
                    (energy_gap(&torus, torus.evaluate(angles)), radial)
                })
                .fold(
                    (0.0, 0.0),
                    |largest, each| {
                        if each.0 > largest.0 { each } else { largest }
                    },
                );
            println!("e = {e:.2}: energy {gap:.2e} at the radial angle {worst:.4}");
            assert!(
                gap <= TOLERANCE_ENERGY,
                "energy at e = {e}: {gap} at the radial angle {worst}"
            );
        }
    }

    /// Launched at its apocentre, the same orbit gives the same frequencies, and its radial angle
    /// π falls at the pericentre.
    #[test]
    fn a_launch_at_either_turning_point_gives_the_same_torus() {
        let e = 0.5;
        let from_pericentre = torus_of_eccentricity(e);
        let from_apocentre =
            Torus::build(1.0 + e, from_pericentre.angular_momentum(), TOLERANCE).unwrap();
        for (one, other) in from_pericentre
            .frequencies()
            .into_iter()
            .zip(from_apocentre.frequencies())
        {
            assert!((one / other - 1.0).abs() < 1e-10, "{one} against {other}");
        }
        let half_turn = Angles {
            radial: BinaryAngle::from_radians(PI),
            azimuthal: BinaryAngle::default(),
        };
        let [x, y] = from_apocentre.evaluate(half_turn).position;
        assert!((x.hypot(y) - (1.0 - e)).abs() < TOLERANCE);
    }

    #[test]
    fn a_circular_orbit_has_no_torus_of_this_form() {
        assert!(matches!(
            Torus::build(1.0, 1.0, TOLERANCE),
            Err(BuildError::NoTurningPoint)
        ));
    }

    #[test]
    fn binary_angles_wrap_exactly() {
        let last = BinaryAngle { units: u64::MAX };
        assert_eq!(last.advanced(BinaryAngle { units: 2 }, 1).units, 1);
        assert_eq!(
            BinaryAngle::from_radians(-PI / 2.0),
            BinaryAngle::from_radians(3.0 * PI / 2.0)
        );
    }

    /// Run in release, alone: `cargo test --release -p simulation-domain -- --ignored
    /// --nocapture`. Each evaluation advances the angles by an irrational share of a period, so
    /// that the evaluations spread over the torus.
    #[test]
    #[ignore = "a measurement, to run in release"]
    fn time_of_one_evaluation() {
        const EVALUATIONS: u32 = 10_000_000;
        // The golden ratio less one.
        let share = f64::midpoint(5.0_f64.sqrt(), -1.0);
        for e in ECCENTRICITIES {
            let torus = torus_of_eccentricity(e);
            let rates = torus.rates(share * TAU / torus.frequencies()[0]);
            let mut angles = Angles::default();
            let mut sum = 0.0;
            let start = Instant::now();
            for _ in 0..EVALUATIONS {
                angles = angles.advanced(rates, 1);
                sum += black_box(torus.evaluate(black_box(angles))).position[0];
            }
            let elapsed = start.elapsed();
            println!(
                "e = {e:.2}: {:.1} ns per evaluation ({sum:.3})",
                elapsed.as_secs_f64() * 1e9 / f64::from(EVALUATIONS)
            );
        }
    }
}
