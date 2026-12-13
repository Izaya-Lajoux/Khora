//! Two computations that the measurement of the velocities in binary32 relies on.
//!
//! 1. The step of position of a frame whose 64-bit key holds 21 levels per axis and whose offset
//!    is a binary32 (ADR 0030), and the distance below which the relative error of the pull,
//!    about 2 δ / r, exceeds TOLERANCE-AGGREGATE (10⁻⁶).
//! 2. The spread expected from the test of stagnation: 10⁶ additions of 10⁻⁴ m/s
//!    to 30 000 m/s in binary32 with stochastic rounding.

use std::f64::consts::PI;

const ASTRONOMICAL_UNIT: f64 = 149_597_870_700.0; // IAU 2012 B2, m
const PARSEC: f64 = 648_000.0 / PI * ASTRONOMICAL_UNIT; // IAU 2015 B2, m

fn main() {
    println!("# 1. Step of position by the edge of the root of the frame");
    for (label, root) in [
        ("stellar system, 2⁴⁵ m", 2.0_f64.powi(45)),
        ("galaxy, 10²¹ m", 1e21),
        ("galaxy, 2⁷⁰ m", 2.0_f64.powi(70)),
    ] {
        let edge = root / 2.0_f64.powi(21);
        let step = edge * 2.0_f64.powi(-24);
        let threshold = 2.0 * step / 1e-6;
        println!(
            "{label}: finest edge {edge:.3e} m, step {step:.3e} m, \
             relative error at 1 pc {:.2e}, sharing distance {threshold:.3e} m = {:.0} au",
            2.0 * step / PARSEC,
            threshold / ASTRONOMICAL_UNIT
        );
    }

    println!();
    println!("# 2. Stagnation");
    let speed = 30_000.0_f32;
    let ulp = f64::from(speed.next_up() - speed);
    let probability = 1e-4 / ulp;
    let additions = 1_000_000.0;
    let mean = additions * probability * ulp;
    let deviation = (additions * probability * (1.0 - probability)).sqrt() * ulp;
    println!(
        "binary32 step at 30 000 m/s: {ulp:.6e} m/s; probability of rounding up: {probability:.5}"
    );
    println!(
        "expected change: {mean:.3} m/s; standard deviation: {deviation:.3} m/s; \
         five standard deviations: [{:.2}, {:.2}] m/s",
        mean - 5.0 * deviation,
        mean + 5.0 * deviation
    );
}
