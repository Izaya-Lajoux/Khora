---
date: 2026-12-13
kind: measurement
---

# The Fourier terms that an orbit needs

A Fourier series in the radial angle needs 76 terms
to hold the radius of an orbit of eccentricity 0.90
within 1e-4 of its mean radius, and 176 terms within 1e-7.
After the change of time dt = R du,
the radius needs 4 and 9 terms,
and the radial angle as a function of the anomaly 3 and 7.
Up to an eccentricity of 0.10, both forms need 2 to 6 terms.

## Question

How many Fourier terms does a planar orbit need on its torus,
as a function of its eccentricity,
with and without a radial anomaly in place of the radial angle?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: the program stands outside the repository |
| Configuration | Python, outside Khôra |
| Fixture | Planar orbits in the potential Φ = v₀² ln R, of flat rotation, with v₀ = 1 and a mean radius of 1, at eccentricities 0.05, 0.10, 0.20, 0.30, 0.50, 0.70 and 0.90 |
| Seeds | None |
| Units | Mean radius for R; radian for φ and for the gap between the radial angle and the radial anomaly |
| Numerical settings | DOP853 at a relative tolerance of 1e-13; 8192 points per series; tolerances 1e-4 and 1e-7 on the largest gap between the series and the orbit |
| Repetitions | One per eccentricity |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.10 GHz, 2 cores, Linux 6.18; Python 3.13.18, numpy 2.5.3, scipy 1.18.1 |

## Result

Each cell gives the terms for the tolerance 1e-4, then for 1e-7.

| Eccentricity | R in the radial angle | φ in the radial angle | R in the radial anomaly | Radial angle in the radial anomaly | φ in the radial anomaly |
| --- | --- | --- | --- | --- | --- |
| 0.05 | 2; 4 | 2; 5 | 2; 2 | 2; 2 | 2; 3 |
| 0.10 | 3; 6 | 3; 6 | 2; 2 | 2; 2 | 2; 4 |
| 0.20 | 4; 8 | 5; 9 | 2; 4 | 2; 3 | 3; 5 |
| 0.30 | 6; 12 | 7; 13 | 2; 4 | 2; 4 | 4; 7 |
| 0.50 | 11; 22 | 13; 25 | 2; 5 | 2; 5 | 5; 9 |
| 0.70 | 22; 46 | 29; 56 | 3; 7 | 3; 6 | 7; 12 |
| 0.90 | 76; 176 | 124; 235 | 4; 9 | 3; 7 | 10; 20 |

## Consequences

- [ADR 0037](../decisions/0037-build-the-tori-by-integrating-orbits-in-the-potential-of-the-model.md)
  represents a torus by a radial anomaly and Fourier residuals,
  and pays for it with one equation to solve per evaluation,
  as Kepler's equation is solved.
- BACKLOG-44 checks the same choice in three dimensions.

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-the-fourier-terms-that-an-orbit-needs/`](evidence/2026-12-13-the-fourier-terms-that-an-orbit-needs).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`fourier-terms.rs`](evidence/2026-12-13-the-fourier-terms-that-an-orbit-needs/src/bin/fourier-terms.rs) | [`fourier-terms.txt`](evidence/2026-12-13-the-fourier-terms-that-an-orbit-needs/fourier-terms.txt) |

- The series come from a linear resampling of the integrated points,
  which can raise the counts at the tolerance of 1e-7.
