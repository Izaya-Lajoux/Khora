---
status: accepted
date: 2026-12-13
---

# Compute gravity on one spatial hierarchy against direct summation

## Context and Problem Statement

The production galaxy holds 300 million represented bodies
([PERFORMANCE-4](../reference/specification/performance.md)),
whose motion is generated from their keys
([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)),
and the explicit bodies, the spherical baseline
and the runs that check the generators feel their field.
The ordinary global computation of gravity
aims at O(N log N) or less in the number of numerical sources
([PERFORMANCE-13](../reference/specification/performance.md)).
Direct summation is the reference model of gravity
([GRAVITY-1](../reference/specification/gravity.md)),
but with 2²¹ sources one full evaluation
already sums 2 199 022 206 976 pairs.
The same spatial structure also serves the search for contacts
and the questions of the view.
How does the simulation compute the field of gravity?

## Decision Drivers

- The tolerances of the galaxy at matched accuracy
  ([GALAXY-7](../reference/specification/galaxy.md)).
- Conservation of momentum.
- One spatial structure for forces, contacts and queries.
- A reference that shares no shortcut with the fast path.

## Considered Options

1. Direct summation everywhere
2. One spatial hierarchy, walked first as a Barnes–Hut tree,
   with the fast multipole method as its contender at matched error,
   against direct summation as reference
3. The fast multipole method alone
4. A particle mesh or a tree with a particle mesh

## Decision Outcome

Chosen option: "One spatial hierarchy, walked first as a Barnes–Hut tree,
with the fast multipole method as its contender at matched error,
against direct summation as reference",
because the tree reaches O(N log N) with the simplest walk,
the fast multipole method reuses the same hierarchy,
and which of the two wins depends on the accuracy asked for,
which a benchmark at matched error settles.

### Consequences

- Good, because a tree of cubic cells, each divided into eight,
  computes the forces in N log N operations
  ([Barnes and Hut, 1986][barnes-hut]).
- Good, because the same hierarchy carries mutual interactions
  between cells for the fast multipole method
  ([Dehnen, 2002][dehnen-2002]).
- Good, because direct summation stays the reference
  that every faster path answers to
  ([galaxy](../reference/specification/galaxy.md)),
  computed in binary64 in the tests
  ([ROUNDING-4](../reference/architecture/numerics.md)).
- Good, because the octree of each reference frame
  that holds the positions is the hierarchy that the walk uses
  ([ADR 0030](0030-represent-positions-as-cell-keys-and-single-precision-offsets.md)).
- Bad, because a one-sided walk of the tree
  does not satisfy the third law of Newton by construction,
  which symmetric interactions between cells do
  ([Dehnen, 2000][dehnen-2000]).
- Bad, because the faster method depends on the accuracy:
  a hierarchical code of order N beats an adaptive multipole method
  at four digits, and loses above six
  ([Yokota and Barba, 2011][yokota-barba]),
  so the choice waits for a benchmark at matched error.
- Bad, because the fast multipole method can reach
  relative force errors of about 10⁻⁷ ([Dehnen, 2014][dehnen-2014]),
  near the binary32 epsilon
  ([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)),
  so in binary32 its accuracy meets a floor
  that the tree, with its larger errors, does not reach.

### Confirmation

On the same states, the default solver meets
the tolerances of GALAXY-7 against direct summation,
and the benchmark publishes the time per orbit of each candidate
at the same error.

## Pros and Cons of the Options

### Direct summation everywhere

- Good, because it computes every pair exactly
  ([GRAVITY-1](../reference/specification/gravity.md)).
- Bad, because its work grows as N²
  ([Barnes and Hut, 1986][barnes-hut]).

### The fast multipole method alone

- Good, because it evaluates all interactions
  in work proportional to N ([Greengard and Rokhlin, 1987][fmm]).
- Good, because symmetric interactions between cells
  conserve momentum ([Dehnen, 2002][dehnen-2002]).
- Bad, because its expansions, translations and lists of interactions
  make the first implementation longer,
  and its advantage depends on the accuracy
  ([Yokota and Barba, 2011][yokota-barba]).

### A particle mesh or a tree with a particle mesh

- Good, because Fourier methods on a mesh
  speed up the forces of long range
  ([Springel and others, 2021][gadget-4]).
- Bad, because the mesh covers the whole domain of the computation
  ([Springel and others, 2021][gadget-4]),
  while a galaxy of Khôra floats in a large empty space.

## More Information

[Springel and others, 2021][gadget-4]
offer the fast multipole method beside a one-sided tree
and compare them at the error that each reaches.

- [Barnes and Hut, 1986, A hierarchical O(N log N)
  force-calculation algorithm][barnes-hut]
- [Dehnen, 2000, A very fast and momentum-conserving
  tree code][dehnen-2000]
- [Dehnen, 2002, A hierarchical O(N)
  force calculation algorithm][dehnen-2002]
- [Dehnen, 2014, A fast multipole method
  for stellar dynamics][dehnen-2014]
- [Greengard and Rokhlin, 1987,
  A fast algorithm for particle simulations][fmm]
- [Springel and others, 2021,
  Simulating cosmic structure formation with the GADGET-4 code][gadget-4]
- [Yokota and Barba, 2011,
  History of direct N-body simulation][yokota-barba]

[barnes-hut]: https://www.nature.com/articles/324446a0
[dehnen-2000]: https://arxiv.org/html/astro-ph/0003209
[dehnen-2002]: https://arxiv.org/abs/astro-ph/0202512
[dehnen-2014]: https://arxiv.org/abs/1405.2255
[fmm]: https://doi.org/10.1016/0021-9991(87)90140-9
[gadget-4]: https://arxiv.org/pdf/2010.03567
[yokota-barba]: https://arxiv.org/html/1108.5815
