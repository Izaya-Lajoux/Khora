---
status: accepted
date: 2026-12-13
---

# Build the tori by integrating orbits in the potential of the model

## Context and Problem Statement

The generator gives each unresolved member its position and its velocity
at any date from a torus
([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)),
the card evaluates it for every visible star of a frame
([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)),
and the first galaxy follows the model of Binney and Vasiliev
([galaxy](../reference/specification/galaxy.md)).
A member that a cause moves becomes explicit,
and Khôra then integrates it in its own field
([POPULATION-7](../reference/specification/galaxy.md));
it later returns to its torus
([POPULATION-10](../reference/specification/galaxy.md)).
Who builds the tori, and in what form does Khôra evaluate them?

## Decision Drivers

- The torus and the integration of Khôra agree,
  so that a member does not jump when it becomes explicit or returns.
- The same angles on the processor and on the card, at any date.
- Few numbers per star read on the card in each frame.
- A population that stays in equilibrium.
- No obligation on the licence of Khôra.
- No external program in the making of the model:
  papers are cited, not run.

## Considered Options

1. Tori built in Rust from orbits integrated in the potential of the model
2. Tori that AGAMA builds, shipped as tables
3. A port of the torus builder of AGAMA to Rust
4. AGAMA linked into the binary of Khôra
5. A Stäckel potential of the Milky Way
6. A neural network from actions and angles to positions
7. Epicycles for the cold disc, tori for the rest
8. Orbits integrated on demand, without tori

## Decision Outcome

Chosen option: "Tori built in Rust from orbits integrated
in the potential of the model",
because the torus then comes from the integrator
that takes over a member made explicit, in the same potential,
and the builder fits the series of a torus to an integrated orbit,
as Sanders and Binney fit a generating function
([Sanders and Binney, 2014][o2gf]).
The construction runs once per version of the recipe,
in the potential that Khôra computes for the model;
the integration of Khôra is the reference that checks the tori.

| Part | Choice |
| --- | --- |
| Form of a torus | A radial anomaly from a toy map, and Fourier residuals in the radial anomaly and the vertical angle; one equation in the anomaly to solve per evaluation, as Kepler's equation is solved |
| Grid of tori | Launch conditions in the plane of the disc: radius, angular momentum about the axis and vertical speed, with no radial speed |
| Draw of a member | A torus of the grid with the weight f(J(p)) \|det ∂J/∂p\|, which the distribution function of its component gives, and its angles from a uniform law |
| Tables on the card | Keys ranked by cell of the grid, so that neighbouring threads read the same cell; terms cut by the error on screen; coefficients as polynomials in the actions only where reading the tables bounds the frame |
| Angles | Binary angles on 64 bits: θ = θ₀ + Ω t in integers, which wrap exactly, with the same bits on the processor and on the card |
| Velocities | Derived from the series, v = Σᵢ Ωᵢ ∂x/∂θᵢ, so that the state stays on its torus |
| Error | Each torus carries its residual against the integration that built it, the tolerance that POPULATION-7 compares |
| Orbits without a torus | Found by the drift of their frequencies between the two halves of an integration; their share decides whether they become explicit or take the nearest regular torus with its error |

### Consequences

- Good, because the generated motion and the explicit integration
  then share one potential and one integrator
  ([POPULATION-7](../reference/specification/galaxy.md),
  [POPULATION-10](../reference/specification/galaxy.md)).
- Good, because computing actions from an orbit integration
  through a generating function is the most accurate method
  that a review of the ways to estimate actions found
  ([Sanders and Binney, 2016][estimating-actions]),
  and gala implements it under the MIT licence
  ([gala][gala]).
- Good, because a radial anomaly cuts the Fourier terms
  of an orbit of eccentricity 0.90 from 76 to 4
  at a tolerance of 1e-4 of its mean radius
  ([logbook](../logbook/2026-12-13-the-fourier-terms-that-an-orbit-needs.md)).
- Good, because binary angles wrap through the modular arithmetic
  of integers, with no explicit reduction
  ([Binary angular measurement][binary-angle]).
- Good, because Khôra can build tori again
  if a later work package lets the potential change
  ([roadmap](../roadmap.md)).
- Bad, because the builder is written and checked here,
  while AGAMA already builds tori
  for very eccentric and nearly circular orbits
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
  Unverified: the accuracy of the builder on those orbits
  ([backlog](../backlog.md), BACKLOG-44).
- Bad, because Unverified: the form of a torus in three dimensions;
  the measurement covers planar orbits only
  ([logbook](../logbook/2026-12-13-the-fourier-terms-that-an-orbit-needs.md)).
- Bad, because 64-bit integers in a shader are the optional feature
  `shaderInt64` of Vulkan
  ([Vulkan, `VkPhysicalDeviceFeatures`][vulkan-features]),
  so a card without it carries each angle in two 32-bit words.
- Bad, because spiral arms and the response to the satellite
  still need a perturbation over the tori,
  which relies on tori interpolated on a grid
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).

### Confirmation

Over 100 periods, a torus of the grid stays within TOLERANCE-PHASE
of the integration of Khôra from the same state,
the energy of its states stays within TOLERANCE-ENERGY,
and its angles have the same bits on the processor and on the card
(CRITERION-GALAXY-27,
[test strategy](../reference/test-strategy/galaxy.md)).

## Pros and Cons of the Options

### Tori that AGAMA builds, shipped as tables

- Good, because the new torus generator of AGAMA covers
  very eccentric and nearly circular orbits
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
- Good, because the output of a program,
  made from the data of its user,
  is not covered by the licence of the program
  ([GNU, licence FAQ][gpl-faq]).
- Bad, because the tori then come from another potential code
  than the one that integrates explicit members
  ([POPULATION-7](../reference/specification/galaxy.md)).
- Bad, because an external program then takes part
  in the making of the model.

### A port of the torus builder of AGAMA to Rust

- Good, because Khôra then holds all of its code
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).
- Bad, because the library that holds the new generator
  is under the GNU GPL version 3 ([AGAMAb][agamab]).
  Unverified: whether a port to another language
  counts as a work based on it.

### AGAMA linked into the binary of Khôra

- Good, because no torus code is written
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
- Bad, because an external program then takes part
  in the making of the model.
- Bad, because AGAMA does not run on the card
  that evaluates the visible stars
  ([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)).

### A Stäckel potential of the Milky Way

- Good, because a Stäckel potential gives a third integral
  that is exact and analytic ([Famaey and Dejonghe, 2003][staeckel]).
- Bad, because it replaces the model of the first galaxy
  ([galaxy](../reference/specification/galaxy.md)).

### A neural network from actions and angles to positions

- Good, because a network learns the map
  from actions and angles to positions
  with no reference inverse in its training
  ([galpy, 2026][galpy-neural]).
- Bad, because its demonstration covers the meridional plane only,
  with a scatter of 7 × 10⁻³ in the actions on the round trip
  ([galpy, 2026][galpy-neural]).

### Epicycles for the cold disc, tori for the rest

- Good, because an epicycle or a p-ellipse is a closed formula,
  accurate up to moderate eccentricities
  in potentials of power law ([Struck, 2006][p-ellipses]).
- Bad, because it approximates the potential,
  so the jump of POPULATION-7 returns,
  and two generators then have to agree
  ([POPULATION-7](../reference/specification/galaxy.md)).

### Orbits integrated on demand, without tori

- Good, because the motion is then exact in the potential of Khôra
  ([POPULATION-7](../reference/specification/galaxy.md)).
- Bad, because the cost grows with the distance to the date,
  and the generator integrates nothing to reach a date
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).

## More Information

The [logbook](../logbook/2026-12-13-the-fourier-terms-that-an-orbit-needs.md)
holds the measurement of the Fourier terms;
the [backlog](../backlog.md) holds the trials that this decision opens,
BACKLOG-43 to BACKLOG-46.

Revisit if the builder misses TOLERANCE-PHASE
on a family of orbits that the generator of AGAMA holds,
or if reading the tables bounds the frame
after the keys are ranked by cell.

- [Binary angular measurement][binary-angle]
- [AGAMAb, the library of the new torus generator][agamab]
- [Binney, Wright and Vasiliev, 2025][agama-tori]
- [Famaey and Dejonghe, 2003][staeckel]
- [gala, actions from orbits under the MIT licence][gala]
- [galpy, 2026, differentiable backends][galpy-neural]
- [GNU, frequently asked questions about the GNU licenses][gpl-faq]
- [Sanders and Binney, 2014][o2gf]
- [Sanders and Binney, 2016][estimating-actions]
- [Struck, 2006][p-ellipses]
- [Vulkan, `VkPhysicalDeviceFeatures`][vulkan-features]

[agama-tori]: https://arxiv.org/abs/2512.06512
[agamab]: https://github.com/binneyox/AGAMAb
[binary-angle]: https://en.wikipedia.org/wiki/Binary_angular_measurement
[estimating-actions]: https://arxiv.org/abs/1511.08213
[gala]: https://github.com/adrn/gala
[galpy-neural]: https://arxiv.org/abs/2611.14614
[gpl-faq]: https://www.gnu.org/licenses/gpl-faq.html
[o2gf]: https://arxiv.org/abs/1401.3600
[p-ellipses]: https://arxiv.org/abs/astro-ph/0512261
[staeckel]: https://arxiv.org/abs/astro-ph/0212059
[vulkan-features]: https://docs.vulkan.org/refpages/latest/refpages/source/VkPhysicalDeviceFeatures.html
