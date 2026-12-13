---
status: accepted
date: 2026-12-13
---

# Store the state in single precision, velocities in double precision

## Context and Problem Statement

The simulation integrates millions of bodies,
the 2²¹ stars of the spherical baseline among them,
on four processor cores and a graphics card with 4 GB of memory
([performance](../reference/specification/performance.md)),
at paces from one second per second
to about 99 000 years per second,
with steps that halve level after level
([ADR 0022](0022-advance-the-universe-from-obligation-to-obligation.md)).
A small update added to a large value can vanish in rounding,
a biased rounding makes a conserved quantity drift,
and the error on the phase of an orbit grows faster
than the error on its energy.
In which precision does the simulation keep its state,
and how does it round?

## Decision Drivers

- The full arithmetic rate of the processor and the graphics card
  where the work is heaviest.
- No update lost, however small the step.
- The phase and the energy of an orbit within TOLERANCE-PHASE
  and TOLERANCE-ENERGY over long times.
- The same results on the same executable, as ADR 0028 requires.

## Considered Options

1. Binary64 everywhere
2. Binary32 with rounding to nearest
3. Binary32 state with stochastic rounding, velocities included
4. Binary32 state with stochastic rounding,
   velocities and sums in binary64,
   and a binary64 reference in the tests

## Decision Outcome

Chosen option: "Binary32 state with stochastic rounding,
velocities and sums in binary64,
and a binary64 reference in the tests",
because the offsets of positions and the evaluation of forces
run at the full binary32 rate,
velocities in binary64 keep the phase of an orbit
within its tolerance,
stochastic rounding keeps small updates of the binary32 values,
and keyed draws keep the results reproducible.
The [numerics](../reference/architecture/numerics.md) page
states the rules ROUNDING-1 to ROUNDING-4.

### Consequences

- Good, because a consumer graphics card of compute capability 8.6
  runs binary32 sixty-four times faster than binary64
  ([NVIDIA, compute capabilities][nvidia-capabilities]),
  and the evaluation of forces, the heaviest work, stays in binary32.
- Good, because a 256-bit register of the processor
  holds eight binary32 numbers against four binary64
  ([Rust, `core::arch::x86_64`][rust-x86-64]).
- Good, because velocities in binary64 kept the phase
  of an orbit of eccentricity 0.6 within 0.1 degree
  over 1 000 orbits at a step of one hour,
  in the test of CRITERION-ARCHITECTURE-21
  ([test strategy](../reference/test-strategy/architecture.md)),
  where binary32 velocities lost about 20 degrees in 100 orbits.
- Good, because rounding to nearest stalls for a small enough step,
  while stochastic rounding keeps its global error
  essentially bounded in more than one dimension
  ([Croci and Giles, 2022][croci-giles]).
- Good, because a counter-based generator draws its numbers
  from a key with no shared state
  ([Salmon and others, 2011][random123]),
  so each rounding stays the same in any schedule
  ([ADR 0028](0028-make-results-independent-of-scheduling.md)).
- Good, because sums kept in binary64
  preserve stability when the stored state is binary32
  ([Mixed-precision spectral elements, 2026][mixed-cfd]).
- Bad, because a body takes 48 bytes,
  12 more than with binary32 velocities:
  96 MiB for the 2²¹ stars of the spherical baseline,
  and 47 KiB per thousand bodies that a save keeps
  ([ADR 0030](0030-represent-positions-as-cell-keys-and-single-precision-offsets.md),
  [ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).
- Bad, because random numbers of limited precision
  still let stochastic rounding stall,
  though far less than rounding to nearest
  ([Stagnation in floating-point summation, 2026][stagnation]).
- Bad, because a fast multipole method can reach
  relative force errors of about 10⁻⁷
  ([Dehnen, 2014][dehnen-2014]),
  the size of the binary32 epsilon, 1.19 × 10⁻⁷
  ([Mixed-precision numerics, 2024][survey]),
  so binary32 sets the floor of its accuracy.

### Confirmation

Against the binary64 reference with the same steps,
the error of energy stays within TOLERANCE-ENERGY
and follows a random walk, as Brouwer's law describes
([Rein and Spiegel, 2015][ias15]),
the phase of the relative orbit stays within TOLERANCE-PHASE
after 100 orbits,
and an update far smaller than the binary32 value that it changes
still moves that value
([test strategy](../reference/test-strategy/architecture.md),
CRITERION-ARCHITECTURE-21 and CRITERION-ARCHITECTURE-22).

## Pros and Cons of the Options

### Binary64 everywhere

- Good, because a binary64 number holds 53 significant binary digits
  ([Rust, `f64`][rust-f64]).
- Bad, because it runs at one sixty-fourth of the binary32 rate
  on a consumer graphics card of compute capability 8.6
  ([NVIDIA, compute capabilities][nvidia-capabilities]).

### Binary32 with rounding to nearest

- Good, because it draws no random number
  ([Croci and Giles, 2022][croci-giles]).
- Bad, because rounding to nearest always stalls
  for a small enough step ([Croci and Giles, 2022][croci-giles]).
- Bad, because round-off in binary32 alters the dynamics
  and makes the energy drift
  ([Energy conservation in molecular dynamics, 2012][md-energy]).

### Binary32 state with stochastic rounding, velocities included

- Good, because a body then takes 36 bytes,
  72 MiB for the 2²¹ stars of the spherical baseline
  ([Rust, `f32`][rust-f32]).
- Bad, because velocities in binary32 bring round-off
  into the balance of energy ([TPIC, 2026][tpic]),
  and binary32 forces leave much larger deviations
  in angular momentum than binary64 ones
  ([GENGA on consumer cards, 2023][genga-consumer]).
- Bad, because unbiased rounding still lets the phase error
  grow in n^3/2 steps ([Rein and Spiegel, 2015][ias15]):
  in the test of CRITERION-ARCHITECTURE-21,
  an orbit of eccentricity 0.6 drifted by about 20 degrees
  in 100 orbits, against 1 degree allowed,
  and no step from half an hour to a day held both tolerances
  ([test strategy](../reference/test-strategy/architecture.md)).

## More Information

Stochastic rounding in software cost about six times
rounding to nearest per update on a processor,
in the test of CRITERION-ARCHITECTURE-23.
Unverified: its cost on the graphics card
waits for the qualification machine.

Revisit if a long integration of a galaxy
leaves the energy beyond TOLERANCE-ENERGY with binary64 velocities,
or if a splitting that solves the Kepler motion exactly
lets binary32 velocities hold TOLERANCE-PHASE.

- [Climate change modelling at reduced precision, 2022,
  with stochastic rounding][climate-2022]
- [Croci and Giles, 2022, Effects of round-to-nearest
  and stochastic rounding in the numerical solution
  of the heat equation in low precision][croci-giles]
- [Dehnen, 2014, A fast multipole method
  for stellar dynamics][dehnen-2014]
- [Energy conservation in molecular dynamics simulations
  of classical systems, 2012][md-energy]
- [GENGA on consumer cards, 2023, Speeding up the GENGA
  N-body integrator on consumer-grade graphics cards][genga-consumer]
- [Mixed-precision numerics, 2024,
  survey and perspectives][survey]
- [Mixed-precision spectral elements, 2026,
  a Taylor–Green vortex case][mixed-cfd]
- [NVIDIA, CUDA programming guide,
  compute capabilities][nvidia-capabilities]
- [Rein and Spiegel, 2015, IAS15][ias15]
- [Rust, `core::arch::x86_64`][rust-x86-64]
- [Rust, the primitive type `f32`][rust-f32]
- [Rust, the primitive type `f64`][rust-f64]
- [Salmon and others, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]
- [Stagnation in floating-point summation, 2026,
  analysis and detection][stagnation]
- [TPIC, 2026, energy-conserving space plasma simulations
  on GPU supercomputers][tpic]

[climate-2022]: https://arxiv.org/abs/2207.14598
[croci-giles]: https://arxiv.org/abs/2010.16225
[dehnen-2014]: https://arxiv.org/abs/1405.2255
[genga-consumer]: https://arxiv.org/abs/2309.08217
[ias15]: https://arxiv.org/abs/1409.4779
[md-energy]: https://pubs.aip.org/aip/jcp/article/136/22/224106/190814/Energy-conservation-in-molecular-dynamics
[mixed-cfd]: https://arxiv.org/abs/2608.24348
[nvidia-capabilities]: https://docs.nvidia.com/cuda/cuda-programming-guide/05-appendices/compute-capabilities.html
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[rust-f32]: https://doc.rust-lang.org/std/primitive.f32.html
[rust-f64]: https://doc.rust-lang.org/std/primitive.f64.html
[rust-x86-64]: https://doc.rust-lang.org/core/arch/x86_64/index.html
[stagnation]: https://arxiv.org/abs/2610.10819
[survey]: https://arxiv.org/abs/2412.19322
[tpic]: https://arxiv.org/abs/2611.09624
