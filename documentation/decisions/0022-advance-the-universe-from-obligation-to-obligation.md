---
status: accepted
date: 2026-12-13
---

# Advance the universe from obligation to obligation

## Context and Problem Statement

Khôra runs scales from the cell to the galaxy,
at paces from one second per second
to about 99 000 years per second
([performance](../reference/specification/performance.md)).
No contact may slip between two steps
([RESOLUTION-13](../reference/specification/resolution.md)),
the rate of the display leaves the physics unchanged,
and the computation goes where relevance lies
([RESOLUTION-2](../reference/specification/resolution.md)).
How does the simulation advance its date?

## Decision Drivers

- No protected fact missed, whatever the pace.
- Results that do not depend on the rate of the display.
- An integrator that keeps energy over long times.
- Momentum conserved, whatever the steps of the bodies.
- Work spent where a phenomenon is relevant, and nowhere else.

## Considered Options

1. One step per displayed frame, as long as the frame
2. One fixed step for the whole universe
3. Individual or block steps for every body,
   always at the exact level
4. One shared step inside each interval
5. Intervals that end at the earliest obligation,
   hierarchical step levels inside each interval,
   and at each deadline the cheapest admissible representation

## Decision Outcome

Chosen option: "Intervals that end at the earliest obligation,
hierarchical step levels inside each interval,
and at each deadline the cheapest admissible representation",
because it alone stops at every contact and deadline,
keeps the physics apart from the display,
conserves momentum with individual steps,
and spends exact work only where relevance asks for it.
INTERVAL-1 and INTERVAL-2 of the
[revisions](../reference/architecture/revisions.md) page
and STEP-1 to STEP-4 of the
[numerics](../reference/architecture/numerics.md) page
state the rules.

### Consequences

- Good, because the physics advances by whole fixed steps
  whatever the time between two frames
  ([Fiedler, 2004][fix-your-timestep]).
- Good, because the Störmer–Verlet method,
  which kick-drift-kick is, keeps energy over long times
  ([Hairer, Lubich and Wanner, 2003][hairer]).
- Good, because integrators with individual steps
  built by recursive splitting of the Hamiltonian
  conserve momentum and angular momentum to machine precision
  ([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]).
- Good, because shorter step levels evolve
  with their own part of the Hamiltonian only
  ([Weinberger, Springel and Pakmor, 2020][arepo]),
  so a close encounter never forces its step on a quiet galaxy.
- Good, because block steps symmetrised in time
  turn the error of energy into a random walk
  instead of a linear drift ([Makino and others, 2006][makino-2006]).
- Good, because each reference frame sub-cycles inside its parent
  under the field of the parent,
  as a star cluster does inside its galaxy
  ([Fujii and others, 2007][bridge]).
- Good, because each step lasts a power of two
  of the unit of the date, so every date stays an exact integer
  ([numerics](../reference/architecture/numerics.md)).
- Good, because each representation declares its deadline
  and its error budget, so a cheaper one never hides a contact
  ([RESOLUTION-17](../reference/specification/resolution.md)).
- Good, because a coarse level stays consistent
  with the detailed one on aggregate results
  ([Davis and Bigelow, 1998][davis-bigelow]).
- Bad, because the simulation keeps a queue of deadlines,
  indexed by group, and invalidates predictions after each change,
  since a pass over every member at each frame is forbidden
  ([POPULATION-9](../reference/specification/galaxy.md)).
- Bad, because every new phenomenon has to declare its levels,
  its deadlines and its error budgets before it joins the universe
  ([RESOLUTION-16 and RESOLUTION-17](../reference/specification/resolution.md)).
- Bad, because adaptive steps that depend on the state
  destroy symplecticity, so the criterion of the step levels
  has to be symmetrised in time
  ([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]).

### Confirmation

A century requested in one second stops at a contact
in its third year, the same universe advanced
at two display rates reaches the same state at the same dates,
and a closed system keeps its momentum to machine precision
while its error of energy follows a random walk.

## Pros and Cons of the Options

### One step per displayed frame, as long as the frame

- Good, because it is the simplest loop ([Nystrom, 2014][loop]).
- Bad, because the physics then depends on the rate of the display
  ([Fiedler, 2004][fix-your-timestep]).

### One fixed step for the whole universe

- Good, because the physics consumes the elapsed time
  from an accumulator, by whole steps,
  and no longer depends on the display
  ([Fiedler, 2004][fix-your-timestep]).
- Bad, because one step for every scale spends the same work
  on a quiet galaxy as on a close encounter
  ([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]),
  and cannot reach the galactic pace
  ([PACE-1](../reference/specification/universe.md)).

### Individual or block steps for every body, always at the exact level

- Good, because each body takes the step that its motion needs,
  grouped with bodies of similar steps
  ([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]).
- Bad, because every body stays at the exact level,
  with no reduced, aggregate or dormant representation
  ([RESOLUTION-1](../reference/specification/resolution.md)).

### One shared step inside each interval

- Good, because one shared step, with the same obligations
  and representations as the chosen option,
  is the simplest integrator inside an interval
  ([Fiedler, 2004][fix-your-timestep]).
- Bad, because the shortest step of the interval
  then applies to every body inside it,
  where individual steps give each body the step that it needs
  ([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]).

## More Information

Revisit if the cost of the queue of deadlines
exceeds the work that it saves,
or if a measurement at matched accuracy
finds a shared step cheaper than the step levels.

- [Davis and Bigelow, 1998,
  Experiments in Multiresolution Modeling][davis-bigelow]
- [Fiedler, 2004, Fix Your Timestep][fix-your-timestep]
- [Fujii and others, 2007, BRIDGE][bridge]
- [Hairer, Lubich and Wanner, 2003,
  Geometric numerical integration
  illustrated by the Störmer–Verlet method][hairer]
- [Makino and others, 2006, A time-symmetric
  block time-step algorithm for N-body simulations][makino-2006]
- [Nystrom, 2014, the main loop][loop]
- [Pelupessy, Jänes and Portegies Zwart, 2012,
  N-body integrators with individual time steps
  from hierarchical splitting][pelupessy]
- [Weinberger, Springel and Pakmor, 2020,
  The Arepo public code release][arepo]

[arepo]: https://arxiv.org/abs/1909.04667
[bridge]: https://arxiv.org/abs/0706.2059
[davis-bigelow]: https://www.rand.org/pubs/monograph_reports/MR1004.html
[fix-your-timestep]: https://gafferongames.com/post/fix_your_timestep/
[hairer]: https://doi.org/10.1017/S0962492902000144
[loop]: https://gameprogrammingpatterns.com/game-loop.html
[makino-2006]: https://arxiv.org/abs/astro-ph/0604371
[pelupessy]: https://arxiv.org/abs/1205.5668
