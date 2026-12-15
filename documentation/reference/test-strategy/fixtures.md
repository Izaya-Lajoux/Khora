# Fixtures

This page states the fixed scenarios on which the criteria run.
A fixture fixes its initial state, its settings and its horizon,
so that two runs of the same fixture face the same question.
The [notation](../specification/notation.md) page gives the constants.

## Orbits

| Fixture | Definition | Source of the values |
| --- | --- | --- |
| `sun-earth` | Two bodies of mass parameters (GM)☉ and (GM)⊕ on a circular orbit of radius 1 au, over 100 orbits, around their barycentre at the origin of a frame of leaf edge 2²⁰ m. The two-body formula gives a period of 365.256 35 days. | [IAU 2015 Resolution B3][iau-b3]; [IAU 2012 Resolution B2][iau-2012-b2] |
| `sun-earth-escaping` | `sun-earth` at its start, from its exact state, with the Earth leaving at 10⁷ m/s straight away from the Sun, along x; the Sun keeps its velocity, and the step stays 2¹³ s, since it follows from the separation alone. The Earth starts 1 au × (GM)☉ / ((GM)☉ + (GM)⊕) ≈ 149 597 421 386 m from the barycentre, with the mass parameters rounded to binary32 as the simulation holds them, and the frame ends 2²⁰ edges from its origin, at 2⁴⁰ m = 1 099 511 627 776 m. Free, the Earth would cross at (2⁴⁰ m − x₀) / v ≈ 94 991.42 s. The pull of the Sun, integrated along the path, holds it back by (GM)☉ / v² × ((x₁ − x₀) / x₀ − ln(x₁ / x₀)) ≈ 5.78 × 10⁶ m, 0.58 s, so it crosses at 94 992.0 s: the end of step 11, 90 112 s, lies inside the frame, and the end of step 12, 98 304 s, outside. | Khôra, by calculation |
| `two-body-eccentric` | The same two bodies on an orbit of semi-major axis 1 au and eccentricity 0.6, started at periapsis, in the same frame, advanced over 100 orbits with the steps that the simulation chooses. | Khôra |
| `pair-by-hand` | Two bodies of mass parameter ½. Body A starts at (−½, 0) with velocity (0, −½), body B at (½, 0) with velocity (0, ½). The relative orbit is a circle of radius 1 and period 2π; after a quarter period, B is at (0, ½). The total energy is −⅛, the total momentum is zero, and the initial sum of μ\|v\| is ½. The fixture runs 512 and 1 024 steps per orbit over 100 orbits, with a unit of the date of 2π/2²⁰, in a frame of leaf edge 2⁻¹⁸. | Khôra, by calculation |
| `figure-eight` | Three bodies of mass parameter 1. Positions x₁ = −x₂ = (0.970 004 36, −0.243 087 53) and x₃ = 0; velocities v₃ = −2 v₁ = −2 v₂ = (−0.932 407 37, −0.864 731 46); period 6.325 913 98. The size of the group is 2 \|x₁(0)\|. | [Chenciner and Montgomery, 2000, figure 1][figure-eight] |
| `earth-moon` | The Earth and the Moon, with a mass ratio of 1.230 003 71 × 10⁻² and a separation of 384 400 km, seen by recipients at 1 au and at 100 and 200 separations from their barycentre, in every orientation of the pair. | [IAU 2009, current best estimates][iau-2009]; [NASA, Moon fact sheet][moon] |
| `solar-system` | The Sun and the eight planets, from the barycentric states that JPL Horizons gives at one epoch that the fixture declares, over a century. | [JPL Horizons][horizons] |
| `cloud` | A thousand bodies, whose positions, velocities and masses the fixture draws from a declared distribution with keyed draws and the seed 137. | Khôra |
| `capture` | A comet sent past a planet of `solar-system` on a path that the planet captures, plus a second comet that crosses the planet between two steps and a third that passes it tangentially without contact. | Khôra |

## Galaxies

| Fixture | Definition | Source of the values |
| --- | --- | --- |
| `spherical-baseline` | The spherical baseline of the [performance](../specification/performance.md) page, in its fixed and in its responsive version. | Khôra |
| `production-galaxy` | The production galaxy of the [performance](../specification/performance.md) page, with 300 million represented bodies. | Khôra |
| `disc-stress` | A rotating stellar disc in a responsive dark halo, perturbed by a satellite galaxy, in three runs: a quiet run, a matched encounter and the same encounter with a fixed halo, labelled as a baseline. | Khôra |
| `scaling` | A sphere, a thin disc, a concentrated core, two separated clusters and a crossing satellite, at 2¹⁶, 2¹⁸, 2²⁰ and 2²¹ numerical sources, with the same physical model and the same requested error. | Khôra |

## Light

The fixture `light-scene` holds a fixed source at (0, 0),
an observer at (3, 4), and a scatterer and a relay at (3, 0),
in light-years, in vacuum, with clocks synchronised in that frame.
The source brightens during the years [100, 101).
Scattering is instantaneous,
and the relay sends a message two years after it receives
the start of the flare.
The equation of the [observation](../specification/observation.md) page
gives five receptions at the observer:

| Date at the observer (years) | What arrives | Path |
| --- | --- | --- |
| 105 | Start of the direct flare | Emitted at 100, distance 5 |
| 106 | End of the direct flare | Emitted at 101, distance 5 |
| 107 | Start of the echo | Emitted at 100, distance 3 to the scatterer, then 4 |
| 108 | End of the echo | Emitted at 101, same path |
| 109 | Message of the relay | Received at 103, sent at 105, distance 4 |

The fixture saves at the date 104,
between the end of the flare at the source and its first reception.

The fixture `medium-ladder` holds slabs of one homogeneous medium
of optical depth 10⁻³, 10⁻², 10⁻¹, 1, 10, 10² and 10³,
at single-scattering albedos of 0, 0.5 and 0.95,
lit by a star of 5 800 K,
then a flight at constant speed from empty space
into an emission nebula whose density a generator gives.

## Sessions

The fixture `acceptance-session` is a session played
without leaving the running universe:

1. Start in `cloud` as a watcher, and see an orbit form with no intervention.
2. Follow a comet: the planet moves in the frame of the comet,
   and no physical command exists.
3. Enter the god role without leaving that frame,
   then preview and apply one impulse
   that puts the comet on a course of collision.
4. Return to watcher before the impact:
   the comet stays in view, the impulse persists,
   and no intervention is available.
5. Watch the comet merge into the larger planet:
   the identity of the comet retires,
   and the free view stays at the encounter.
6. Skip a century and ask why the planet moved:
   the chronicle links its changed orbit to the impact and the impulse.
7. Save, quit and resume:
   the same universe continues in the watcher view,
   and entering the god role again makes new interventions possible.

The fixture `qualification-journey` runs on the qualification machine:

1. Load `production-galaxy`,
   and choose a star in an arm that the view can find again.
2. Approach its stellar system from the side, and watch an encounter.
3. Intervene on a target other than the tracked body.
4. Save before the closest approach,
   while the satellite galaxy perturbs the disc.
5. Quit, resume and obtain the cause of the encounter.
6. Return to the view of the whole galaxy,
   then to the stellar system after a declared physical duration.
7. Run the same commands again without the save and the quit,
   as a baseline.

The journey records the time of every frame, the age of every view,
the physical divergence from the baseline,
the position and the flux of the chosen star,
the bytes written and the total size retained.

## References

- [Chenciner and Montgomery, 2000, A remarkable periodic solution
  of the three-body problem in the case of equal masses][figure-eight]
- [IAU 2009, current best estimates,
  in Astronomical Constants 2012][iau-2009]
- [IAU 2012 Resolution B2, astronomical unit][iau-2012-b2]
- [IAU 2015 Resolution B3, nominal conversion constants][iau-b3]
- [JPL Horizons][horizons]
- [NASA, Moon fact sheet][moon]

[figure-eight]: https://arxiv.org/pdf/math/0011268
[horizons]: https://ssd.jpl.nasa.gov/horizons/
[iau-2009]: https://webarchive.library.unt.edu/web/20130213204050/http:/asa.usno.navy.mil/SecK/2012/Astronomical_Constants_2012.pdf
[iau-2012-b2]: https://syrte.obspm.fr/IAU_resolutions/IAUResol_2012_0.html
[iau-b3]: https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf
[moon]: https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html
