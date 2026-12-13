---
status: accepted
date: 2026-12-13
---

# Generate the galaxy from its seed and save only what the player knows

## Context and Problem Statement

The production galaxy holds 300 million represented bodies
([performance](../reference/specification/performance.md)),
and the attributes of each member already follow from its key,
the recipe of its population and the version of its generator
([galaxy](../reference/specification/galaxy.md), POPULATION-5).
A galaxy that evolves chaotically cannot be rebuilt
at a later date from its seed without replaying its history,
and one rotation of the spherical baseline
may take 1 800 s at the pace of PERFORMANCE-5.
How does the galaxy move,
and which states does a save keep?

## Decision Drivers

- A save small enough to write without a visible pause.
- A load that replays nothing.
- The same sky and the same known bodies after every load.
- The identity of every member, whatever the sequence of loading.

## Considered Options

1. The state of every body in the save
2. A seed and a replay at loading
3. Generated motion alone
4. Generated motion with explicit bodies that the player knows

## Decision Outcome

Chosen option: "Generated motion with explicit bodies
that the player knows",
because the motion of a member follows from its key and the date
at no cost of storage,
a body that a cause moved away from that motion stays explicit,
and a save keeps only the bodies that the player knows,
a few thousand bodies within 1 MiB.
The sky that the player sees is computed from the galaxy
and the place of the observer, not kept
([LIGHT-6](../reference/specification/galaxy.md)).
The [save](../reference/specification/save.md) page
states SAVE-2 to SAVE-6 and SAVE-15,
and the [galaxy](../reference/specification/galaxy.md) page
POPULATION-6, POPULATION-7 and POPULATION-10.

### Consequences

- Good, because a torus gives the position and the velocity
  along an orbit at any date as T(θ₀ + Ω t),
  so the generator integrates nothing to reach a date
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
- Good, because tori can be built
  for any axisymmetric gravitational potential,
  and new ones follow by interpolation at very low cost
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
- Good, because Elite Dangerous generates a stellar system
  at its discovery and regenerates it in the same way at each visit,
  across a galaxy of about 400 billion systems
  ([Space.com, scale of the universe][space-scale]).
- Good, because the stars visible from a place follow
  from their contrast against the luminance of the sky
  ([Crumey, 2014][crumey-2014]),
  so the sky is computed at each place and needs no state,
  while a known body costs 48 bytes
  ([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)).
- Good, because draws computed from keys
  need no shared state ([Salmon and others, 2011][random123]),
  so the generator gives the same member
  whatever the sequence in which regions load.
- Bad, because an explicit body that the player does not know
  returns to its generated motion at the latest when a save is written,
  so an event that the player never saw does not survive a load
  ([POPULATION-10](../reference/specification/galaxy.md)).
- Bad, because real potentials are not integrable,
  and a rotating bar enters the method only as a perturbation
  ([Binney, Wright and Vasiliev, 2025][agama-tori]).
  Unverified: that a generated perturbation reproduces the arms
  and the wake of the satellite within the margins
  of CRITERION-GALAXY-9 and CRITERION-GALAXY-10.
- Bad, because the halo responds through its generated motion,
  not to what happens to the explicit bodies
  ([GALAXY-5](../reference/specification/galaxy.md)).

### Confirmation

A checkpoint holds every state that SAVE-15 names and no other
(CRITERION-SAVE-9);
a member queried at one date gives the same bits
before and after a load,
within tolerance of its orbit integrated individually
(CRITERION-GALAXY-8);
and an explicit member that the player does not know
returns to its generated motion at the save
with the quantities that its return discards published
(CRITERION-GALAXY-21)
([test strategy](../reference/test-strategy/README.md)).

## Pros and Cons of the Options

### The state of every body in the save

- Good, because every event survives a load, seen or not
  ([SAVE-3](../reference/specification/save.md)).
- Bad, because 300 million bodies of 48 bytes take 13.41 GiB,
  against 1 MiB for a checkpoint
  ([PERFORMANCE-12](../reference/specification/performance.md)).

### A seed and a replay at loading

- Good, because the state follows from the seed and the orders,
  as with event sourcing ([Fowler, 2005][event-sourcing]).
- Bad, because ten rotations of the spherical baseline
  may take five hours to replay
  ([PERFORMANCE-5](../reference/specification/performance.md)),
  and even a system built on a log of events
  keeps a copy of its state to shorten restarts
  ([Fowler, 2011][lmax]).

### Generated motion alone

- Good, because a save then holds only seeds and versions
  ([Space.com, scale of the universe][space-scale]).
- Bad, because a star that a god pushed
  would return to its generated orbit at the next load,
  against what the player observed
  ([RESOLUTION-9](../reference/specification/resolution.md)).

## More Information

Revisit if a generated perturbation of the tori
cannot hold the margins of CRITERION-GALAXY-9 and CRITERION-GALAXY-10,
or if the bodies that a player knows
exceed the budget of PERFORMANCE-12 in the qualification journey.

- [Binney, Wright and Vasiliev, 2025,
  A new torus generator for AGAMA][agama-tori]
- [Crumey, 2014, Human contrast threshold
  and astronomical visibility][crumey-2014]
- [Fowler, 2005, Event Sourcing][event-sourcing]
- [Fowler, 2011, The LMAX Architecture][lmax]
- [Salmon and others, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]
- [Space.com, why space games still struggle
  with the scale of the universe][space-scale]

[agama-tori]: https://arxiv.org/abs/2512.06512
[crumey-2014]: https://arxiv.org/abs/1405.4209
[event-sourcing]: https://martinfowler.com/eaaDev/EventSourcing.html
[lmax]: https://martinfowler.com/articles/lmax.html
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[space-scale]: https://www.space.com/entertainment/space-games/why-space-games-still-struggle-with-the-scale-of-the-universe
