---
date: 2026-12-13
kind: measurement
---

# Velocities in single precision lose the phase

With stochastic rounding and velocities in binary32,
an orbit of eccentricity 0.6 drifts by 20.308° in phase
after 100 orbits, in root mean square over 16 seeds,
against the 1° of TOLERANCE-PHASE.
With the velocities in binary64 and the rest unchanged,
the drift falls to 0.0020°.
Positions held as cell keys and binary32 offsets
give the same bits at every step after a translation of 10 light-years.

## Question

Can the state of a body stay in binary32,
velocities included, with stochastic rounding,
as the first form of the numerics proposed?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: a program written for the measurement, outside the repository |
| Configuration | A program in Rust with no dependency, built with `-C opt-level=3` and no target processor |
| Fixture | `two-body-eccentric`, and the same two bodies at eccentricity 0.0167 |
| Seeds | 137 and the next ones: 16 per variant over 100 orbits, 8 over 1 000 orbits |
| Units | Degrees; energy relative to the initial energy; metres; metres per second; nanoseconds per update |
| Numerical settings | Velocity Verlet at a step of 3 600 s; a position is an integer cell key with a binary32 offset in cells of 2²⁴ m; accelerations and sums in binary64; the reference holds every value in binary64 |
| Repetitions | One run per seed and per variant |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.30 GHz, 2 cores, 7 GiB, Linux; rustc 1.97.0 |

## Result

| Orbit and horizon | Variant | Seeds | Final relative energy, root mean square | Final phase, root mean square | Final phase, worst |
| --- | --- | --- | --- | --- | --- |
| e = 0.6, 100 orbits | Rounding to nearest | 1 | 8.85 × 10⁻⁵ | 5.6370° | 5.6370° |
| e = 0.6, 100 orbits | Stochastic rounding | 16 | 1.20 × 10⁻⁴ | 20.3080° | 41.9310° |
| e = 0.6, 100 orbits | Stochastic rounding, velocities in binary64 | 16 | 1.23 × 10⁻⁸ | 0.0020° | 0.0047° |
| e = 0.0167, 100 orbits | Rounding to nearest | 1 | 5.59 × 10⁻⁵ | 2.0334° | 2.0334° |
| e = 0.0167, 100 orbits | Stochastic rounding | 16 | 5.47 × 10⁻⁵ | 1.5746° | 3.5416° |
| e = 0.0167, 100 orbits | Stochastic rounding, velocities in binary64 | 16 | 5.93 × 10⁻⁹ | 0.0002° | 0.0004° |
| e = 0.6, 1 000 orbits | Stochastic rounding | 8 | 3.06 × 10⁻⁴ | 126.2650° | 162.8473° |
| e = 0.6, 1 000 orbits | Stochastic rounding, velocities in binary64 | 8 | 4.20 × 10⁻⁸ | 0.0526° | 0.0927° |

| Other observable | Value |
| --- | --- |
| The same orbit moved by 5 639 034 791 cells, 10.0000 light-years, over 876 615 steps | The same bits at every step with both binary32 variants; the binary64 reference in absolute coordinates drifts by 7.296 × 10⁶ m and 0.006985° |
| 30 000 m/s in binary32 receiving 10⁶ additions of 10⁻⁴ m/s | 30 000 m/s with rounding to nearest; 30 100.41 m/s with stochastic rounding, within five standard deviations of 30 100 m/s; a mean bias of 0.0008 epsilon |
| One update v ← v + a Δt over 2²⁰ velocities in binary32, one thread | 0.576 ns with rounding to nearest, 3.632 ns with stochastic rounding in software, a ratio of 6.3 |
| Step of a binary32 offset in the finest cell, for a root of 10²¹ m and 21 levels | 2.842 × 10⁷ m; a relative error of the pull of 1.84 × 10⁻⁹ at 1 pc; two bodies within 380 au share a finer frame |

## Consequences

- [ADR 0031](../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md)
  keeps the velocities and the sums in binary64,
  and its confirmation targets TOLERANCE-PHASE and TOLERANCE-ENERGY
  through CRITERION-ARCHITECTURE-21.
- TOLERANCE-POSITION applies in the frame of the container,
  since cell keys make the precision independent
  of the distance to the origin
  ([ADR 0030](../decisions/0030-represent-positions-as-cell-keys-and-single-precision-offsets.md)).
- BACKLOG-12 tries velocities in binary32 again
  with a split of the motion inside stellar systems,
  and BACKLOG-22 measures stochastic rounding on the graphics card.

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-velocities-in-single-precision-lose-the-phase/`](evidence/2026-12-13-velocities-in-single-precision-lose-the-phase).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`precision.rs`](evidence/2026-12-13-velocities-in-single-precision-lose-the-phase/src/bin/precision.rs) | [`precision.txt`](evidence/2026-12-13-velocities-in-single-precision-lose-the-phase/precision.txt) |
| [`offset-step-and-stagnation-spread.rs`](evidence/2026-12-13-velocities-in-single-precision-lose-the-phase/src/bin/offset-step-and-stagnation-spread.rs) | [`offset-step-and-stagnation-spread.txt`](evidence/2026-12-13-velocities-in-single-precision-lose-the-phase/offset-step-and-stagnation-spread.txt) |
