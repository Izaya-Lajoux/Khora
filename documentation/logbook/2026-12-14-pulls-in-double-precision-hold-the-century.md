---
date: 2026-12-14
kind: measurement
---

# Pulls in double precision hold the century

On `two-body-eccentric`, against the binary64 reference,
eight runs from matched seeds kept the phase of the relative orbit
within 2.1 × 10⁻⁴ degree after 100 orbits
with the pulls evaluated in binary64,
and its extrapolation to a century of the Moon, 1 337 orbits,
within 0.027 degree.
With the pulls in binary32, rounded to nearest,
the phase reached 1.6 × 10⁻² degree after 100 orbits,
and its extrapolation, from 0.59 to 1.98 degrees,
straddled the tolerance of 1 degree: inconclusive.

## Question

Which precision of the pulls of the exact level
holds the energy and the phase of an orbit
within TOLERANCE-ENERGY and TOLERANCE-PHASE
over a century of the Moon (RESOLUTION-16),
as CRITERION-ARCHITECTURE-21 asks,
and do its witnesses fail?

## Conditions

| Field | Value |
| --- | --- |
| Commit | df7347e |
| Configuration | The tests `criterion_architecture_21_sun_earth_against_the_reference_over_100_orbits`, `criterion_architecture_21_two_body_eccentric_against_the_reference_over_100_orbits` and `criterion_architecture_21_two_body_eccentric_witness_w_against_the_reference_over_100_orbits` of the module `integrator` of `simulation-domain`, in the test profile of `check`, unoptimised |
| Fixture | `sun-earth`, step 2¹³ s, 385 231 steps; `two-body-eccentric`, e = 0.6, step 2¹¹ s, 1 540 925 steps; 100 orbits each, in a frame of leaf edge 2²⁰ m |
| Seeds | The seeds 137 to 144 of the universe, one run each, the reference run once, since it draws nothing |
| Units | Energy weighted by mass parameters, relative to the initial energy; degrees; exponent of the growth with time |
| Numerical settings | Kick-drift-kick with one shared step; offsets in binary32 rounded stochastically, velocities in binary64. F64: pulls in binary64, the candidate. F32: pulls in binary32 rounded to nearest, sums in binary64, reported. V32: velocities stored in binary32 with stochastic rounding, a witness. W: initial velocities scaled by 1 + 6.94 × 10⁻⁸, a witness whose error of phase Kepler's equation predicts. Errors sampled after 1, 2, 3, 5, 7, 10, 15, 22, 32, 46, 68 and 100 orbits; root mean square over the seeds; exponent by least squares in log–log over that whole interval, its 99 % interval by leaving out one seed at a time, with Student's t of 7 degrees of freedom, 3.499; extrapolation to 1 337 orbits by the upper bound of the exponent |
| Repetitions | Eight runs per configuration; the draws follow from their keys, so a second pass gives the same bits |
| Date | 2026-12-14 |
| Machine | AMD Ryzen 9 9900X, WSL2 with 6 virtual processors; rustc 1.102.0-nightly of 2026-12-04 |

The rule fixed before the measurement chose binary64 pulls
if binary32 pulls passed at 100 orbits and failed the century
while binary64 pulls passed everything,
and kept binary32 pulls if they passed everything.
The witness W declared its predictions before its run:
the error of phase within 10 % of the curve of Kepler's equation
at every date, an exponent in [0.9, 1.1],
the phase and the energy within their tolerances at 100 orbits,
and the phase at 1 337 orbits beyond 1 degree by the lower bound.

## Result

`two-body-eccentric`, root mean square over the eight runs:

| Configuration | Energy at 100 orbits | Phase at 100 orbits, degrees | Exponent of the phase, 99 % | Phase at 1 337 orbits, degrees | Verdict |
| --- | --- | --- | --- | --- | --- |
| F64 | 1.157 × 10⁻⁹ | 2.134 × 10⁻⁴ | 1.583, 1.297 to 1.870 | 0.027 | Pass |
| F32 | 1.064 × 10⁻⁷ | 1.559 × 10⁻² | 1.634, 1.400 to 1.868 | 0.588 to 1.978 | Inconclusive |
| V32 | 1.627 × 10⁻⁴ | 19.07 | 1.478, 1.212 to 1.744 | — | Fail at 100 orbits |
| W | 5.550 × 10⁻⁷ | 0.1498 | 0.9999, 0.9996 to 1.0002 | 2.001 to 2.004 | Fail at 1 337 orbits |

`sun-earth`, root mean square over the eight runs:

| Configuration | Energy at 100 orbits | Phase at 100 orbits, degrees | Phase at 1 337 orbits, degrees | Verdict |
| --- | --- | --- | --- | --- |
| F64 | 2.383 × 10⁻¹⁰ | 6.570 × 10⁻⁶ | 6.8 × 10⁻⁴ | Pass |
| F32 | 2.565 × 10⁻⁸ | 6.867 × 10⁻⁴ | 1.9 × 10⁻² | Pass |
| V32 | 4.118 × 10⁻⁵ | 1.385 | — | Fail at 100 orbits |

- The extrapolated energy of F64 stays below 1.2 × 10⁻⁸
  on both fixtures.
- The phase of F32 on `two-body-eccentric`
  leaves the tolerance at the exponent 1.605,
  inside its interval:
  neither branch of the rule applied,
  and an inconclusive verdict counts as no pass (VERDICT-2).
- W met each of its predictions:
  its error of phase lay within 0.05 % of the curve of Kepler's equation
  at every date.
- The largest change of angular momentum over 100 orbits,
  relative to the initial sum of μ|r × v|,
  was 4.3 × 10⁻¹⁰ with F64 and 1.2 × 10⁻⁸ with F32
  on `two-body-eccentric`.
- A first witness for the extrapolation, T32k,
  rounded each binary32 pull to 21 significant bits.
  It missed every prediction declared before its run:
  its phase after 100 orbits, 4.3 × 10⁻² degree,
  was 2.8 times that of F32 against the 4 to 16 predicted,
  and its exponent, 1.23, fell below the predicted 1.3 to 1.9,
  so its verdict was inconclusive, not fail.
  W replaced it.

## Consequences

- [ADR 0039](../decisions/0039-evaluate-the-pulls-of-the-exact-level-in-double-precision.md)
  evaluates the pulls of the exact level in binary64,
  and keeps binary32 pulls for the hierarchy of a galaxy.
- CRITERION-ARCHITECTURE-21 reports F32 beside its witnesses,
  without a verdict of its own.
- Keyed stochastic rounding of binary32 pulls
  enters the backlog as BACKLOG-52.
- TOLERANCE-ANGULAR-MOMENTUM keeps 1 × 10⁻⁶:
  with binary64 pulls, the stochastic rounding of the offsets
  still moves the angular momentum beyond 1 × 10⁻¹².

## Evidence

The program is the module
[`integrator`](../../source/modules/simulation/domain/src/integrator.rs)
and its tests.
Its raw output is in
[`evidence/2026-12-14-pulls-in-double-precision-hold-the-century/`](evidence/2026-12-14-pulls-in-double-precision-hold-the-century).
The output of T32k comes from a tree that was never committed,
and the code that produced it no longer exists.

| Program | Raw output |
| --- | --- |
| `cargo test -p simulation-domain criterion_architecture_21 -- --nocapture --test-threads=1` | [`tests.txt`](evidence/2026-12-14-pulls-in-double-precision-hold-the-century/tests.txt) |
| The same command with `--include-ignored`, on the uncommitted tree with T32k | [`witness-t32k.txt`](evidence/2026-12-14-pulls-in-double-precision-hold-the-century/witness-t32k.txt) |
