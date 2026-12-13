//! M1 and M2: the state in binary32 with stochastic rounding, against the binary64 reference.
//!
//! M1. Two bodies (the Sun and a planet, GM of the IAU), a = 1 au, a fixed step of 3 600 s,
//! velocity Verlet. Four variants of the same computation:
//!   reference: positions and velocities in binary64;
//!   rn       : position = integer cell key + binary32 offset
//!              (edge 2²⁴ m, CELL-1 to CELL-4), velocity in binary32,
//!              rounding to nearest;
//!   sr       : the same state, stochastic rounding with a draw per key
//!              (body, step, component), ROUNDING-1 to ROUNDING-3;
//!   sr-v64   : binary32 offsets with stochastic rounding, velocities in binary64
//!              (the fallback that ADR 0031 provides).
//! The accelerations and the sums are in binary64 (ROUNDING-3);
//! the differences of positions start from the integer keys (CELL-2).
//! Observables, at the same date as the reference: relative error of the energy,
//! phase of the relative orbit (degrees) and gap of position (m).
//!
//! M1 bis. Stagnation: a velocity of 30 km/s receives 10⁶ times 10⁻⁴ m/s.
//!
//! M2. Cost per update of an array of 2²⁰ binary32 velocities:
//! rounding to nearest against stochastic rounding in software.

use std::f64::consts::PI;
use std::time::Instant;

const GM_SUN: f64 = 1.327_124_4e20;
const GM_EARTH: f64 = 3.986_004e14;
const AU: f64 = 149_597_870_700.0;
const EDGE: f64 = 16_777_216.0; // 2²⁴ m, CELL-3

/// Counter-based hash (the mixer of SplitMix64): one draw per key, with no state.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn draw(seed: u64, body: u64, step: u64, slot: u64) -> u64 {
    mix(seed ^ mix(body ^ mix(step ^ mix(slot))))
}

/// Stochastic rounding of a binary64 to binary32: the magnitude receives
/// 29 random bits below its last binary32 bit, then it is truncated.
/// Unbiased: it rounds up with the probability of the remainder.
fn round_stochastic(x: f64, random: u64) -> f32 {
    if x == 0.0 || !x.is_finite() || x.abs() < 1.0e-37 {
        return x as f32;
    }
    let bits = x.to_bits();
    let sign = bits & (1u64 << 63);
    let magnitude = bits & !(1u64 << 63);
    let mask = (1u64 << 29) - 1;
    let rounded = (magnitude + (random & mask)) & !mask;
    f64::from_bits(sign | rounded) as f32
}

#[derive(Clone, Copy, PartialEq)]
enum Rounding {
    Nearest,
    Stochastic,
}

#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Reference,
    Rn,
    Sr,
    SrVelocity64,
}

/// State of a body. The reference keeps `x64` and `v64`; the other variants
/// keep `key` and `offset`, and `v32` or `v64` by variant.
#[derive(Clone)]
struct Body {
    gm: f64,
    x64: [f64; 3],
    key: [i64; 3],
    offset: [f32; 3],
    v64: [f64; 3],
    v32: [f32; 3],
}

struct Run {
    variant: Variant,
    seed: u64,
    dt: f64,
    bodies: Vec<Body>,
    step: u64,
}

impl Run {
    fn new(variant: Variant, seed: u64, e: f64, dt: f64) -> Run {
        let mu = GM_SUN + GM_EARTH;
        let rp = AU * (1.0 - e);
        let vp = (mu * (1.0 + e) / rp).sqrt();
        let (f1, f2) = (GM_EARTH / mu, GM_SUN / mu);
        let init = [
            ([-f1 * rp, 0.0, 0.0], [0.0, -f1 * vp, 0.0], GM_SUN),
            ([f2 * rp, 0.0, 0.0], [0.0, f2 * vp, 0.0], GM_EARTH),
        ];
        let mut bodies = Vec::new();
        for (x, v, gm) in init {
            let mut key = [0i64; 3];
            let mut offset = [0f32; 3];
            for k in 0..3 {
                let cells = x[k] / EDGE;
                key[k] = cells.floor() as i64;
                offset[k] = (cells - cells.floor()) as f32;
            }
            bodies.push(Body {
                gm,
                x64: x,
                key,
                offset,
                v64: v,
                v32: [v[0] as f32, v[1] as f32, v[2] as f32],
            });
        }
        Run {
            variant,
            seed,
            dt,
            bodies,
            step: 0,
        }
    }

    fn rounding(&self) -> Rounding {
        if self.variant == Variant::Rn {
            Rounding::Nearest
        } else {
            Rounding::Stochastic
        }
    }

    fn round(&self, x: f64, body: usize, slot: u64) -> f32 {
        match self.rounding() {
            Rounding::Nearest => x as f32,
            Rounding::Stochastic => {
                round_stochastic(x, draw(self.seed, body as u64, self.step, slot))
            }
        }
    }

    fn velocity(&self, i: usize) -> [f64; 3] {
        let b = &self.bodies[i];
        match self.variant {
            Variant::Reference | Variant::SrVelocity64 => b.v64,
            _ => [b.v32[0] as f64, b.v32[1] as f64, b.v32[2] as f64],
        }
    }

    /// Difference of position j − i: integer keys first (CELL-2).
    fn difference(&self, i: usize, j: usize) -> [f64; 3] {
        let (a, b) = (&self.bodies[i], &self.bodies[j]);
        if self.variant == Variant::Reference {
            return [
                b.x64[0] - a.x64[0],
                b.x64[1] - a.x64[1],
                b.x64[2] - a.x64[2],
            ];
        }
        [0, 1, 2].map(|k| {
            ((b.key[k] - a.key[k]) as f64 + (b.offset[k] as f64 - a.offset[k] as f64)) * EDGE
        })
    }

    fn accelerations(&self) -> Vec<[f64; 3]> {
        let n = self.bodies.len();
        let mut acc = vec![[0.0; 3]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let d = self.difference(i, j);
                let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let r3 = r * r * r;
                for k in 0..3 {
                    acc[i][k] += self.bodies[j].gm * d[k] / r3;
                    acc[j][k] -= self.bodies[i].gm * d[k] / r3;
                }
            }
        }
        acc
    }

    fn kick(&mut self, acc: &[[f64; 3]], slot_base: u64) {
        for i in 0..self.bodies.len() {
            for k in 0..3 {
                let dv = 0.5 * self.dt * acc[i][k];
                match self.variant {
                    Variant::Reference | Variant::SrVelocity64 => self.bodies[i].v64[k] += dv,
                    _ => {
                        let exact = self.bodies[i].v32[k] as f64 + dv;
                        let r = self.round(exact, i, slot_base + k as u64);
                        self.bodies[i].v32[k] = r;
                    }
                }
            }
        }
    }

    fn drift(&mut self) {
        for i in 0..self.bodies.len() {
            let v = self.velocity(i);
            for k in 0..3 {
                if self.variant == Variant::Reference {
                    self.bodies[i].x64[k] += self.dt * v[k];
                    continue;
                }
                let moved = self.bodies[i].offset[k] as f64 + self.dt * v[k] / EDGE;
                let whole = moved.floor();
                let fraction = moved - whole; // exact (CELL-4)
                let mut rounded = self.round(fraction, i, 10 + k as u64);
                let mut carry = whole as i64;
                if rounded >= 1.0 {
                    rounded = 0.0;
                    carry += 1;
                }
                self.bodies[i].key[k] += carry;
                self.bodies[i].offset[k] = rounded;
            }
        }
    }

    fn step(&mut self) {
        let acc = self.accelerations();
        self.kick(&acc, 0);
        self.drift();
        let acc = self.accelerations();
        self.kick(&acc, 20);
        self.step += 1;
    }

    fn energy(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..self.bodies.len() {
            let v = self.velocity(i);
            e += 0.5 * self.bodies[i].gm * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
            for j in (i + 1)..self.bodies.len() {
                let d = self.difference(i, j);
                e -= self.bodies[i].gm * self.bodies[j].gm
                    / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            }
        }
        e
    }

    /// Relative position of the second body: through the integer keys (CELL-2).
    fn relative(&self) -> [f64; 3] {
        self.difference(0, 1)
    }
}

fn angle_between(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = (b[1].atan2(b[0]) - a[1].atan2(a[0]))
        .to_degrees()
        .rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Advances the reference and a variant side by side; returns, at each orbit,
/// the relative error of the energy against the reference, the phase and the gap of position.
fn compare(
    variant: Variant,
    seed: u64,
    e: f64,
    orbits: usize,
    dt: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>, f64) {
    let mu = GM_SUN + GM_EARTH;
    let period = 2.0 * PI * (AU.powi(3) / mu).sqrt();
    let mut reference = Run::new(Variant::Reference, 0, e, dt);
    let mut run = Run::new(variant, seed, e, dt);
    let e0 = reference.energy();
    let (mut energy, mut phase, mut gap) = (vec![], vec![], vec![]);
    let mut worst_energy = 0.0f64;
    let mut next = 1;
    let total = ((orbits as f64) * period / dt).round() as u64;
    for n in 1..=total {
        reference.step();
        run.step();
        let de = ((run.energy() - reference.energy()) / e0).abs();
        worst_energy = worst_energy.max(de);
        if n == ((next as f64) * period / dt).round() as u64 {
            energy.push((run.energy() - reference.energy()) / e0);
            phase.push(angle_between(reference.relative(), run.relative()));
            gap.push(distance(reference.relative(), run.relative()));
            next += 1;
        }
    }
    (energy, phase, gap, worst_energy)
}

fn rms(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt()
}

/// Least-squares slope of log(y) against log(x).
fn slope(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let lx: Vec<f64> = x.iter().map(|v| v.ln()).collect();
    let ly: Vec<f64> = y.iter().map(|v| v.ln()).collect();
    let mx = lx.iter().sum::<f64>() / n;
    let my = ly.iter().sum::<f64>() / n;
    let sxy: f64 = lx.iter().zip(&ly).map(|(a, b)| (a - mx) * (b - my)).sum();
    let sxx: f64 = lx.iter().map(|a| (a - mx) * (a - mx)).sum();
    sxy / sxx
}

fn m1(e: f64, orbits: usize, seeds: u64) {
    println!("## e = {e}, {orbits} orbits, step of 3 600 s");
    println!(
        "variant | seeds | |ΔE/E| largest | |ΔE/E| final, root mean square | \
              |phase| final, root mean square (°) | |phase| final, worst (°) | \
              gap final, root mean square (m)"
    );
    for (name, variant, count) in [
        ("rn", Variant::Rn, 1u64),
        ("sr", Variant::Sr, seeds),
        ("sr-v64", Variant::SrVelocity64, seeds),
    ] {
        let mut finals_e = vec![];
        let mut finals_p = vec![];
        let mut finals_g = vec![];
        let mut worst = 0.0f64;
        let mut per_orbit_e = vec![vec![]; orbits];
        let mut per_orbit_p = vec![vec![]; orbits];
        for seed in 0..count {
            let (energy, phase, gap, w) = compare(variant, 137 + seed, e, orbits, 3_600.0);
            worst = worst.max(w);
            finals_e.push(*energy.last().unwrap());
            finals_p.push(*phase.last().unwrap());
            finals_g.push(*gap.last().unwrap());
            for o in 0..orbits {
                per_orbit_e[o].push(energy[o]);
                per_orbit_p[o].push(phase[o]);
            }
        }
        let worst_phase = finals_p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        println!(
            "{name} | {count} | {:.2e} | {:.2e} | {:.4} | {:.4} | {:.3e}",
            worst,
            rms(&finals_e),
            rms(&finals_p),
            worst_phase,
            rms(&finals_g)
        );
        if count > 1 {
            // Growth: root mean square over the seeds, orbit by orbit,
            // fitted on the second half (before it, the noise of oscillation dominates).
            let half = orbits / 2;
            let x: Vec<f64> = (half..orbits).map(|o| (o + 1) as f64).collect();
            let ye: Vec<f64> = (half..orbits).map(|o| rms(&per_orbit_e[o])).collect();
            let yp: Vec<f64> = (half..orbits).map(|o| rms(&per_orbit_p[o])).collect();
            println!(
                "  slope of growth: energy {:.2}, phase {:.2}",
                slope(&x, &ye),
                slope(&x, &yp)
            );
        }
    }
}

/// Final phase against Kepler (truncation and rounding together) and against the
/// binary64 reference at the same step (rounding alone), for several steps.
fn scan(e: f64, seeds: u64) {
    let mu = GM_SUN + GM_EARTH;
    let period = 2.0 * PI * (AU.powi(3) / mu).sqrt();
    println!("## Sweep of the step, e = {e}, 100 orbits, {seeds} seeds");
    println!(
        "step (h) | reference against Kepler (°) | sr against reference, \
              root mean square (°) | sr against reference, worst (°)"
    );
    for hours in [0.5f64, 1.0, 2.0, 4.0, 8.0, 24.0] {
        let dt = hours * 3_600.0;
        let mut reference = Run::new(Variant::Reference, 0, e, dt);
        let total = (100.0 * period / dt).round() as u64;
        for _ in 0..total {
            reference.step();
        }
        let t_end = total as f64 * dt;
        let kepler = kepler_position(mu, AU, e, t_end);
        let truncation = angle_between(kepler, reference.relative());
        let finals: Vec<f64> = (0..seeds)
            .map(|s| *compare(Variant::Sr, 137 + s, e, 100, dt).1.last().unwrap())
            .collect();
        let pire = finals.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        println!(
            "{hours} | {:.4} | {:.4} | {:.4}",
            truncation.abs(),
            rms(&finals),
            pire
        );
    }
}

/// Keplerian relative position at the date t, starting at periapsis on +x.
fn kepler_position(mu: f64, a: f64, e: f64, t: f64) -> [f64; 3] {
    let n = (mu / (a * a * a)).sqrt();
    let m = (n * t).rem_euclid(2.0 * PI);
    let mut ecc = m;
    for _ in 0..60 {
        ecc -= (ecc - e * ecc.sin() - m) / (1.0 - e * ecc.cos());
    }
    [
        a * (ecc.cos() - e),
        a * (1.0 - e * e).sqrt() * ecc.sin(),
        0.0,
    ]
}

/// Translation: the same system at the origin and at about 10 light-years,
/// by a whole number of cells (POSITION-4, ADR 0030).
fn translation() {
    let light_year = 299_792_458.0 * 365.25 * 86_400.0;
    let cells = (10.0 * light_year / EDGE).round() as i64;
    let shift = cells as f64 * EDGE;
    println!(
        "## Translation by {cells} cells ({:.4} ly), e = 0.6, 100 orbits, step of one hour",
        shift / light_year
    );
    let mu = GM_SUN + GM_EARTH;
    let period = 2.0 * PI * (AU.powi(3) / mu).sqrt();
    let total = (100.0 * period / 3_600.0).round() as u64;
    for (name, variant) in [
        ("reference", Variant::Reference),
        ("sr", Variant::Sr),
        ("sr-v64", Variant::SrVelocity64),
    ] {
        let mut here = Run::new(variant, 137, 0.6, 3_600.0);
        let mut there = Run::new(variant, 137, 0.6, 3_600.0);
        for body in there.bodies.iter_mut() {
            for k in 0..3 {
                body.key[k] += cells;
                body.x64[k] += shift;
            }
        }
        let mut identical = true;
        for _ in 0..total {
            here.step();
            there.step();
            let (a, b) = (here.relative(), there.relative());
            identical &= a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits());
        }
        let (a, b) = (here.relative(), there.relative());
        println!(
            "{name}: same bits at every step: {identical}; phase {:.3e}°; gap {:.3e} m",
            angle_between(a, b).abs(),
            distance(a, b)
        );
    }
}

fn stagnation() {
    println!("## Stagnation: 30 000 m/s, 10⁶ additions of 10⁻⁴ m/s (expected +100 m/s)");
    let mut rn = 30_000.0f32;
    let mut sr = 30_000.0f32;
    for n in 0..1_000_000u64 {
        rn = (rn as f64 + 1.0e-4) as f32;
        sr = round_stochastic(sr as f64 + 1.0e-4, draw(137, 0, n, 0));
    }
    println!("to nearest: {:.6} m/s; stochastic: {:.6} m/s", rn, sr);
    let ulp = 30_000.0f32.next_up() - 30_000.0f32;
    println!("binary32 step at 30 000 m/s: {:.6e} m/s", ulp);
    // Bias: mean of 10⁶ roundings of the same number.
    let x = 1.0f64 + 0.3 * f32::EPSILON as f64;
    let mean: f64 = (0..1_000_000u64)
        .map(|n| round_stochastic(x, draw(7, 0, n, 0)) as f64)
        .sum::<f64>()
        / 1.0e6;
    println!(
        "relative bias, in binary32 epsilons: {:.4}",
        (mean - x) / f32::EPSILON as f64
    );
}

fn m2() {
    println!("## M2: cost of a kick v += a Δt over 2²⁰ binary32 velocities");
    let n = 1usize << 20;
    let a: Vec<f32> = (0..n).map(|i| ((i % 97) as f32 - 48.0) * 1.0e-3).collect();
    let mut v_rn: Vec<f32> = (0..n).map(|i| 1.0 + (i % 13) as f32).collect();
    let mut v_sr = v_rn.clone();
    let repeats = 200u64;
    let dt = 0.5f32;
    // Warm-up.
    for i in 0..n {
        v_rn[i] += a[i] * dt;
    }
    let start = Instant::now();
    for _ in 0..repeats {
        for i in 0..n {
            v_rn[i] += a[i] * dt;
        }
        std::hint::black_box(&mut v_rn);
    }
    let rn_ns = start.elapsed().as_nanos() as f64 / (repeats as f64 * n as f64);
    let start = Instant::now();
    for r in 0..repeats {
        for i in 0..n {
            let exact = v_sr[i] as f64 + a[i] as f64 * dt as f64;
            v_sr[i] = round_stochastic(exact, draw(137, i as u64, r, 0));
        }
        std::hint::black_box(&mut v_sr);
    }
    let sr_ns = start.elapsed().as_nanos() as f64 / (repeats as f64 * n as f64);
    println!(
        "to nearest: {:.3} ns; stochastic: {:.3} ns; ratio {:.1}",
        rn_ns,
        sr_ns,
        sr_ns / rn_ns
    );
}

fn main() {
    println!("# M1: binary32 against the binary64 reference");

    m1(0.6, 100, 16);
    m1(0.0167, 100, 16);
    m1(0.6, 1_000, 8);
    println!();
    scan(0.6, 8);
    scan(0.0167, 8);
    println!();
    translation();
    println!();
    stagnation();
    println!();
    m2();
}
