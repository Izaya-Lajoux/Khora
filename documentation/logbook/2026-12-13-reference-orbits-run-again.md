---
date: 2026-12-13
kind: measurement
---

# Reference orbits run again

In binary64 with velocity Verlet at a fixed step,
the reference orbits keep their period, energy and momenta
within the tolerances.
A phase error of about 0.006° after a century
holds for a nearly circular orbit at a step of one hour;
at eccentricity 0.6, the same step leaves the planet
1.005° behind Kepler after 100 orbits.

## Question

Do the orbits that fix the tolerances of gravity
give, once computed again, the values that the fixtures rely on?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: a program written for the measurement, outside the repository |
| Configuration | A program in Rust with no dependency, built with `-C opt-level=3` |
| Fixture | `two-body-eccentric`; the Sun and the Earth over a century; `pair-by-hand`; `figure-eight`; `earth-moon` |
| Seeds | None: every run is deterministic |
| Units | Relative errors; degrees; separations of the Earth and the Moon |
| Numerical settings | Binary64; velocity Verlet; the fixed steps of the table |
| Repetitions | One per case |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.30 GHz, 2 cores, 7 GiB, Linux; rustc 1.97.0 |

## Result

| Case | Step | Observable | Value |
| --- | --- | --- | --- |
| `two-body-eccentric`, 100 orbits | 3 600 s | Relative error of the period, over 99 passages at periapsis | 5.477 × 10⁻⁶ |
| `two-body-eccentric`, 100 orbits | 3 600 s | Largest relative error of the energy | 3.807 × 10⁻⁶ |
| `two-body-eccentric`, 100 orbits | 3 600 s | Largest momentum over the sum of m\|v\| | 2.731 × 10⁻¹⁴ |
| `two-body-eccentric`, 100 orbits | 3 600 s | Largest change of angular momentum over the sum of m\|r × v\| | 1.020 × 10⁻¹³ |
| `two-body-eccentric`, 100 orbits | 3 600 s | Phase against Kepler | −1.005° |
| The Sun and the Earth, e = 0, a century | 1 day; 1 hour | Phase; relative error of the energy | −3.5506° and 2.188 × 10⁻⁸; −0.0062° and 1.226 × 10⁻¹³ |
| The Sun and the Earth, e = 0.0167, a century | 1 day; 1 hour | Phase; relative error of the energy | −3.7283° and 4.972 × 10⁻⁶; −0.0065° and 8.596 × 10⁻⁹ |
| `pair-by-hand`, 100 turns | 512 per orbit | Largest relative error of the energy; phase | 5.669 × 10⁻⁹; 1.807° |
| `pair-by-hand`, 100 turns | 1 024 per orbit | Largest relative error of the energy; phase | 3.544 × 10⁻¹⁰; 0.452° |
| `figure-eight`, one period | 10³; 10⁴; 10⁵; 10⁶ steps | Distance from the start over the size of the group | 4.065 × 10⁻⁵; 4.274 × 10⁻⁷; 2.457 × 10⁻⁸; 2.055 × 10⁻⁸ |
| `earth-moon` replaced by one mass | — | Relative error of the pull at 1 au; at 100 separations; separations at which it falls to 10⁻⁶ | 2.385 × 10⁻⁷; 3.648 × 10⁻⁶; 190.4 |

## Consequences

- The [fixtures](../reference/test-strategy/fixtures.md) keep their values,
  and CRITERION-GRAVITY-1 to CRITERION-GRAVITY-5
  and CRITERION-GRAVITY-11 judge the product against them
  ([test strategy](../reference/test-strategy/gravity-and-collision.md)).
- The figure-eight returns within TOLERANCE-CHOREOGRAPHY
  from 10⁴ steps per period and not at 10³,
  so CRITERION-GRAVITY-3 depends on the steps that the simulation chooses.
- At eccentricity 0.6, a step of one hour leaves 1.005° against Kepler,
  a departure that TOLERANCE-PHASE does not bound,
  since it compares two computations of the same interval
  ([gravity](../reference/specification/gravity.md)).

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-reference-orbits-run-again/`](evidence/2026-12-13-reference-orbits-run-again).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`reference-orbits.rs`](evidence/2026-12-13-reference-orbits-run-again/src/bin/reference-orbits.rs) | [`reference-orbits.txt`](evidence/2026-12-13-reference-orbits-run-again/reference-orbits.txt) |
