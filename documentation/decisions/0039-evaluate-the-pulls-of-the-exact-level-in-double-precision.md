---
status: accepted
date: 2026-12-14
---

# Evaluate the pulls of the exact level in double precision

## Context and Problem Statement

[ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)
stores the state in binary32, velocities in binary64,
and lets the evaluation of forces run at the binary32 rate.
At the exact level, the simulation sums the pull of every pair
of a group of bodies, such as a star and its planets
([resolution](../reference/specification/resolution.md),
REFERENCE-MODEL-1).
Rounding to nearest makes the error of each pull
a function of the configuration of the pair alone,
and an orbit that returns to nearly the same configurations
meets nearly the same errors at each turn.
RESOLUTION-16 charges the error of phase
to a budget over a century of the Moon, 1 337 orbits.
In which precision does the exact level evaluate its pulls?

## Decision Drivers

- The phase and the energy of an orbit
  within TOLERANCE-PHASE and TOLERANCE-ENERGY
  over a century of the Moon (RESOLUTION-16).
- The full arithmetic rate where the work is heaviest,
  the hierarchy of a galaxy
  ([ADR 0024](0024-compute-gravity-on-one-spatial-hierarchy-against-direct-summation.md)).
- The same results on the same executable
  ([ADR 0028](0028-make-results-independent-of-scheduling.md)).
- A choice decided by a criterion declared before its run
  ([method](../reference/test-strategy/method.md), VERDICT-1).

## Considered Options

1. Pulls in binary32 rounded to nearest, sums in binary64
2. Pulls in binary32 with keyed stochastic rounding, sums in binary64
3. Pulls in binary64 at the exact level, in binary32 in a galaxy
4. Pulls in binary64 everywhere

## Decision Outcome

Chosen option: "Pulls in binary64 at the exact level,
in binary32 in a galaxy",
because it is the only measured option
whose error of phase stays within TOLERANCE-PHASE
over a century of the Moon,
and the heaviest work keeps the binary32 rate.

The kernel of the exact level takes each separation
from the keys in integers (CELL-2),
converts it to metres by the edge of the frame,
a power of two,
and evaluates each pull and each sum in binary64.
It then removes from every acceleration
their mean weighted by mass parameters.
The state keeps the precision of ADR 0031:
offsets in binary32, rounded stochastically,
and velocities in binary64.

The rule fixed before the measurement
chose binary64 pulls if binary32 pulls failed the century
while binary64 pulls passed everything,
and kept binary32 pulls if they passed everything.
Neither branch applied:
binary32 pulls passed at 100 orbits,
and their phase extrapolated to the century was inconclusive,
which counts as no pass (VERDICT-2) and as no failure.
Binary64 pulls passed everything,
and the decision rests on that measurement.

### Consequences

- Good, because on `two-body-eccentric`
  the error of phase after 100 orbits fell
  from 1.56 × 10⁻² to 2.1 × 10⁻⁴ degree,
  and its extrapolation to the century from up to 1.98 degrees
  to 0.027 degree
  ([test strategy](../reference/test-strategy/architecture.md),
  CRITERION-ARCHITECTURE-21).
- Good, because the change of angular momentum over 100 orbits
  fell from 1.2 × 10⁻⁸ to 4.3 × 10⁻¹⁰
  of the initial sum of μ|r × v|,
  in root mean square over the eight runs
  of CRITERION-ARCHITECTURE-21 on `two-body-eccentric`.
- Good, because a separation in metres stays exact
  far beyond the range of a binary32 number,
  so the kernel no longer depends on the units of the frame.
- Good, because the operations stay those
  that IEEE 754 rounds correctly,
  so the same inputs give the same bits.
- Bad, because a consumer graphics card of compute capability 8.6
  runs binary64 at one sixty-fourth of the binary32 rate
  ([NVIDIA, compute capabilities][nvidia-capabilities]),
  so the exact level suits the processor
  ([ADR 0026](0026-keep-a-complete-processor-path-for-the-physics.md))
  better than the graphics card.
- Bad, because the simulation keeps two kernels of gravity,
  one per precision, with a test for each.

### Confirmation

CRITERION-ARCHITECTURE-21 runs `two-body-eccentric` and `sun-earth`
with binary64 pulls against the binary64 reference,
eight runs from matched seeds:
each error at 100 orbits, and extrapolated to 1 337 orbits,
stays within its tolerance.
Its witnesses fail:
velocities stored in binary32 lose the phase within 100 orbits,
and a run whose initial velocities are scaled by a declared factor
keeps its phase at 100 orbits and loses it at the century.
Binary32 pulls stay in its report as a measurement.

## Pros and Cons of the Options

### Pulls in binary32 rounded to nearest, sums in binary64

- Good, because the pulls run at the binary32 rate.
- Bad, because on `two-body-eccentric`
  the error of phase grew with an exponent of 1.63,
  whose 99 % interval, 1.40 to 1.87,
  straddles the 1.60 at which the century leaves TOLERANCE-PHASE.
- Bad, because the error of each pull depends
  on the configuration alone,
  so an orbit that returns to the same configurations
  accumulates it turn after turn.

### Pulls in binary32 with keyed stochastic rounding, sums in binary64

- Good, because keyed draws would make the errors of two turns
  independent, as for the offsets (ROUNDING-2).
- Bad, because it draws one random number per pair,
  in O(N²) for direct summation,
  where stochastic rounding in software cost
  about six times rounding to nearest per update
  (CRITERION-ARCHITECTURE-23).
- Bad, because no measurement supports it yet
  ([backlog](../backlog.md), BACKLOG-52).

### Pulls in binary64 at the exact level, in binary32 in a galaxy

- Good, because the exact level holds the few bodies
  of the places that the player examines,
  where the pulls cost little against the hierarchy of a galaxy.
- Bad, because the exact level runs at the binary64 rate.

### Pulls in binary64 everywhere

- Good, because one kernel serves every level.
- Bad, because the hierarchy of a galaxy, the heaviest work,
  then runs at one sixty-fourth of the binary32 rate
  on a consumer graphics card
  ([NVIDIA, compute capabilities][nvidia-capabilities]).

## More Information

This decision narrows ADR 0031,
whose storage of the state still holds:
its evaluation of forces at the binary32 rate
now covers the hierarchy of a galaxy, not the exact level.

Revisit if pulls in binary32 with keyed stochastic rounding
hold TOLERANCE-PHASE over a century of the Moon
in CRITERION-ARCHITECTURE-21,
or if the exact level of a stellar system
exceeds its share of the budget of a step.

- [NVIDIA, CUDA programming guide,
  compute capabilities][nvidia-capabilities]

[nvidia-capabilities]: https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/compute-capabilities.html
