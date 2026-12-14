---
date: 2026-12-14
kind: measurement
---

# Planar tori on their orbits

Planar tori built in Rust in the potential of flat rotation
stay on their orbits over 100 radial periods,
from an eccentricity of 0.05 to 0.90.
The worst phase is 0.052°, against the 1° of TOLERANCE-PHASE,
and the worst relative gap of energy is 1.7 × 10⁻⁷,
against the 1 × 10⁻⁵ of TOLERANCE-ENERGY.
A series cut on its values alone misses the energy near the pericentre
at eccentricity 0.90, by 3.5 × 10⁻⁵;
cut on its derivatives as well, it needs more harmonics.
One evaluation takes 114 ns to 309 ns on one core.

## Question

Does a torus in the form of
[ADR 0037](../decisions/0037-build-the-tori-by-integrating-orbits-in-the-potential-of-the-model.md),
a radial anomaly with Fourier residuals,
follow the orbit that built it over 100 periods,
and what does one evaluation cost?

## Conditions

| Field | Value |
| --- | --- |
| Commit | ae7237e |
| Configuration | The tests of the module `torus` of `simulation-domain`: the debug profile for the phase and the energy, the release profile for the time, with no target processor |
| Fixture | Planar orbits in the potential Φ = v₀² ln R, with v₀ = 1, launched at the pericentre 1 − e with the angular momentum that puts the apocentre at 1 + e, at eccentricities 0.05, 0.10, 0.20, 0.30, 0.50, 0.70 and 0.90 |
| Seeds | None |
| Units | Mean radius, (R_p + R_a)/2, for R; v₀ for velocities; radian for the angles; degree for the phase; energy relative to the energy of the launch, with the zero of the potential at the mean radius; nanoseconds per evaluation |
| Numerical settings | DOP853 at a relative tolerance of 1e-13 and an absolute tolerance of 1e-15, in the time of Sundman dt = R ds; 256 samples per radial period; each series cut to the fewest harmonics that hold its values and its derivatives in the anomaly at every sample, its tolerance halved until the residual of the torus is within 1e-7 in position and in velocity; binary angles of 64 bits |
| Repetitions | One run for the phase and the energy; 10 000 000 evaluations per eccentricity for the time, in three runs: the table gives the last, and the others lie within 8 % of it |
| Date | 2026-12-14 |
| Machine | AMD Ryzen 9 9900X, WSL2 with 6 virtual processors, Linux 6.18.58.1; rustc 1.102.0-nightly of 2026-12-04 |

The reference starts from the state that the torus gives
at a radial angle of 0, the pericentre, then of 1 rad,
with an azimuthal angle of 2 rad,
and DOP853 integrates it in Cartesian coordinates.
The two are compared 1 295 times over 100 periods,
(φ − 1)/8 of a period apart, φ the golden ratio,
so that the comparisons spread evenly over the radial phase,
as the three-gap theorem gives.
The phase is the gap between the two positions
over the radius of the reference, as an angle from the centre:
near the pericentre it is stricter than the lag along the orbit.
A second test reads the energy of the states of each torus
at 16 384 radial angles spread evenly, the pericentre included.

## Result

| Eccentricity | Harmonics of R, of the radial angle and of φ | Residual in position, in velocity | Worst phase, from 0 and from 1 rad | Worst relative gap of energy, and its radial angle | Time of one evaluation |
| --- | --- | --- | --- | --- | --- |
| 0.05 | 2, 2, 4 | 1.6 × 10⁻⁹, 9.6 × 10⁻⁹ | 0.00026°, 0.00013° | 1.9 × 10⁻⁸ at 1.22 rad | 114 ns |
| 0.10 | 3, 2, 5 | 1.2 × 10⁻⁸, 7.5 × 10⁻⁸ | 0.00130°, 0.00028° | 8.3 × 10⁻⁸ at 0 | 121 ns |
| 0.20 | 4, 4, 6 | 8.5 × 10⁻⁹, 7.8 × 10⁻⁸ | 0.00328°, 0.00046° | 1.7 × 10⁻⁷ at 0 | 135 ns |
| 0.30 | 5, 5, 8 | 3.2 × 10⁻⁹, 4.0 × 10⁻⁸ | 0.00139°, 0.00007° | 5.9 × 10⁻⁸ at 0.26 rad | 160 ns |
| 0.50 | 7, 6, 11 | 2.0 × 10⁻⁹, 4.2 × 10⁻⁸ | 0.00071°, 0.00142° | 1.1 × 10⁻⁷ at 0.27 rad | 193 ns |
| 0.70 | 9, 8, 15 | 1.6 × 10⁻⁹, 6.1 × 10⁻⁸ | 0.00240°, 0.00014° | 1.7 × 10⁻⁷ at 6.15 rad | 229 ns |
| 0.90 | 15, 12, 27 | 2.9 × 10⁻¹⁰, 4.0 × 10⁻⁸ | 0.05200°, 0.00030° | 1.4 × 10⁻⁷ at 6.25 rad | 309 ns |

- The first form of the builder cut each series on its values alone.
  Its harmonics matched the column at 1e-7
  of the [logbook of 2026-12-13](2026-12-13-the-fourier-terms-that-an-orbit-needs.md),
  9, 7 and 20 at eccentricity 0.90,
  but the velocity divides the derivatives of the series
  by the slope of the radial angle,
  which falls to about R_p/R_a near the pericentre.
  At eccentricity 0.90, the two tests above failed on it:
  a gap of energy of 3.53 × 10⁻⁵ at a radial angle of 0.0445 rad,
  and a phase of 11.27° from the pericentre.
  A review found it; its first test compared the orbits
  at 16 radial phases only, none near the pericentre.
- The energy of the Cartesian reference drifts by 1.6 × 10⁻¹²
  to 8.5 × 10⁻¹² over 100 periods,
  measured by a probe of the review that the repository does not keep.
- On the first form, with the division by the slope of the radial angle
  left out of the radial velocity,
  the test of the phase failed at eccentricity 0.05:
  a phase of 2.74° and a gap of energy of 1.96 × 10⁻⁴.

## Consequences

- BACKLOG-43 is done,
  and BACKLOG-44 builds the same form in three dimensions.
- A torus holds the derivatives of its series as well as their values,
  since its velocity comes from them;
  the logbook of 2026-12-13 counted the terms for the values alone.
- The tori agree with DOP853,
  not yet with the kick-drift-kick integrator of
  [ADR 0022](../decisions/0022-advance-the-universe-from-obligation-to-obligation.md),
  which CRITERION-GALAXY-27 compares once it exists,
  with the bits of the angles on the processor and on the card.

## Evidence

The program is the module
[`torus`](../../source/modules/simulation/domain/src/torus.rs)
and its tests.
Its raw outputs are in
[`evidence/2026-12-14-planar-tori-on-their-orbits/`](evidence/2026-12-14-planar-tori-on-their-orbits).

| Program | Raw output |
| --- | --- |
| `cargo test -p simulation-domain -- --nocapture --test-threads=1 each_torus the_states` | [`phase-and-energy.txt`](evidence/2026-12-14-planar-tori-on-their-orbits/phase-and-energy.txt) |
| `cargo test --release -p simulation-domain -- --ignored --nocapture time_of` | [`time-of-one-evaluation.txt`](evidence/2026-12-14-planar-tori-on-their-orbits/time-of-one-evaluation.txt) |
