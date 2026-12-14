# Numerics

This page states how the simulation represents a position,
divides its time into steps and rounds its numbers.
[ADR 0030](../../decisions/0030-represent-positions-as-cell-keys-and-single-precision-offsets.md)
chooses the representation of positions,
[ADR 0031](../../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md)
chooses the precision and the rounding,
[ADR 0039](../../decisions/0039-evaluate-the-pulls-of-the-exact-level-in-double-precision.md)
the precision of the pulls of the exact level,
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
A recipe chooses the edge of each frame from the scale of its contents,
with a margin under that maximum:
the Sun and a planet 1 au apart take leaves of 2²⁰ m,
16 times below 2²⁴ m,
so an offset resolves 1/16 m
and the frame spans about 7.3 au on either side of its origin.
A fixture in natural units scales CELL-3
by the ratio of its unit of length to the length that it stands for,
then keeps the same margin.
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
| CELL-2 | The simulation MUST compute the difference of two positions from their keys in integers before it converts the difference to a floating-point number. | [Ishiyama, Fukushige and Makino, 2009][greem] |
| CELL-3 | A body held to TOLERANCE-POSITION MUST lie in a cell whose edge does not exceed 2²⁴ m. | [Rust, `f32`][rust-f32] |
| CELL-4 | A body that leaves its cell MUST change its key and its offset at one date, by an exact subtraction of whole edges. | [Goldberg, 1991][goldberg] |

## Forces

The reference model of gravity sums the pull of every pair
on positions in metres in binary64
([gravity](../specification/gravity.md)),
and the tests compare the stored state with it (ROUNDING-4).
The kernel of the exact level evaluates the same sum
on the stored state, in binary64
([ADR 0039](../../decisions/0039-evaluate-the-pulls-of-the-exact-level-in-double-precision.md)):

```text
d   = r_j − r_i                from the keys in integers (CELL-2), in edges,
                               then in metres by the edge, a power of two
a_i = Σ μ_j d / |d|³           each pull and each sum in binary64
a_i ← a_i − Σ μ_j a_j / Σ μ_j  in binary64, skipped when Σ μ_j = 0
```

The two pulls of one pair round apart,
by about 2⁻⁵³ of each pull,
so the momentum of the group would drift at each step.
The last line restores it in O(N):
it subtracts from every acceleration
their mean weighted by mass parameters.
A group whose mass parameters sum to zero has no barycentre
([SAMPLING-4](../test-strategy/method.md)),
and keeps its accelerations.
The angular momentum keeps no such correction:
the stochastic rounding of the offsets (ROUNDING-2)
moves each position without its velocity,
and TOLERANCE-ANGULAR-MOMENTUM bounds the walk that follows
([gravity](../specification/gravity.md)).

The hierarchy of a galaxy evaluates its pulls in binary32
([ADR 0024](../../decisions/0024-compute-gravity-on-one-spatial-hierarchy-against-direct-summation.md)),
in the units of the frame of the bodies,
where binary32 neither overflows nor loses the bits of a difference:

```text
d   = (r_j − r_i) / edge      from the keys in integers (CELL-2), then binary32
μ'  = μ × edge⁻³              exact, a power of two, in binary32
a_i = edge × Σ μ'_j d / |d|³  each pull in binary32, each sum in binary64
```

A separation inside a frame stays below 2²¹ √3 edges,
so |d|³ stays below 2⁶⁶,
far from the largest binary32 number, about 2¹²⁸.
A product by a power of two is exact while its result stays normal,
and the kernel refuses a group
whose mass parameter would leave the normal binary32 numbers
in the units of its frame:
in a frame of 2²⁴ m, a mass parameter below about 5.6 × 10⁻¹⁷ m³ s⁻²,
about a milligram.
Rounding to nearest makes the error of each binary32 pull
a function of the configuration of its pair alone,
so an orbit that returns to nearly the same configurations
meets nearly the same errors at each turn:
on `two-body-eccentric`, binary32 pulls left the phase
of a century of the Moon undecided against TOLERANCE-PHASE
([test strategy](../test-strategy/architecture.md),
CRITERION-ARCHITECTURE-21).

The kernel of gravity and the choice of the step
use only the operations that IEEE 754 rounds correctly:
addition, subtraction, multiplication, division and the square root.
The same inputs then give the same bits wherever the program runs
([ADR 0028](../../decisions/0028-make-results-independent-of-scheduling.md)),
whereas Rust leaves the precision
of `powi`, `powf` and `cbrt` unspecified
([Rust, `f64`][rust-f64]).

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

Until the step levels exist,
one shared step serves every body of a run,
and kick-drift-kick advances them:
half a kick with the accelerations at the start of the step,
a drift over the whole step,
and half a kick with the accelerations at its end,
which the next step reuses,
so each step evaluates the forces once.
The same scheme, with the same steps,
advances the stored state and the reference in binary64.
A step is given as an exponent k over the unit of the date,
and lasts the unit times 2ᵏ, exactly.
A fixture in natural units takes a unit of the date of its own,
such as 2π/2²⁰ of its unit of time for an orbit of period 2π,
so that an orbit lasts 2²⁰ units.

The step is chosen at the start of the run and then kept,
so the scheme stays symmetric in time:
the largest power of two of the unit not above η τ,
where τ is the shortest dynamical time of the pairs at the start.

```text
τ = min over the pairs of √(r³ / (μ_i + μ_j))
η = 2⁻⁹
```

Kick-drift-kick keeps a modified energy
that differs from the energy by Δt² H₂ + O(Δt⁴)
([Hairer, Lubich and Wanner, 2003][hairer]),
with H₂ = ∇²U(v, v)/12 − |∇U|²/24 per unit of reduced mass.
On a Kepler orbit of eccentricity e,
the energy then departs from its initial value
by at most about η² (1 + 2e) / (12 (1 − e)):
1.8 × 10⁻⁶ at e = 0.6, within TOLERANCE-ENERGY up to e ≈ 0.9.
CRITERION-GRAVITY-1 and CRITERION-GRAVITY-2
measure the energy and the period
at the steps that this choice gives
([test strategy](../test-strategy/gravity-and-collision.md)).

## Rounding

| Identifier | Rule | Basis |
| --- | --- | --- |
| ROUNDING-1 | The simulation MUST store its state in binary32, its velocities in binary64, and its keys and dates as integers. | [ADR 0031](../../decisions/0031-store-the-state-in-single-precision-velocities-in-double-precision.md) |
| ROUNDING-2 | Each update of a binary32 value of the state MUST round stochastically, with a draw computed from the key of its subject and the date. | [Croci and Giles, 2022][croci-giles]; [Salmon and others, 2011][random123] |
| ROUNDING-3 | A sum of many contributions MUST accumulate in binary64. | [Mixed-precision spectral elements, 2026][mixed-cfd] |
| ROUNDING-4 | The tests MUST compare the state that the simulation stores and each computation in binary32 with a reference in binary64. | [Rein and Spiegel, 2015][ias15] |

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

A drift draws with the date at its end,
and its draw index is the rank of the update at that date:
0 for the first, then 1, 2 and so on.
With one shared step of at least one unit,
every drift is the first update at its date, of index 0.
The integrator refuses an update
whose date and draw index do not follow those of the previous update,
since it would draw again the words of an earlier update
or leave a rank undrawn.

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
- [Hairer, Lubich and Wanner, 2003,
  Geometric numerical integration
  illustrated by the Störmer–Verlet method][hairer]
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
- [Rust, the primitive type `f64`][rust-f64]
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
[hairer]: https://doi.org/10.1017/S0962492902000144
[ias15]: https://arxiv.org/abs/1409.4779
[makino-2006]: https://arxiv.org/abs/astro-ph/0604371
[mikaitis]: https://arxiv.org/abs/2001.01501
[mixed-cfd]: https://arxiv.org/abs/2608.24348
[pelupessy]: https://arxiv.org/abs/1205.5668
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[rust-f32]: https://doc.rust-lang.org/std/primitive.f32.html
[rust-f64]: https://doc.rust-lang.org/std/primitive.f64.html
[splitmix]: https://doi.org/10.1145/2714064.2660195
[stagnation]: https://arxiv.org/abs/2610.10819
[tpic]: https://arxiv.org/abs/2611.09624
