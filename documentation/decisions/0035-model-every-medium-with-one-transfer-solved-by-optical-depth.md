---
status: accepted
date: 2026-12-13
---

# Model every medium with one transfer, solved by optical depth

## Context and Problem Statement

Light is absorbed, scattered, dispersed and emitted only
where it crosses matter:
an atmosphere, the gas and dust between the planets of a system,
a nebula, a disc around a young star
([galaxy](../reference/specification/galaxy.md), MEDIUM-1).
Some of these media are almost empty, others opaque.
Drawing one frame of a participating medium
often takes seconds to minutes even on a high-end graphics card
([Leonard and Westermann, 2026][volumetric-inference]),
while a frame of Khôra has 33.3 ms
([PERFORMANCE-8](../reference/specification/performance.md)).
How does the simulation model media,
and how does it compute the light that crosses them?

## Decision Drivers

- One physics from empty space to an opaque cloud, with no step
  between them.
- A cost set by the matter crossed, not by the size of the scene.
- A reference that tells when a faster method is wrong.
- Media generated from keys, never stored
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).

## Considered Options

1. One model and one method for each kind of medium
2. One model, and path tracing everywhere
3. One model, a method per segment chosen by optical depth,
   and a Monte Carlo reference
4. Images of media computed in advance

## Decision Outcome

Chosen option: "One model, a method per segment chosen by optical depth,
and a Monte Carlo reference",
because the radiative transfer equation is the same in every medium,
the optical depth and the albedo of a segment say which terms matter,
and a reference shared by every method makes their agreement testable.
A segment of small optical depth takes extinction, emission
and single scattering in closed form;
an intermediate segment is marched,
with tables for the atmospheres of planets;
an opaque segment takes its multiple scattering from a cache
that the card refreshes when the view changes beyond its tolerances
([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)).
The [galaxy](../reference/specification/galaxy.md) page
states MEDIUM-1 to MEDIUM-4.

### Consequences

- Good, because the atmosphere of a planet can be drawn
  from the ground to space with tables,
  on devices from a phone to a gaming computer,
  with its composition changing at run time
  ([Hillaire, 2020][atmosphere-rendering]).
- Good, because spectral tracking draws free paths without bias
  in heterogeneous media whose coefficients depend on the wavelength,
  and decomposition tracking lowers their cost
  ([Kutz and others, 2017][spectral-tracking]).
- Good, because one relation gives the extinction of Milky Way dust
  from 912 Å to 32 µm as a function of R(V) alone
  ([Gordon and others, 2023][dust-extinction]).
- Good, because SKIRT, a Monte Carlo code of dust radiative transfer,
  passes more than 400 functional tests and every relevant benchmark,
  which gives the reference model a public yardstick
  ([Camps and Baes, 2020][skirt]).
- Good, because the refractive index of a gas departs from one
  in proportion to its density,
  2.78 × 10⁻⁴ for air at 550 nm and about 10⁻²³
  for one atom per cubic centimetre,
  so refraction stays where an atmosphere is
  ([Ciddor, 1996][ciddor]).
- Bad, because three methods have to agree where their domains overlap,
  which CRITERION-GALAXY-26 checks
  ([test strategy](../reference/test-strategy/galaxy.md)).
- Bad, because an interactive volume path tracer with denoising
  takes 61 ms per frame at 1 920 × 1 080 pixels
  on a card far larger than the one of the qualification machine
  ([Hofmann and others, 2021][sparse-volumes]),
  so opaque media live on their cache.
  Unverified: the cost of a nebula in view on the qualification machine.

### Confirmation

Every method agrees with the reference within TOLERANCE-FLUX
on slabs of optical depth from 10⁻³ to 10³,
and a flight from empty space into a nebula shows no step
(CRITERION-GALAXY-25 and CRITERION-GALAXY-26).

## Pros and Cons of the Options

### One model and one method for each kind of medium

- Good, because each method fits its medium,
  as tables fit an atmosphere
  ([Hillaire, 2020][atmosphere-rendering]).
- Bad, because nothing then joins a planet seen from its nebula
  to the same planet seen from its ground
  ([MEDIUM-3](../reference/specification/galaxy.md)).

### One model, and path tracing everywhere

- Good, because the same unbiased estimator serves every medium
  ([Kutz and others, 2017][spectral-tracking]).
- Bad, because one frame then takes seconds to minutes
  ([Leonard and Westermann, 2026][volumetric-inference]).

### Images of media computed in advance

- Good, because a frame then only samples an image
  ([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)).
- Bad, because generated media and moving observers
  have no image to compute in advance
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).

## More Information

Revisit if a learned estimator of volumetric light,
such as those of 2025 and 2026,
reaches the reference within TOLERANCE-FLUX
inside the frame of PERFORMANCE-8
([Leonard and Westermann, 2026][volumetric-inference]).

- [Camps and Baes, 2020, SKIRT 9][skirt]
- [Ciddor, 1996, Refractive index of air][ciddor]
- [Gordon and others, 2023, One relation for all wavelengths][dust-extinction]
- [Hillaire, 2020, sky and atmosphere technique,
  Eurographics Symposium][atmosphere-rendering]
- [Hofmann and others, 2021, Interactive path tracing
  and reconstruction of sparse volumes][sparse-volumes]
- [Kutz and others, 2017, Spectral and decomposition tracking,
  SIGGRAPH][spectral-tracking]
- [Leonard and Westermann, 2026, Real-time volumetric light transport
  inference without a path][volumetric-inference]

[atmosphere-rendering]: https://diglib.eg.org/handle/10.1111/cgf14050
[ciddor]: https://doi.org/10.1364/AO.35.001566
[dust-extinction]: https://arxiv.org/abs/2304.01991
[skirt]: https://arxiv.org/abs/2003.00721
[sparse-volumes]: https://d1qx31qr3h6wln.cloudfront.net/publications/paper_v3.pdf
[spectral-tracking]: https://disneyanimation.com/publications/spectral-and-decomposition-tracking-for-rendering-heterogeneous-volumes
[volumetric-inference]: https://arxiv.org/abs/2611.12103
