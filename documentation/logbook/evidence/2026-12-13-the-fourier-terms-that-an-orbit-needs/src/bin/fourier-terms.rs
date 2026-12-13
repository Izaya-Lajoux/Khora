//! How many Fourier terms represent an orbit on its torus, by eccentricity?
//!
//! Planar orbits in the logarithmic potential Φ = v₀² ln R (flat rotation curve), v₀ = 1,
//! mean radius 1. For each eccentricity e = (R_a − R_p)/(R_a + R_p):
//! - series in the radial angle θ_r: R(θ_r) and φ − Ω_φ t;
//! - series after the change of time of Sundman (dt = R du), the eccentric anomaly of Kepler
//!   generalised, here the radial anomaly: R(u), t(u) − T u / 2π, φ(u) − Ω_φ t(u).
//!
//! The smallest number of terms for which the largest gap falls below the tolerance
//! (in units of the mean radius, and in radians for the angles).

use ode_solvers::{Dop853, OutputType, System, Vector4};
use realfft::RealFftPlanner;
use realfft::num_complex::Complex;
use std::f64::consts::TAU;

const SAMPLES: usize = 8192;
const TOLERANCES: [f64; 2] = [1e-4, 1e-7];
const RELATIVE_TOLERANCE: f64 = 1e-13;
const ABSOLUTE_TOLERANCE: f64 = 1e-15;

type State = Vector4<f64>;

/// y = (R, v_R, φ, u), with du/dt = 1/R, the time of Sundman.
struct Orbit {
    angular_momentum: f64,
    stop_at_apocentre: bool,
}

impl System<f64, State> for Orbit {
    fn system(&self, _t: f64, y: &State, dy: &mut State) {
        let (r, radial_velocity) = (y[0], y[1]);
        let l = self.angular_momentum;
        dy[0] = radial_velocity;
        dy[1] = l * l / r.powi(3) - 1.0 / r;
        dy[2] = l / (r * r);
        dy[3] = 1.0 / r;
    }

    fn solout(&mut self, _t: f64, y: &State, _dy: &State) -> bool {
        self.stop_at_apocentre && y[1] < 0.0
    }
}

/// The states of every accepted step from `t0` to `t1`, or up to the apocentre.
fn steps(
    angular_momentum: f64,
    t0: f64,
    t1: f64,
    y0: State,
    stop_at_apocentre: bool,
) -> (Vec<f64>, Vec<State>) {
    let orbit = Orbit {
        angular_momentum,
        stop_at_apocentre,
    };
    let mut solver = Dop853::from_param(
        orbit,
        t0,
        t1,
        0.0,
        y0,
        RELATIVE_TOLERANCE,
        ABSOLUTE_TOLERANCE,
        // The default settings of the method, as the constructor `new` sets them.
        0.9,
        0.0,
        0.333,
        6.0,
        t1 - t0,
        0.0,
        100_000,
        1000,
        OutputType::Sparse,
    );
    solver.integrate().unwrap();
    (solver.x_out().clone(), solver.y_out().clone())
}

/// The time of the apocentre, where v_R falls to 0, by bisection from the last step before it.
fn apocentre(angular_momentum: f64, y0: State) -> f64 {
    let (times, states) = steps(angular_momentum, 0.0, 1e3, y0, true);
    let n = times.len();
    let (start, state) = (times[n - 2], states[n - 2]);
    let (mut low, mut high) = (start, times[n - 1]);
    for _ in 0..200 {
        let middle = f64::midpoint(low, high);
        if middle <= low || middle >= high {
            break;
        }
        let (_, ahead) = steps(angular_momentum, start, middle, state, false);
        if ahead.last().unwrap()[1] < 0.0 {
            high = middle
        } else {
            low = middle
        }
    }
    f64::midpoint(low, high)
}

/// Uniform samples in t over one full period, the second half by symmetry.
fn full_period(e: f64, count: usize) -> (Vec<f64>, Vec<[f64; 4]>, f64, State) {
    let (pericentre, apocentre_radius) = (1.0 - e, 1.0 + e);
    let squared = 2.0 * (apocentre_radius.ln() - pericentre.ln())
        / (1.0 / pericentre.powi(2) - 1.0 / apocentre_radius.powi(2));
    let angular_momentum = squared.sqrt();
    let y0 = State::new(pericentre, 0.0, 0.0, 0.0);
    let half = apocentre(angular_momentum, y0);
    let step = 2.0 * half / count as f64;
    let mut solver = Dop853::new(
        Orbit {
            angular_momentum,
            stop_at_apocentre: false,
        },
        0.0,
        half,
        step,
        y0,
        RELATIVE_TOLERANCE,
        ABSOLUTE_TOLERANCE,
    );
    solver.integrate().unwrap();
    let first: Vec<State> = solver.y_out().clone();
    // The dense output gives t = 0, step, …, half: count / 2 + 1 states.
    assert_eq!(first.len(), count / 2 + 1, "dense output at e = {e}");
    let end = *first.last().unwrap();
    let times: Vec<f64> = (0..count).map(|i| i as f64 * step).collect();
    let states = (0..count)
        .map(|i| {
            if i <= count / 2 {
                let y = first[i];
                [y[0], y[1], y[2], y[3]]
            } else {
                let mirror = first[count - i];
                [
                    mirror[0],
                    -mirror[1],
                    2.0 * end[2] - mirror[2],
                    2.0 * end[3] - mirror[3],
                ]
            }
        })
        .collect();
    (times, states, half, end)
}

/// The smallest N for which the series cut to N harmonics stays within `tolerance`.
fn terms_needed(values: &[f64], tolerance: f64) -> Option<usize> {
    let mut planner = RealFftPlanner::<f64>::new();
    let forward = planner.plan_fft_forward(values.len());
    let inverse = planner.plan_fft_inverse(values.len());
    let mut input = values.to_vec();
    let mut spectrum = forward.make_output_vec();
    forward.process(&mut input, &mut spectrum).unwrap();
    let scale = 1.0 / values.len() as f64;
    for n in 1..spectrum.len() {
        let mut kept = spectrum.clone();
        kept[n + 1..].fill(Complex::new(0.0, 0.0));
        // numpy.fft.irfft ignores the imaginary parts of the first and the last terms.
        kept[0].im = 0.0;
        let last = kept.len() - 1;
        kept[last].im = 0.0;
        let mut series = inverse.make_output_vec();
        inverse.process(&mut kept, &mut series).unwrap();
        let gap = series
            .iter()
            .zip(values)
            .map(|(s, v)| (s * scale - v).abs())
            .fold(0.0, f64::max);
        if gap < tolerance {
            return Some(n);
        }
    }
    None
}

/// y(x) resampled on a uniform grid of x, with x increasing and periodic: numpy.interp.
fn resample_uniform(x: &[f64], y: &[f64], count: usize) -> Vec<f64> {
    let mut xp = x.to_vec();
    xp.push(x[0] + TAU);
    let mut fp = y.to_vec();
    fp.push(y[0]);
    let spacing = TAU / count as f64;
    (0..count)
        .map(|i| {
            let point = x[0] + i as f64 * spacing;
            let j = xp
                .partition_point(|value| *value <= point)
                .saturating_sub(1)
                .min(xp.len() - 2);
            if point >= xp[xp.len() - 1] {
                return fp[fp.len() - 1];
            }
            let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
            slope * (point - xp[j]) + fp[j]
        })
        .collect()
}

fn cell(terms: Option<usize>) -> String {
    terms.map_or_else(|| "None".to_string(), |n| n.to_string())
}

fn main() {
    println!(
        "{:>5} | {:>22} | {:>30}",
        "e", "series in θ_r: R, φ", "Sundman: R(u), t(u), φ(u)"
    );
    for e in [0.05, 0.1, 0.2, 0.3, 0.5, 0.7, 0.9] {
        let (t, y, half, end) = full_period(e, SAMPLES * 8);
        let period = 2.0 * half;
        let precession_rate = 2.0 * end[2] / period;
        let u_total = 2.0 * end[3];
        let theta: Vec<f64> = t.iter().map(|time| TAU * time / period).collect();
        let u: Vec<f64> = y.iter().map(|state| TAU * state[3] / u_total).collect();
        let radius: Vec<f64> = y.iter().map(|state| state[0]).collect();
        let azimuth: Vec<f64> = y
            .iter()
            .zip(&t)
            .map(|(state, time)| state[2] - precession_rate * time)
            .collect();
        let time_in_u: Vec<f64> = theta.iter().zip(&u).map(|(a, b)| a - b).collect();
        let mut direct = Vec::new();
        let mut sundman = Vec::new();
        for tolerance in TOLERANCES {
            direct.push(format!(
                "{}, {}",
                cell(terms_needed(
                    &resample_uniform(&theta, &radius, SAMPLES),
                    tolerance
                )),
                cell(terms_needed(
                    &resample_uniform(&theta, &azimuth, SAMPLES),
                    tolerance
                )),
            ));
            sundman.push(format!(
                "{}, {}, {}",
                cell(terms_needed(
                    &resample_uniform(&u, &radius, SAMPLES),
                    tolerance
                )),
                cell(terms_needed(
                    &resample_uniform(&u, &time_in_u, SAMPLES),
                    tolerance
                )),
                cell(terms_needed(
                    &resample_uniform(&u, &azimuth, SAMPLES),
                    tolerance
                )),
            ));
        }
        println!(
            "{e:5.2} | {:>22} | {:>30}",
            direct.join(" ; "),
            sundman.join(" ; ")
        );
    }
    println!("Tolerances, in each cell: 1e-4 ; 1e-7 (mean radius, or radian).");
    println!("{SAMPLES} points per series; DOP853, relative tolerance 1e-13");
}
