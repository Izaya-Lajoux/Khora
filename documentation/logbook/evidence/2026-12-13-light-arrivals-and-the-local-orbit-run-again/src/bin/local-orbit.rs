//! The advance of the periapsis of a test mass around a fixed mass with no spin, by RK4 over six
//! radial turns, against the analytic precession of the first post-Newtonian order,
//! 6π GM / (c² a (1 − e²)) per turn.
//!
//! Units: GM = a = 1, e = 0.3, c = 500; three densities of steps; the angles are in radians per
//! radial turn. The gaps include the error of integration, the location of the periapsis and the
//! terms of order above the analytic reference. The program writes CSV to the standard output,
//! each number in the shortest form that reads back the same, as Python's `repr` writes it.

use std::f64::consts::{PI, TAU};

type State = [f64; 4];

/// Test mass in harmonic coordinates around a fixed source with no spin, GM = a = 1:
/// the reduced first post-Newtonian acceleration, in its form in position and velocity.
fn derivatives(state: State, inverse_c_squared: f64) -> State {
    let [x, y, vx, vy] = state;
    let r = python_hypot(x, y);
    let scale = 1.0 / r.powf(3.0);
    let radial = -1.0 + inverse_c_squared * (4.0 / r - vx * vx - vy * vy);
    let tangent = 4.0 * inverse_c_squared * (x * vx + y * vy);
    [
        vx,
        vy,
        scale * (radial * x + tangent * vx),
        scale * (radial * y + tangent * vy),
    ]
}

/// The `math.hypot` of Python for two finite coordinates, whose result can differ from that of
/// the C library in the last bit: a sum of squares in double length, then one differential
/// correction of the square root, as `vector_norm` in CPython does:
/// https://github.com/python/cpython/blob/v3.13.0/Modules/mathmodule.c
fn python_hypot(x: f64, y: f64) -> f64 {
    // A product in double length, exact by the fused multiply-add.
    let product = |a: f64, b: f64| {
        let high = a * b;
        (high, a.mul_add(b, -high))
    };
    // A sum in double length, exact when |a| ≥ |b|.
    let fast_sum = |a: f64, b: f64| {
        let high = a + b;
        (high, (a - high) + b)
    };
    let coordinates = [x.abs(), y.abs()];
    let largest = coordinates[0].max(coordinates[1]);
    if largest == 0.0 {
        return 0.0;
    }
    // frexp: largest = m 2^e with m in [0.5, 1), for a normal number.
    let exponent = i32::try_from((largest.to_bits() >> 52) & 0x7ff).unwrap() - 1022;
    let scale = 2.0_f64.powi(-exponent);
    let (mut sum, mut fraction1, mut fraction2) = (1.0, 0.0, 0.0);
    for coordinate in coordinates {
        let scaled = coordinate * scale;
        let (square, square_low) = product(scaled, scaled);
        let (high, low) = fast_sum(sum, square);
        sum = high;
        fraction1 += square_low;
        fraction2 += low;
    }
    let mut h = (sum - 1.0 + (fraction1 + fraction2)).sqrt();
    let (square, square_low) = product(-h, h);
    let (high, low) = fast_sum(sum, square);
    sum = high;
    fraction1 += square_low;
    fraction2 += low;
    let remainder = sum - 1.0 + (fraction1 + fraction2);
    h += remainder / (2.0 * h);
    h / scale
}

fn shifted(state: State, derivative: State, h: f64) -> State {
    std::array::from_fn(|i| state[i] + h * derivative[i])
}

fn runge_kutta_4(state: State, h: f64, inverse_c_squared: f64) -> State {
    let k1 = derivatives(state, inverse_c_squared);
    let k2 = derivatives(shifted(state, k1, h / 2.0), inverse_c_squared);
    let k3 = derivatives(shifted(state, k2, h / 2.0), inverse_c_squared);
    let k4 = derivatives(shifted(state, k3, h), inverse_c_squared);
    std::array::from_fn(|i| state[i] + h * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0)
}

/// Mean advance of the periapsis per radial turn, over six turns.
fn periapsis_advance(inverse_c_squared: f64, steps: u32) -> f64 {
    let e: f64 = 0.3;
    let mut state = [1.0 - e, 0.0, 0.0, ((1.0 + e) / (1.0 - e)).sqrt()];
    let h = TAU / f64::from(steps);
    let mut angles = vec![0.0];
    while angles.len() < 7 {
        let [x, y, vx, vy] = state;
        let old_radial = x * vx + y * vy;
        state = runge_kutta_4(state, h, inverse_c_squared);
        let [u, v, vu, vv] = state;
        let radial = u * vu + v * vv;
        // The radial velocity changes sign at the periapsis: interpolate within the step.
        if old_radial < 0.0 && 0.0 <= radial {
            let fraction = -old_radial / (radial - old_radial);
            angles.push((y + fraction * (v - y)).atan2(x + fraction * (u - x)));
        }
    }
    (angles[angles.len() - 1] - angles[0]) / (angles.len() - 1) as f64
}

/// A binary64 as Python's `repr` writes it: the shortest digits that read back the same,
/// positional from 10⁻⁴ up to 10¹⁶, else scientific with an exponent of at least two digits.
/// https://docs.python.org/3/library/functions.html#repr
fn python_representation(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        }
        .to_string();
    }
    let scientific = format!("{value:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let (sign, mantissa) = mantissa
        .strip_prefix('-')
        .map_or(("", mantissa), |m| ("-", m));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    if (-4..16).contains(&exponent) {
        let point = exponent + 1;
        let body = if point <= 0 {
            format!("0.{}{digits}", "0".repeat(point.unsigned_abs() as usize))
        } else if point as usize >= digits.len() {
            format!("{digits}{}.0", "0".repeat(point as usize - digits.len()))
        } else {
            format!(
                "{}.{}",
                &digits[..point as usize],
                &digits[point as usize..]
            )
        };
        format!("{sign}{body}")
    } else {
        let (first, rest) = digits.split_at(1);
        let fraction = if rest.is_empty() {
            String::new()
        } else {
            format!(".{rest}")
        };
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        format!(
            "{sign}{first}{fraction}e{exponent_sign}{:02}",
            exponent.unsigned_abs()
        )
    }
}

fn main() {
    let speed_of_light = 500.0;
    println!(
        "model,steps_per_newtonian_period,prediction_rad_per_turn,measured_rad_per_turn,gap_rad_per_turn"
    );
    for (model, inverse_c_squared) in [
        ("Newton", 0.0),
        (
            "post-newtonian-test-mass",
            1.0 / (speed_of_light * speed_of_light),
        ),
    ] {
        let prediction = 6.0 * PI * inverse_c_squared / (1.0 - 0.3_f64.powi(2));
        for steps in [1024, 2048, 4096] {
            let measured = periapsis_advance(inverse_c_squared, steps);
            assert!((measured - prediction).abs() < prediction * 0.002 + 2e-8);
            println!(
                "{model},{steps},{},{},{}",
                python_representation(prediction),
                python_representation(measured),
                python_representation(measured - prediction)
            );
        }
    }
}
