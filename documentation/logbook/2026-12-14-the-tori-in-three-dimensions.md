---
date: 2026-12-14
kind: measurement
---

# The tori in three dimensions

In an analytic potential of the Milky Way,
a torus in the radial anomaly and a vertical angle
follows its orbit over 100 radial periods
for every orbit in the plane, from an eccentricity of 0.05 to 0.90,
and out of the plane up to a largest height of 0.19 kpc
at eccentricity 0.70, 0.41 kpc at 0.30 and 1.08 kpc at 0.05.
On those orbits the worst phase is 0.030°,
the worst vertical phase 0.026°,
and the worst relative gap of energy 2.7 × 10⁻⁷.
Higher orbits need more harmonics than the builder allows,
and their energy misses TOLERANCE-ENERGY by up to 1.9 × 10⁻⁵.
A vertical angle uniform in the time of Sundman
needs fewer terms than the local phase of the height.
Out of the plane, a torus needs cross terms in the two angles.
The distance to the nearest resonance predicts no failure.
Orbits in the plane from an eccentricity of about 0.85 are unstable
in the height, locked to the 5:2 resonance.
One evaluation takes 0.47 µs to 1.7 µs on one core.

## Question

Does the form of
[ADR 0037](../decisions/0037-build-the-tori-by-integrating-orbits-in-the-potential-of-the-model.md),
a radial anomaly and a vertical angle with Fourier residuals,
follow orbits that leave the plane of the disc over 100 periods,
which vertical angle needs the fewest terms,
and do resonances mark the orbits where it fails?

## Conditions

| Field | Value |
| --- | --- |
| Commit | 2f844bd |
| Configuration | The module `torus::meridional` of `simulation-domain`: the debug profile for the tests, the release profile for the ladder, with no target processor; the ladder runs its rungs on 6 threads |
| Fixture | The potential of Law and Majewski 2010, section 2.1: a Miyamoto–Nagai disc, a Hernquist bulge and a logarithmic halo made round, 220 km/s at 8 kpc. Each orbit starts at its pericentre R_p = 8(1 − e) kpc in the plane, with the angular momentum that puts the apocentre in the plane at 8(1 + e) kpc, and the vertical speed that would reach a nominal height h at R_p, at eccentricities 0.05, 0.10, 0.20, 0.30, 0.50, 0.70 and 0.90 and heights 0, 0.1, 0.3, 1.0 and 2.0 kpc |
| Seeds | None |
| Units | kpc for lengths, km/s for speeds; the residual in units of the mean radius and of the circular speed at the mean radius; degree for the phases; energy relative to the energy of the launch; nanoseconds per evaluation |
| Numerical settings | DOP853 at a relative tolerance of 1e-13 and an absolute tolerance of 1e-15, in the time of Sundman dt = R ds; 768 samples per radial period over 128 periods; series fitted by weighted Birkhoff least squares in boxes of 16, 32, 64 and 96 harmonics, with \|m\| up to 48 in the vertical angle; each series cut to the fewest terms that hold its values and its derivatives, its tolerance halved until the residual of the torus is within the tolerance at 4 096 checks; the ladder tries 1e-7, then 1e-5, then 1e-3; an orbit whose frequencies drift between the two halves by more than 1/(2π · 128), or whose residual stops halving, is refused; binary angles of 64 bits |
| Repetitions | One run; 1 000 000 evaluations per rung for the time |
| Date | 2026-12-14 |
| Machine | AMD Ryzen 9 9900X, WSL2 with 6 virtual processors; rustc 1.102.0-nightly of 2026-12-04 |

The reference starts from the state that the torus gives
at the angles (0, 0), (0, π/2) and (1, 2) rad,
and DOP853 integrates it in Cartesian coordinates,
with no equation shared with the meridional builder.
The two are compared 1 295 times over 100 radial periods,
(φ − 1)/8 of a period apart, φ the golden ratio.
The phase is the gap between the two positions
over the radius of the reference, as an angle from the centre.
The vertical phase is the angle between the two states
in the plane (Ω_z z, v_z).
The energy is read at each comparison
and on a grid of 128 × 128 angles,
which holds the pericentre, the apocentre
and the turning points in height.

## Result

The tolerance of the residual that each orbit reached;
the orbit holds only at 1e-7:

| Eccentricity | h = 0 | 0.1 kpc | 0.3 kpc | 1.0 kpc | 2.0 kpc |
| --- | --- | --- | --- | --- | --- |
| 0.05 | 1e-7, holds | 1e-7, holds | 1e-7, holds | 1e-7, holds | 1e-3 |
| 0.10 | 1e-7, holds | 1e-7, holds | 1e-7, holds | 1e-5 | 1e-3 |
| 0.20 | 1e-7, holds | 1e-7, holds | 1e-7, holds | 1e-5 | 1e-3 |
| 0.30 | 1e-7, holds | 1e-7, holds | 1e-7, holds | 1e-5 | 1e-3 |
| 0.50 | 1e-7, holds | 1e-7, holds | 1e-5 | 1e-3 | 1e-3 |
| 0.70 | 1e-7, holds | 1e-7, holds | 1e-5 | no torus | no torus |
| 0.90 | 1e-7, holds | no torus | no torus | no torus | no torus |

The orbits out of the plane that hold:

| Eccentricity, h | Largest height | Terms, largest \|m\| of z | Residual in position, in velocity | Worst phase, vertical phase | Worst relative gap of energy | Time of one evaluation |
| --- | --- | --- | --- | --- | --- | --- |
| 0.05, 0.1 | 0.105 | 41, 7 | 2.3 × 10⁻⁸, 7.7 × 10⁻⁸ | 0.0014°, 0.0122° | 1.4 × 10⁻⁷ | 467 ns |
| 0.05, 0.3 | 0.316 | 90, 17 | 8.2 × 10⁻⁹, 8.5 × 10⁻⁸ | 0.0007°, 0.0017° | 1.2 × 10⁻⁷ | 677 ns |
| 0.05, 1.0 | 1.081 | 384, 47 | 3.6 × 10⁻⁹, 9.1 × 10⁻⁸ | 0.0011°, 0.0012° | 1.2 × 10⁻⁷ | 1 620 ns |
| 0.10, 0.1 | 0.109 | 53, 7 | 1.7 × 10⁻⁸, 7.6 × 10⁻⁸ | 0.0014°, 0.0035° | 1.3 × 10⁻⁷ | 515 ns |
| 0.10, 0.3 | 0.332 | 117, 17 | 8.8 × 10⁻⁹, 9.7 × 10⁻⁸ | 0.0012°, 0.0077° | 1.4 × 10⁻⁷ | 754 ns |
| 0.20, 0.1 | 0.120 | 74, 7 | 1.9 × 10⁻⁸, 8.7 × 10⁻⁸ | 0.0023°, 0.0152° | 1.7 × 10⁻⁷ | 575 ns |
| 0.20, 0.3 | 0.367 | 175, 17 | 8.3 × 10⁻⁹, 9.7 × 10⁻⁸ | 0.0020°, 0.0039° | 2.1 × 10⁻⁷ | 944 ns |
| 0.30, 0.1 | 0.131 | 113, 9 | 4.7 × 10⁻⁹, 4.3 × 10⁻⁸ | 0.0015°, 0.0040° | 1.1 × 10⁻⁷ | 733 ns |
| 0.30, 0.3 | 0.405 | 244, 19 | 1.2 × 10⁻⁸, 9.0 × 10⁻⁸ | 0.0015°, 0.0067° | 1.6 × 10⁻⁷ | 1 117 ns |
| 0.50, 0.1 | 0.155 | 174, 9 | 1.1 × 10⁻⁸, 5.2 × 10⁻⁸ | 0.0015°, 0.0069° | 1.3 × 10⁻⁷ | 970 ns |
| 0.70, 0.1 | 0.185 | 380, 11 | 4.4 × 10⁻⁹, 4.5 × 10⁻⁸ | 0.0124°, 0.0257° | 1.5 × 10⁻⁷ | 1 702 ns |

- In the plane, the meridional torus is the planar torus:
  its worst phase is 0.030° at eccentricity 0.90,
  its worst gap of energy 2.7 × 10⁻⁷ at 0.70,
  and one evaluation takes 362 ns to 989 ns,
  against 114 ns to 309 ns for the planar module.
- Orbits reached at 1e-5 miss TOLERANCE-ENERGY,
  by 1.0 × 10⁻⁵ to 1.9 × 10⁻⁵,
  with phases within 1°: their series of z
  reach |m| = 25 to 41 in the vertical angle.
  Orbits that rise to 1.8 to 3.6 kpc
  reach 1e-3 only, with phases of 16° to 70°.
- Series that keep only the terms in one angle miss the orbit
  by 3 × 10⁻¹² to 4 × 10⁻⁹ in the plane,
  by 8.6 × 10⁻⁴ to 2.2 × 10⁻² out of the plane on the orbits that hold,
  and by up to 0.12 on the orbits that reach 1e-5 or 1e-3.
- The vertical angle w, uniform in the time of Sundman,
  needs fewer terms and cross terms than the local phase
  ψ = atan2(ν z, v_z) on every orbit where both reach 1e-7:
  35/15 against 93/57 at (0.05, 0.1),
  78/48 against 189/131 at (0.05, 0.3),
  332/262 against 552/441 at (0.05, 1.0),
  102/69 against 249/185 at (0.10, 0.3),
  153/114 against 376/305 at (0.20, 0.3),
  and 218/173 against 540/462 at (0.30, 0.3).
  The slope ∂ψ/∂w falls to 0.14 on higher orbits
  and turns negative at (0.70, 1.0) and at eccentricity 0.90:
  ψ is then no angle.
- The distance to the nearest resonance,
  d = min |n · Ω|/Ω_R over even n_z up to |n_R| + |n_z| = 8,
  separates nothing: every orbit in the plane lies within 0 to 0.032
  of the 5:2 resonance and holds,
  orbits out of the plane hold at d = 0.10 to 0.27,
  and orbits fail at d = 0.03 to 0.37.
  Two regular orbits without a torus sit on resonances beyond order 8:
  Ω_z/Ω_R = 2.2500 at (0.90, 0.1), 9:4,
  and 1.2500 at (0.70, 1.0), 5:4.
- The monodromy of the height along orbits in the plane
  is stable up to eccentricity 0.80
  and unstable from 0.85, where Ω_z/Ω_R locks at 5/2:
  the height grows by a factor 1.16 per radial period at 0.85,
  1.43 at 0.90 and 2.02 at 0.95.
  Launched at eccentricity 0.90 with heights of 10⁻⁴ to 10⁻² kpc,
  an orbit rises to 0.17 kpc;
  at 0.70 it stays within 1.9 to 2.4 times its nominal height.
  From nominal heights of 0.3 to 2.0 kpc at eccentricity 0.90,
  the orbit rises to 8.5 to 41 kpc,
  and the drift of its frequencies refuses it at once.
- The first test of the phase measured the positions alone,
  where a vertical gap counts for z_max/R:
  a review that advanced the vertical angle at Ω_R
  saw it pass at 0.79°.
  The vertical phase now fails it at 180°,
  and a vertical frequency off by 10⁻³ at 95.6°.
- An orbit without a torus is refused in 0.87 s in debug;
  with no test of the drift it took 163 s.
- The halo of the fixture gives 120.8 km/s
  against the 121.9 km/s of Law and Majewski;
  their triaxial halo, read on the axis of the Sun,
  explains 0.3 km/s, and 0.7 km/s stays unexplained.

## Consequences

- The form of ADR 0037 holds the thin disc near the plane,
  but not the orbits that rise beyond about 0.4 kpc,
  while the thin disc has a scale height of 300 pc
  and the thick disc of 900 pc
  ([galaxy](../reference/specification/galaxy.md)).
  The family that fails is the one that BACKLOG-44
  sends to a generating function over an isochrone toy.
- The vertical angle is the angle uniform in the time of Sundman,
  and a torus out of the plane keeps its cross terms.
- No threshold on the distance to a resonance refuses a torus;
  the drift of the frequencies and the residual refuse orbits instead.
- The potential is analytic:
  the grid in the potential of Binney and Vasiliev,
  the sweep between its nodes, the comparison with kick-drift-kick
  and the bits of the angles on the card remain,
  in the second part of BACKLOG-44.

## Evidence

The program is the module
[`torus::meridional`](../../source/modules/simulation/domain/src/torus/meridional.rs),
with the potential in
[`potential`](../../source/modules/simulation/domain/src/potential.rs),
and its tests.
Its raw outputs are in
[`evidence/2026-12-14-the-tori-in-three-dimensions/`](evidence/2026-12-14-the-tori-in-three-dimensions).

| Program | Raw output |
| --- | --- |
| `cargo test -p simulation-domain meridional -- --nocapture --test-threads=1` | [`tests.txt`](evidence/2026-12-14-the-tori-in-three-dimensions/tests.txt) |
| `cargo test --release -p simulation-domain ladder -- --ignored --nocapture` | [`ladder.txt`](evidence/2026-12-14-the-tori-in-three-dimensions/ladder.txt) |
