---
status: accepted
date: 2026-12-13
---

# Keep a complete processor path for the physics

## Context and Problem Statement

The qualification machine has four processor cores
and a graphics card with 4 GB of memory,
and the simulation advances the physics on the processor cores
without the graphics card
([PERFORMANCE-1](../reference/specification/performance.md)).
Positions and the evaluation of forces live in binary32
([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)),
the precision in which a graphics card computes at its full rate.
The graphics card first draws the galaxy,
yet it could also evaluate gravity,
the costliest part of the physics.
A logical device of Vulkan can be lost at any moment.
Where does the physics run?

## Decision Drivers

- The physics runs without the graphics card.
- A lost device never loses a committed fact.
- Every path meets the same tolerances.
- The graphics card keeps its first task, drawing.

## Considered Options

1. The processor alone
2. The physics resident on the graphics card
3. A complete path on the processor,
   with the graphics card evaluating the accelerations
   that a measurement admits, behind a driven port

## Decision Outcome

Chosen option: "A complete path on the processor,
with the graphics card evaluating the accelerations
that a measurement admits, behind a driven port",
because it meets PERFORMANCE-1,
keeps every committed fact when the device is lost,
and lets the graphics card help only where a measurement
at matched accuracy shows a gain over the whole session.
The domain of the simulation computes the accelerations
on the processor,
and the application of the simulation calls the driven port
`for-evaluating-accelerations` where a measurement admits the card
([modules](../reference/architecture/modules.md)).
Integration, detection of contacts, choice of representations,
chronicle and saves always run on the processor.

### Consequences

- Good, because a lost device cannot return to a usable state
  ([Vulkan, lost device][vulkan-lost]),
  and the simulation then reruns the interval on the processor
  from the last committed revision
  ([REVISION-2](../reference/architecture/revisions.md)).
- Good, because a test double replaces the graphics card in the tests
  ([PORT-1](../reference/architecture/template.md)).
- Good, because in binary32 a consumer graphics card
  of compute capability 8.6 computes sixty-four times faster
  than in binary64
  ([NVIDIA, compute capabilities][nvidia-capabilities]),
  so the card can take the evaluation of gravity.
- Good, because a tree code that runs entirely
  on the graphics card reaches a speed-up of more than 20
  over a tuned code on the processor
  ([Bédorf, Gaburov and Portegies Zwart, 2012][bonsai]).
- Bad, because two realisations of the evaluation
  have to stay within the same tolerances
  ([GALAXY-7](../reference/specification/galaxy.md)).
- Bad, because only a measurement of the whole session,
  transfers included, can admit a computation on the graphics card
  ([PERFORMANCE-3](../reference/specification/performance.md)).

### Confirmation

With the graphics card absent or lost,
the `unattended` configuration advances the same universe
to the same revisions within the tolerances.

## Pros and Cons of the Options

### The processor alone

- Good, because one realisation besides the test double
  meets PORT-1 with the fewest packages
  ([template](../reference/architecture/template.md)).
- Bad, because the graphics card then stays idle for the physics,
  where current codes run the whole N-body computation on it
  ([JZ-FMM, 2026][jz-fmm]).

### The physics resident on the graphics card

- Good, because current N-body codes run the fast multipole method
  natively on the graphics card ([JZ-FMM, 2026][jz-fmm]),
  with no transfer between two steps.
- Good, because the bodies that the simulation integrates fit on the card:
  the 2²¹ stars of the spherical baseline, at 48 bytes per body,
  take 96 MiB of the 2 GiB that PERFORMANCE-11 allows the card,
  and the galaxy is generated rather than stored
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md),
  [performance](../reference/specification/performance.md)).
- Bad, because the resources of a lost device become undefined
  ([Vulkan, lost device][vulkan-lost]),
  and a resident state would vanish with them.

## More Information

- [Bédorf, Gaburov and Portegies Zwart, 2012,
  A sparse octree gravitational N-body code
  that runs entirely on the GPU processor][bonsai]
- [JZ-FMM, 2026, GPU-native N-body simulations
  with the fast multipole method][jz-fmm]
- [NVIDIA, CUDA programming guide,
  compute capabilities][nvidia-capabilities]
- [Vulkan, devices and queues, lost device][vulkan-lost]

[bonsai]: https://arxiv.org/abs/1106.1900
[jz-fmm]: https://arxiv.org/html/2609.09307
[nvidia-capabilities]: https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/compute-capabilities.html
[vulkan-lost]: https://docs.vulkan.org/spec/latest/chapters/devsandqueues.html
