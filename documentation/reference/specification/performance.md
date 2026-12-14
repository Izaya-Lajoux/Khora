# Performance

This page states the qualification machine,
the scenarios that qualification runs,
and the objectives of cost that it checks.

## Qualification machine

The qualification machine is the development machine of the author,
held to four processor cores, 16 GB of memory
and 4 GB of memory on its graphics card.
These sizes leave the speed of computation,
the support of double precision and the bandwidth open,
so each result records the actual hardware.

| Identifier | Rule | Example |
| --- | --- | --- |
| PERFORMANCE-1 | The simulation MUST be able to advance the physics on the four processor cores of the qualification machine, without the graphics card. | A failed submission to the graphics card leaves the physics running on the processor. |
| PERFORMANCE-2 | Each qualification result MUST record the exact models of the processor, the graphics card and the storage, the memory channels, the operating system, the driver, the size of the display, the compiler options, the clock frequencies, the thermal state, and how the machine was held to each size of the qualification machine. | The record traces a slower result on a hot machine to its temperature. |
| PERFORMANCE-3 | An objective MUST hold for the whole session, with display, saving and inspection active, and a faster setting that breaks a tolerance or loses a protected fact MUST NOT count as meeting it. | A solver that wins on speed but misses a capture fails the objective. |
| PERFORMANCE-16 | Each qualification result MUST report, for each scenario and pace, the energy that the processor and the graphics card spend per rendered frame and per unit of simulated time, the bytes moved between the processor and the graphics card per frame, and the bytes written to storage, and MUST name the counter that gave each energy or state that none was available. | A report shows that a faster setting costs twice the joules per simulated year. |

## Reference scenarios

The **production galaxy** is the galaxy of GALAXY-1,
with 300 million represented bodies,
drawn from the model that the [galaxy](galaxy.md) page states
for the first galaxy.

The **spherical baseline** holds 2²¹ stars
of the nominal solar mass parameter (GM)☉ each,
and a smooth dark halo of nine times their total mass.
Both follow a Plummer model of scale length b = 300 pc,
whose potential is Φ(r) = −μ / √(r² + b²),
with μ the mass parameter of the model
([galpy, Plummer potential][galpy-plummer]).
The positions and velocities of the stars follow
the isotropic distribution of the total potential,
and the stars keep their own gravity.
In the fixed version, the halo acts as an analytic field.
In the responsive version, the halo responds to the stars.

The circular speed at radius r in a Plummer model follows
from its potential:

```text
v_c(r)² = μ r² / (r² + b²)^(3/2)
```

With μ = 10 × 2²¹ (GM)☉ and b = 300 pc,
v_c(b) is about 10.31 km s⁻¹,
and T₀ = 2π b / v_c(b) is about 178.8 million years.
The acceleration scale of the spherical baseline is g₀ = μ / b².

## Objectives

| Identifier | Rule | Example |
| --- | --- | --- |
| PERFORMANCE-4 | The production galaxy SHOULD hold 300 million represented bodies, and a qualification SHOULD try it at one billion. | The player crosses the whole disc, and every point of light is a star with an identity. |
| PERFORMANCE-5 | The responsive spherical baseline SHOULD advance one T₀ in at most 1 800 s of wall-clock time, with display and inspection active, and MAY aim at 300 s. | One rotation of the baseline takes half an hour, a pace of about 99 000 years per second. |
| PERFORMANCE-6 | For the production galaxy, a qualification MUST declare a reference radius, measure the period of a circular orbit at that radius from the fitted rotation curve, and report the wall-clock time per period achieved. | A report gives the galactic year of the disc in minutes of play. |
| PERFORMANCE-7 | Inside a stellar system, the pace SHOULD reach at least one century per second. | The player skips a century of a stellar system in one second. |
| PERFORMANCE-8 | At 1 920 × 1 080 pixels, the 95th percentile of the time per rendered frame SHOULD stay at or below 33.3 ms, and MAY aim at 16.7 ms. | Crossing the core of the galaxy stays fluid. |
| PERFORMANCE-9 | The 99th percentile of the time to acknowledge an input SHOULD stay at or below 100 ms, and a qualification MUST report separately the time to the physical effect, the age of the displayed state and the time to pause. | A click shows at once that the order arrived, even if its effect comes later. |
| PERFORMANCE-10 | The `batch` configuration SHOULD add at most 5 % of median elapsed time to the same accepted work computed alone. | The machinery of the session costs little beside the physics. |
| PERFORMANCE-11 | The peak memory of the process SHOULD stay at or below 6 GiB, and the dedicated allocations of the graphics card at or below 2 GiB, temporary peaks included. | A rapid zoom during a save stays within memory. |
| PERFORMANCE-12 | For a quiet session, the current checkpoint SHOULD take at most 1 MiB, the current save, the recovery save and the ten automatic saves together at most 12 MiB on disk, the writing at most 512 KiB of extra memory, and the pause that saving causes on screen less than 33 ms. | Saving the galaxy in motion goes unnoticed. |
| PERFORMANCE-13 | The ordinary global computation of gravity SHOULD cost O(N log N) or less in the number N of numerical sources, at fixed accuracy and bounded density of sources, including the upkeep of spatial structures. | Doubling the sources costs a little more than twice the work. |
| PERFORMANCE-17 | Among the settings that meet the tolerances and the objectives of this page, a qualification MUST retain the one with the highest pace and, at a pace equal within the equivalence margin, the one that spends the least energy per unit of simulated time. | Two solvers reach the same pace; the one that moves fewer bytes and spends fewer joules is kept. |
| PERFORMANCE-18 | While nothing that a view shows changes beyond TOLERANCE-CENTROID and TOLERANCE-FLUX, the view SHOULD present no new frame, and the view SHOULD NOT draw a frame that the display cannot show. | A paused galaxy costs the graphics card no frame. |

No bound in N alone covers arbitrary exact encounters:
when every source crowds into one small volume,
every pair can need a computation.
The simulation then reports which limit it reached
and lowers the pace, as PERFORMANCE-14 requires.

## Overload

| Identifier | Rule | Example |
| --- | --- | --- |
| PERFORMANCE-14 | Under load, the simulation MUST reduce, in this sequence, decorative work, then the frequency at which it publishes views, then the pace, and MUST show the pace achieved, the age of the last coherent state and the pending orders. | A dense encounter slows the pace, and the view says by how much. |
| PERFORMANCE-15 | The simulation MUST NOT drop an interaction, lose a protected fact or change the distribution of mass to keep a rendered frame on time. | A frame arrives late rather than a collision going missing. |

## References

- [galpy, Plummer potential][galpy-plummer]

[galpy-plummer]: https://galpy.readthedocs.io/en/stable/reference/potentialplummer.html
