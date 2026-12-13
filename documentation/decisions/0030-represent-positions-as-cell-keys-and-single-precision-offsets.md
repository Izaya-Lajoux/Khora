---
status: accepted
date: 2026-12-13
---

# Represent positions as cell keys and single-precision offsets

## Context and Problem Statement

Each container places its contents in its own reference frame
([POSITION-1](../reference/specification/universe.md)),
from a region of a planet up to the universe.
Every body stays placed to the metre
in the reference frame of its container
([TOLERANCE-POSITION](../reference/specification/universe.md)),
and positions live in binary32
([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)).
How does a reference frame hold a position?

## Decision Drivers

- A precision that does not depend on the size of the frame.
- An exact passage from one region of a frame to the next.
- Arithmetic in binary32 on the processor and the graphics card.
- One spatial structure for positions, gravity and queries.

## Considered Options

1. Binary64 coordinates in each frame
2. Binary32 coordinates in each frame
3. Tiles of one fixed edge, with binary32 offsets
4. An octree in each frame, with an integer cell key
   and a binary32 offset
5. Integer coordinates alone

## Decision Outcome

Chosen option: "An octree in each frame, with an integer cell key
and a binary32 offset",
because the offset resolves a fixed fraction of its cell
whatever the size of the frame,
the key changes in exact integers,
and the octree is the hierarchy that gravity walks.
The [numerics](../reference/architecture/numerics.md) page
states the rules CELL-1 to CELL-4.
The columns of the bodies follow the sequence of their cell keys,
so bodies near in space are near in memory.

### Consequences

- Good, because a binary32 offset in [0, 1) of its cell
  resolves at least 2⁻²⁴ of the edge,
  independently of the size of the domain ([TPIC, 2026][tpic]).
- Good, because offsets from the centres of cells
  give a cosmological code 9 to 10 binary digits
  beyond the 24 of a binary32 number ([Abacus, 2021][abacus]).
- Good, because a difference computed from the keys first
  avoids the large round-off that a conversion before subtraction
  produces ([Ishiyama, Fukushige and Makino, 2009][greem]).
- Good, because subtracting a whole edge from an offset in [1, 2)
  is exact ([Goldberg, 1991][goldberg]),
  so a body that crosses a boundary loses no bit.
- Good, because the octree serves as the spatial hierarchy
  of gravity
  ([ADR 0024](0024-compute-gravity-on-one-spatial-hierarchy-against-direct-summation.md)).
- Good, because a frame attached to any container
  can be the reference of a view,
  as a dynamically assigned frame of reference keeps
  the highest precision for the object in focus
  ([Axelsson and others, 2017][axelsson]).
- Bad, because a body held to the metre
  has to lie in a cell whose edge stays at or below 2²⁴ m
  ([Rust, `f32`][rust-f32]).
- Bad, because every computation between two cells
  first subtracts their keys in integers
  ([numerics](../reference/architecture/numerics.md)).

- Good, because a tree is walked far more efficiently
  by a group of nearby bodies than by one body at a time,
  and tree codes sort their bodies along a space-filling curve
  to form those groups
  ([Bédorf and Portegies Zwart, 2014][bedorf-2014]).
- Bad, because each step sorts again the bodies that changed cell,
  a cost that the layouts of CRITERION-PERFORMANCE-18 measure
  ([test strategy](../reference/test-strategy/performance.md)).

### Confirmation

A body 10 light-years from the origin keeps its position
to the metre over the tests of TOLERANCE-POSITION,
and a body moved across a boundary and back
returns to the same bits.

## Pros and Cons of the Options

### Binary64 coordinates in each frame

- Good, because a binary64 number holds 53 significant binary digits
  ([Rust, `f64`][rust-f64]).
- Bad, because a consumer graphics card of compute capability 8.6
  runs binary64 at one sixty-fourth of the binary32 rate
  ([NVIDIA, compute capabilities][nvidia-capabilities]).

### Binary32 coordinates in each frame

- Good, because it is the simplest representation
  in binary32 ([Rust, `f32`][rust-f32]).
- Bad, because a binary32 number holds 24 significant binary digits
  ([Rust, `f32`][rust-f32]),
  so two consecutive values lie 2²⁰ m, about 1 050 km, apart
  at 10¹³ m from the origin of a frame.

### Tiles of one fixed edge, with binary32 offsets

- Good, because the index of a tile follows from a division
  ([TPIC, 2026][tpic]).
- Bad, because one edge serves every scale:
  an edge of 2²⁴ m cuts a frame of 10²¹ m
  into about 6 × 10¹³ tiles per axis,
  where an octree divides only where bodies lie
  ([Bédorf, Gaburov and Portegies Zwart, 2012][bedorf]).

### Integer coordinates alone

- Good, because integer coordinates give one precision
  everywhere in the frame, as in GADGET-4
  ([GADGET-4, integer positions][gadget-4-integer]).
- Bad, because three 64-bit integers take 24 bytes per position,
  against 20 for a key and three binary32 offsets,
  and every computation converts them to floating point
  ([GADGET-4, integer positions][gadget-4-integer]).

## More Information

A body takes 48 bytes:
a key of 8 bytes, three binary32 offsets,
three binary64 velocities and a binary32 mass.
The galaxy is generated, not stored
([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)),
so this size counts for the bodies that the simulation integrates
and for the bodies that a save keeps.

Revisit if a measurement shows that a body crossing boundaries
costs more than the precision that the cells save.

- [Abacus, 2021, The Abacus cosmological N-body code][abacus]
- [Axelsson and others, 2017, Dynamic Scene Graph:
  enabling scaling, positioning, and navigation
  in the universe][axelsson]
- [Bédorf, Gaburov and Portegies Zwart, 2012,
  A sparse octree gravitational N-body code
  that runs entirely on the GPU processor][bedorf]
- [Bédorf and Portegies Zwart, 2014,
  Computational gravitational dynamics
  with modern numerical accelerators][bedorf-2014]
- [GADGET-4, conversion between integer coordinates
  and floating-point positions][gadget-4-integer]
- [Goldberg, 1991, What Every Computer Scientist Should Know
  About Floating-Point Arithmetic][goldberg]
- [Ishiyama, Fukushige and Makino, 2009, GreeM][greem]
- [NVIDIA, CUDA programming guide,
  compute capabilities][nvidia-capabilities]
- [Rust, the primitive type `f32`][rust-f32]
- [Rust, the primitive type `f64`][rust-f64]
- [TPIC, 2026, energy-conserving space plasma simulations
  on GPU supercomputers][tpic]

[abacus]: https://arxiv.org/abs/2110.11392
[axelsson]: https://doi.org/10.1111/cgf.13202
[bedorf-2014]: https://arxiv.org/abs/1409.5474
[bedorf]: https://arxiv.org/abs/1106.1900
[gadget-4-integer]: https://wwwmpa.mpa-garching.mpg.de/gadget4/doxygen/intposconvert_8h.html
[goldberg]: https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html
[greem]: https://arxiv.org/abs/0910.0121
[nvidia-capabilities]: https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/compute-capabilities.html
[rust-f32]: https://doc.rust-lang.org/std/primitive.f32.html
[rust-f64]: https://doc.rust-lang.org/std/primitive.f64.html
[tpic]: https://arxiv.org/abs/2611.09624
