//! The reference orbits of gravity run again, in binary64.
//!
//! Cases:
//!  1. two bodies, a = 1 au, e = 0.6, a step of one hour, 100 orbits:
//!     period, energy, momentum, angular momentum, phase against Kepler;
//!  2. the Earth around the Sun, a step of one day then of one hour, a century:
//!     phase against Kepler, for e = 0 and e = 0.0167;
//!  3. the orbit by hand: G = 1, two masses of 1/2, a circular relative orbit
//!     of radius 1, 512 and 1 024 steps per orbit, 100 turns;
//!  4. the figure-eight of Chenciner and Montgomery: return after one period;
//!  5. the Earth and the Moon replaced by one mass: relative error of the pull,
//!     at the worst orientation, by distance.
//!
//! Integrator: velocity Verlet (half kick, drift, half kick),
//! the established form of the exact level. No dependency beyond std.

use std::f64::consts::PI;

const GM_SUN: f64 = 1.327_124_4e20; // IAU 2015 B3, m³ s⁻², exact
const GM_EARTH: f64 = 3.986_004e14; // IAU 2015 B3, m³ s⁻², exact
const G: f64 = 6.674_30e-11; // CODATA 2022
const AU: f64 = 149_597_870_700.0; // IAU 2012 B2
const DAY: f64 = 86_400.0;
const YEAR: f64 = 365.25 * DAY;

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A system of N bodies: mass parameters GM, positions, velocities.
struct System {
    gm: Vec<f64>,
    x: Vec<V3>,
    v: Vec<V3>,
}

impl System {
    fn accelerations(&self) -> Vec<V3> {
        let n = self.gm.len();
        let mut a = vec![[0.0; 3]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let d = sub(self.x[j], self.x[i]);
                let r = norm(d);
                let r3 = r * r * r;
                for k in 0..3 {
                    a[i][k] += self.gm[j] * d[k] / r3;
                    a[j][k] -= self.gm[i] * d[k] / r3;
                }
            }
        }
        a
    }

    /// One step of velocity Verlet; `acc` holds the acceleration at the start of the step.
    fn step(&mut self, dt: f64, acc: &mut Vec<V3>) {
        let n = self.gm.len();
        for i in 0..n {
            for k in 0..3 {
                self.v[i][k] += 0.5 * dt * acc[i][k];
                self.x[i][k] += dt * self.v[i][k];
            }
        }
        *acc = self.accelerations();
        for i in 0..n {
            for k in 0..3 {
                self.v[i][k] += 0.5 * dt * acc[i][k];
            }
        }
    }

    /// Total energy divided by G (the masses are GM / G, rule GRAVITY-3).
    fn energy_over_g(&self) -> f64 {
        let n = self.gm.len();
        let mut e = 0.0;
        for i in 0..n {
            let v = norm(self.v[i]);
            e += 0.5 * self.gm[i] * v * v;
            for j in (i + 1)..n {
                e -= self.gm[i] * self.gm[j] / norm(sub(self.x[j], self.x[i]));
            }
        }
        e
    }

    /// Total momentum and angular momentum, and their scales Σ m|v|, Σ m|r × v|,
    /// all divided by G.
    fn momenta(&self) -> (V3, V3, f64, f64) {
        let mut p = [0.0; 3];
        let mut l = [0.0; 3];
        let (mut sp, mut sl) = (0.0, 0.0);
        for i in 0..self.gm.len() {
            let rv = cross(self.x[i], self.v[i]);
            for k in 0..3 {
                p[k] += self.gm[i] * self.v[i][k];
                l[k] += self.gm[i] * rv[k];
            }
            sp += self.gm[i] * norm(self.v[i]);
            sl += self.gm[i] * norm(rv);
        }
        (p, l, sp, sl)
    }
}

/// Two bodies at periapsis, in the frame of the barycentre.
fn two_bodies(gm1: f64, gm2: f64, a: f64, e: f64) -> System {
    let mu = gm1 + gm2;
    let rp = a * (1.0 - e);
    let vp = (mu * (1.0 + e) / rp).sqrt();
    let (f1, f2) = (gm2 / mu, gm1 / mu);
    System {
        gm: vec![gm1, gm2],
        x: vec![[-f1 * rp, 0.0, 0.0], [f2 * rp, 0.0, 0.0]],
        v: vec![[0.0, -f1 * vp, 0.0], [0.0, f2 * vp, 0.0]],
    }
}

/// True anomaly of the Keplerian orbit at the date t, starting at periapsis.
fn kepler_true_anomaly(mu: f64, a: f64, e: f64, t: f64) -> f64 {
    let n = (mu / (a * a * a)).sqrt();
    let m = (n * t).rem_euclid(2.0 * PI);
    let mut ecc = if e < 0.8 { m } else { PI };
    for _ in 0..60 {
        ecc -= (ecc - e * ecc.sin() - m) / (1.0 - e * ecc.cos());
    }
    2.0 * ((1.0 + e).sqrt() * (ecc / 2.0).sin()).atan2((1.0 - e).sqrt() * (ecc / 2.0).cos())
}

fn wrap_degrees(x: f64) -> f64 {
    let d = x.to_degrees().rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

/// Cases 1 and 2: a system of two bodies advanced at a fixed step up to `horizon`.
struct TwoBodyResult {
    steps: u64,
    period_error: f64,
    energy_error: f64,
    momentum_error: f64,
    angular_momentum_error: f64,
    phase_degrees: f64,
}

fn run_two_bodies(
    gm1: f64,
    gm2: f64,
    a: f64,
    e: f64,
    dt: f64,
    horizon: f64,
    orbits_for_period: usize,
) -> TwoBodyResult {
    let mu = gm1 + gm2;
    let kepler_period = 2.0 * PI * (a * a * a / mu).sqrt();
    let mut s = two_bodies(gm1, gm2, a, e);
    let mut acc = s.accelerations();
    let e0 = s.energy_over_g();
    let (_, l0, sp, sl) = s.momenta();
    let steps = (horizon / dt).round() as u64;
    let (mut de, mut dp, mut dl) = (0.0f64, 0.0f64, 0.0f64);
    // Passages at periapsis: local minimum of the separation, refined
    // by a parabola over three steps.
    let mut passages: Vec<f64> = vec![0.0];
    let sep = |s: &System| norm(sub(s.x[1], s.x[0]));
    let (mut r_prev2, mut r_prev1) = (f64::NAN, sep(&s));
    for n in 1..=steps {
        s.step(dt, &mut acc);
        let r = sep(&s);
        if n >= 2 && r_prev1 < r_prev2 && r_prev1 < r {
            let denom = r_prev2 - 2.0 * r_prev1 + r;
            let shift = 0.5 * (r_prev2 - r) / denom;
            passages.push(((n - 1) as f64 + shift) * dt);
        }
        r_prev2 = r_prev1;
        r_prev1 = r;
        de = de.max(((s.energy_over_g() - e0) / e0).abs());
        let (p, l, _, _) = s.momenta();
        dp = dp.max(norm(p) / sp);
        dl = dl.max(norm(sub(l, l0)) / sl);
    }
    // Anomalistic period: mean over the complete passages observed.
    let complete = (passages.len() - 1).min(orbits_for_period);
    let period = passages[complete] / complete as f64;
    let t_end = steps as f64 * dt;
    let rel = sub(s.x[1], s.x[0]);
    let angle = rel[1].atan2(rel[0]);
    let phase = wrap_degrees(angle - kepler_true_anomaly(mu, a, e, t_end));
    TwoBodyResult {
        steps,
        period_error: ((period - kepler_period) / kepler_period).abs(),
        energy_error: de,
        momentum_error: dp,
        angular_momentum_error: dl,
        phase_degrees: phase,
    }
}

/// Case 3: the orbit by hand, on the relative coordinates.
fn orbit_by_hand(steps_per_orbit: u64) -> (f64, f64) {
    let dt = 2.0 * PI / steps_per_orbit as f64;
    let (mut x, mut y, mut vx, mut vy) = (1.0f64, 0.0f64, 0.0f64, 1.0f64);
    let acc = |x: f64, y: f64| {
        let d = (x * x + y * y).sqrt();
        (-x / (d * d * d), -y / (d * d * d))
    };
    let (mut ax, mut ay) = acc(x, y);
    let mut swept = 0.0f64;
    let mut worst = 0.0f64;
    let mut angle_prev = y.atan2(x);
    for _ in 0..(100 * steps_per_orbit) {
        vx += 0.5 * dt * ax;
        vy += 0.5 * dt * ay;
        x += dt * vx;
        y += dt * vy;
        let a = acc(x, y);
        ax = a.0;
        ay = a.1;
        vx += 0.5 * dt * ax;
        vy += 0.5 * dt * ay;
        let d = (x * x + y * y).sqrt();
        let energy = (vx * vx + vy * vy) / 8.0 - 1.0 / (4.0 * d);
        worst = worst.max(((energy + 0.125) / 0.125).abs());
        let angle = y.atan2(x);
        let mut delta = angle - angle_prev;
        if delta < -PI {
            delta += 2.0 * PI;
        }
        if delta > PI {
            delta -= 2.0 * PI;
        }
        swept += delta;
        angle_prev = angle;
    }
    (worst, (swept - 200.0 * PI).to_degrees().abs())
}

/// Case 4: the figure-eight, G = m = 1, initial conditions of Chenciner and Montgomery.
fn figure_eight(steps: u64) -> f64 {
    let period = 6.325_913_98;
    let (x1, y1) = (0.970_004_36, -0.243_087_53);
    let (vx3, vy3) = (-0.932_407_37, -0.864_731_46);
    let mut s = System {
        gm: vec![1.0, 1.0, 1.0],
        x: vec![[x1, y1, 0.0], [-x1, -y1, 0.0], [0.0, 0.0, 0.0]],
        v: vec![
            [-vx3 / 2.0, -vy3 / 2.0, 0.0],
            [-vx3 / 2.0, -vy3 / 2.0, 0.0],
            [vx3, vy3, 0.0],
        ],
    };
    let start = s.x.clone();
    let size = 2.0 * (x1 * x1 + y1 * y1).sqrt();
    let dt = period / steps as f64;
    let mut acc = s.accelerations();
    for _ in 0..steps {
        s.step(dt, &mut acc);
    }
    (0..3)
        .map(|i| norm(sub(s.x[i], start[i])))
        .fold(0.0, f64::max)
        / size
}

/// Case 5: worst relative error of the pull of a pair replaced
/// by its mass at the barycentre, for a receiver at the distance `d`
/// from the barycentre; `ratio` is the mass of the Moon over that of the Earth.
fn aggregate_error(ratio: f64, separation: f64, d: f64) -> f64 {
    let fm = ratio / (1.0 + ratio); // share of the Moon
    let mut worst = 0.0f64;
    for k in 0..=20_000 {
        let theta = PI * k as f64 / 20_000.0;
        let u = [theta.cos(), theta.sin(), 0.0];
        let earth = [-fm * separation * u[0], -fm * separation * u[1], 0.0];
        let moon = [
            (1.0 - fm) * separation * u[0],
            (1.0 - fm) * separation * u[1],
            0.0,
        ];
        let r = [d, 0.0, 0.0];
        let pull = |src: V3, m: f64| {
            let q = sub(src, r);
            let q3 = norm(q).powi(3);
            [m * q[0] / q3, m * q[1] / q3, m * q[2] / q3]
        };
        let pe = pull(earth, 1.0 - fm);
        let pm = pull(moon, fm);
        let exact = [pe[0] + pm[0], pe[1] + pm[1], pe[2] + pm[2]];
        let agg = pull([0.0; 3], 1.0);
        worst = worst.max(norm(sub(exact, agg)) / norm(exact));
    }
    worst
}

fn main() {
    println!("# Case 1: two bodies, a = 1 au, e = 0.6, step of 3 600 s, 100 orbits");
    let mu = GM_SUN + GM_EARTH;
    let tk = 2.0 * PI * (AU.powi(3) / mu).sqrt();
    println!("Kepler period: {:.6} d", tk / DAY);
    let r = run_two_bodies(GM_SUN, GM_EARTH, AU, 0.6, 3_600.0, 100.0 * tk, 100);
    println!("steps: {}", r.steps);
    println!(
        "relative error of the period (99 complete passages): {:.3e}",
        r.period_error
    );
    println!(
        "relative error of the energy, largest: {:.3e}",
        r.energy_error
    );
    println!("momentum / Σ m|v|, largest: {:.3e}", r.momentum_error);
    println!(
        "change of angular momentum / Σ m|r × v|, largest: {:.3e}",
        r.angular_momentum_error
    );
    println!(
        "phase against Kepler at 100 orbits: {:.4}°",
        r.phase_degrees
    );

    println!();
    println!("# Case 2: the Sun and the Earth, a = 1 au, a century (36 525 d)");
    for &e in &[0.0, 0.0167] {
        for &(label, dt) in &[("1 d", DAY), ("1 h", 3_600.0)] {
            let r = run_two_bodies(GM_SUN, GM_EARTH, AU, e, dt, 100.0 * YEAR, 99);
            println!(
                "e = {e}, step {label}: phase {:.4}°, energy {:.3e}",
                r.phase_degrees, r.energy_error
            );
        }
    }

    println!();
    println!("# Case 3: orbit by hand, 100 turns");
    for &n in &[512u64, 1_024] {
        let (de, phase) = orbit_by_hand(n);
        println!(
            "{n} steps per orbit: energy {:.3e}, phase {:.3}°",
            de, phase
        );
    }

    println!();
    println!("# Case 4: the figure-eight, return after one period / size (2 |x₁(0)|)");
    for &n in &[1_000u64, 10_000, 100_000, 1_000_000] {
        println!("{n} steps: {:.3e}", figure_eight(n));
    }

    println!();
    println!("# Case 5: the Earth and the Moon replaced by one mass");
    let ratio = 1.230_003_71e-2; // IAU 2009, mass of the Moon / mass of the Earth
    let lunar = 384_400_000.0; // mean distance from the Earth to the Moon, m
    println!(
        "seen from the Sun (1 au): {:.3e}",
        aggregate_error(ratio, lunar, AU)
    );
    for &k in &[100.0, 200.0] {
        println!(
            "at {k} lunar distances: {:.3e}",
            aggregate_error(ratio, lunar, k * lunar)
        );
    }
    let (mut lo, mut hi) = (10.0f64, 1_000.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if aggregate_error(ratio, lunar, mid * lunar) > 1e-6 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    println!(
        "distance at which the error reaches 1e-6: {:.1} lunar distances",
        hi
    );

    let _ = G;
}
