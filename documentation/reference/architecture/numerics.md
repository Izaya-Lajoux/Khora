# Numerics

This page states how the simulation represents a position,
divides its time into steps and rounds its numbers.
[ADR 0030](../../decisions/0030-represent-positions-as-cell-keys-and-single-precision-offsets.md)
chooses the representation of positions,
[ADR 0031](../../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md)
chooses the precision and the rounding,
and [ADR 0022](../../decisions/0022-advance-the-universe-from-obligation-to-obligation.md)
chooses the steps.
The [glossary](../glossary.md) defines every term of this page.
The [bibliography](../bibliography.md) ranks its sources.

## Positions

Each container places its contents in its own reference frame
([POSITION-1](../specification/universe.md)).
Inside each reference frame, an octree divides space
into eight equal cubes at each level
([Bédorf, Gaburov and Portegies Zwart, 2012][bedorf]).
A position is a cell of that octree and an offset inside the cell.

```text
position = (frame, key, offset)
key      : integer that holds the indices of the cell on the three axes
index    : 0 to 2²¹ − 1 on each axis, the origin of the frame at 2²⁰
offset   : three binary32 numbers in [0, 1), in units of the cell edge
edge     = 2ᵉ m for the leaf cells of a frame, e ≤ 24
step     ≤ edge × 2⁻²⁴
```

A binary32 number holds 24 significant binary digits
([Rust, `f32`][rust-f32]),
so an offset resolves at least 2⁻²⁴ of the edge of its cell,
whatever the size of the universe
([TPIC, 2026][tpic]).
The same representation in a cosmological code
gains 9 to 10 binary digits over a single binary32 coordinate
([Abacus, 2021][abacus]).
A 64-bit key holds 21 levels on each of the three axes.

The octree of each frame has 21 levels,
so a frame spans 2²¹ leaf cells on each axis.
Each frame chooses the edge of its leaf cells, a power of two metres.
CELL-3 sets the largest edge of a frame that holds bodies,
not the edge that each frame takes:
the store of bodies refuses a frame beyond it,
and a frame that holds frames does not.
The key interleaves the bits of the three indices
into a Morton code of 63 bits,
with the bit of x lowest in each group of three
([Baert, 2013][baert]).
The node of the octree that holds a cell at a level
is then a prefix of its key,
and the sequence of the keys is the Z-order of the octree.
The origin of a frame lies at the corner
that the eight octants of the root share,
so the frame spans 2²⁰ edges on either side of its origin,
and a body at the origin straddles the first division of the octree.
A frame lies at a position in the frame of its parent,
so a system moves by whole cells of its parent in integers.

A drift adds the displacement to the offset in binary64,
moves the key by the whole edges of the sum in integers,
and rounds the remainder into the offset.
The remainder of a sum at or above 0 is exact;
below 0, it may round in binary64
by at most 2⁻⁵³ of the edge,
which is below the floor of the stochastic rounding.
A remainder that rounds to 1 carries one edge more
with an offset of 0,
so the offset stays in [0, 1).

| Edge of the cell | Step of the offset |
| --- | --- |
| 1 km | 0.06 mm |
| 1 000 km | 6 cm |
| 2²⁴ m, about 16 800 km | 1 m, the limit of TOLERANCE-POSITION |
| 1 au | 9 km |
| 10²¹ m | 6 × 10¹³ m |

| Identifier | Rule | Basis |
| --- | --- | --- |
| CELL-1 | The simulation MUST store a position as the key of a cell of the octree of its container and an offset in binary32 inside that cell. | [ADR 0030](../../decisions/0030-represent-positions-as-cell-keys-and-single-precision-offsets.md) |
| CELL-2 | The simulation MUST compute the difference of two positions from their keys in integers before it converts the difference to binary32. | [Ishiyama, Fukushige and Makino, 2009][greem] |
| CELL-3 | A body held to TOLERANCE-POSITION MUST lie in a cell whose edge does not exceed 2²⁴ m. | [Rust, `f32`][rust-f32] |
| CELL-4 | A body that leaves its cell MUST change its key and its offset at one date, by an exact subtraction of whole edges. | [Goldberg, 1991][goldberg] |

## Steps

The date counts whole units of the universe
([TIMELINE-2](../specification/universe.md)).
Inside an interval, each body takes a step level k,
and its step lasts the longest step divided by 2ᵏ
([Makino and others, 2006][makino-2006]).
A level evolves with its own part of the Hamiltonian,
so that the interactions between levels conserve momentum
and angular momentum to machine precision
([Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]).
A reference frame sub-cycles inside the step of its parent,
and the field of the parent acts on it from outside,
as for a star cluster inside its galaxy
([Fujii and others, 2007][bridge]).

```text
Δt(k)      = Δt_max / 2ᵏ
Δt_max     = 2ᵐ units of the date, m ≥ 0
date(n, k) = n × Δt(k), exact in integers for k ≤ m
```

| Identifier | Rule | Basis |
| --- | --- | --- |
| STEP-1 | Every step MUST last a power of two of the unit of the date. | [Makino and others, 2006][makino-2006] |
| STEP-2 | The simulation MUST evolve the bodies of each step level with their own part of the Hamiltonian. | [Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]; [Springel and others, 2021][gadget-4] |
| STEP-3 | The step level of a body MUST follow a criterion symmetrised in time. | [Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy]; [Makino and others, 2006][makino-2006] |
| STEP-4 | A reference frame MUST receive the field of its parent as an external field over each step of the parent. | [Fujii and others, 2007][bridge] |

## Rounding

| Identifier | Rule | Basis |
| --- | --- | --- |
| ROUNDING-1 | The simulation MUST store its state in binary32, its velocities in binary64, and its keys and dates as integers. | [ADR 0031](../../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md) |
| ROUNDING-2 | Each update of a binary32 value of the state MUST round stochastically, with a draw computed from the key of its subject and the date. | [Croci and Giles, 2022][croci-giles]; [Salmon and others, 2011][random123] |
| ROUNDING-3 | A sum of many contributions MUST accumulate in binary64. | [Mixed-precision spectral elements, 2026][mixed-cfd] |
| ROUNDING-4 | The tests MUST compare each computation in binary32 with a reference in binary64. | [Rein and Spiegel, 2015][ias15] |

Rounding to nearest stalls an update that is small enough
against the value that it changes,
while stochastic rounding keeps its global error
essentially bounded in more than one dimension
([Croci and Giles, 2022][croci-giles]).
When every rounding is unbiased,
the error of a conserved quantity grows like a random walk,
in n^1/2 steps, and the phase of an orbit in n^3/2:
Brouwer's law, which ROUNDING-4 takes as its target
([Rein and Spiegel, 2015][ias15]).
In n^3/2, a binary32 velocity loses the phase of an orbit
long before its energy,
so velocities stay in binary64
([ADR 0031](../../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md)).

The stochastic rounding from binary64 to binary32
works on the integer bits of the two formats.
It adds a random integer of 29 bits
to the 29 bits of the fraction that binary32 discards,
then keeps the bits above them
([Mikaitis, 2020][mikaitis]).
A value rounds up with the probability
of its discarded bits over 2²⁹,
which makes the expected result exact
([Connolly, Higham and Mary, 2021][connolly]),
and a carry out of the fraction raises the exponent.
The rounding takes no floating-point operation,
so the graphics card can reproduce it bit for bit.
An increment below 2⁻²⁹ of the gap between two binary32 numbers
never moves the value:
the 29 random bits set that floor
([Stagnation in floating-point summation, 2026][stagnation]).

Each draw comes from the counter-based generator Philox4x32-10
([Salmon and others, 2011][random123]).

```text
key of Philox = mix(mix(mix(seed) ⊕ purpose) ⊕ draw index), 64 bits
counter       = (persistent identifier, date), 64 bits each
draw          = Philox4x32-10(counter, key of Philox): one word per axis, one spare
mix           = SplitMix64
```

The seed is the seed of the universe,
the purpose of the draw names what it rounds,
such as the offset of a position after a drift,
and the draw index tells apart several updates
of one subject at one date,
as when a frame sub-cycles inside the step of its parent (STEP-4).
SplitMix64 mixes the three into the key of Philox
([Steele, Lea and Flood, 2014][splitmix]).
This layout belongs to the generator,
and its version changes with it
([ADR 0032](../../decisions/0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)):
a wider date, for example, would change every draw.

Unverified: the cost of stochastic rounding in software
on the graphics card waits for the qualification machine.

## References

- [Abacus, 2021, The Abacus cosmological N-body code][abacus]
- [Baert, 2013, Morton encoding/decoding
  through bit interleaving][baert]
- [Bédorf, Gaburov and Portegies Zwart, 2012,
  A sparse octree gravitational N-body code
  that runs entirely on the GPU processor][bedorf]
- [Connolly, Higham and Mary, 2021,
  Stochastic rounding and its probabilistic
  backward error analysis][connolly]
- [Croci and Giles, 2022, Effects of round-to-nearest
  and stochastic rounding in the numerical solution
  of the heat equation in low precision][croci-giles]
- [Fujii and others, 2007, BRIDGE][bridge]
- [Goldberg, 1991, What Every Computer Scientist Should Know
  About Floating-Point Arithmetic][goldberg]
- [Ishiyama, Fukushige and Makino, 2009, GreeM][greem]
- [Makino and others, 2006, A time-symmetric
  block time-step algorithm for N-body simulations][makino-2006]
- [Mikaitis, 2020, Stochastic rounding:
  algorithms and hardware accelerator][mikaitis]
- [Mixed-precision spectral elements, 2026,
  a Taylor–Green vortex case][mixed-cfd]
- [Pelupessy, Jänes and Portegies Zwart, 2012,
  N-body integrators with individual time steps
  from hierarchical splitting][pelupessy]
- [Rein and Spiegel, 2015, IAS15][ias15]
- [Rust, the primitive type `f32`][rust-f32]
- [Salmon and others, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]
- [Springel and others, 2021, Simulating cosmic structure
  formation with the GADGET-4 code][gadget-4]
- [Stagnation in floating-point summation, 2026,
  analysis and detection][stagnation]
- [Steele, Lea and Flood, 2014,
  Fast splittable pseudorandom number generators][splitmix]
- [TPIC, 2026, energy-conserving space plasma simulations
  on GPU supercomputers][tpic]

[abacus]: https://arxiv.org/abs/2110.11392
[baert]: https://www.forceflow.be/2013/10/07/morton-encodingdecoding-through-bit-interleaving-implementations/
[bedorf]: https://arxiv.org/abs/1106.1900
[bridge]: https://arxiv.org/abs/0706.2059
[connolly]: https://doi.org/10.1137/20M1334796
[croci-giles]: https://arxiv.org/abs/2010.16225
[gadget-4]: https://arxiv.org/abs/2010.03567
[goldberg]: https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html
[greem]: https://arxiv.org/abs/0910.0121
[ias15]: https://arxiv.org/abs/1409.4779
[makino-2006]: https://arxiv.org/abs/astro-ph/0604371
[mikaitis]: https://arxiv.org/abs/2001.01501
[mixed-cfd]: https://arxiv.org/abs/2608.24348
[pelupessy]: https://arxiv.org/abs/1205.5668
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[rust-f32]: https://doc.rust-lang.org/std/primitive.f32.html
[splitmix]: https://doi.org/10.1145/2714064.2660195
[stagnation]: https://arxiv.org/abs/2610.10819
[tpic]: https://arxiv.org/abs/2611.09624
