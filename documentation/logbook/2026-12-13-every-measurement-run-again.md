---
date: 2026-12-13
kind: measurement
---

# Every measurement run again

The programs behind the entries of 2026-12-13 ran once more
on a machine of the same kind, later the same day.
Every value that does not depend on time came back identical:
orbits, precision, sizes, arrivals of light, dispersion, colour,
coupling and the derived tree.
Every time changed from one run to the other.

## Question

Do the measured entries of the logbook
give the same values when their programs run again?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: the programs as they stood after their first run, outside the repository |
| Configuration | Each program run as its first run did, from the same inputs |
| Fixture | The fixtures of each entry |
| Seeds | The seeds of each entry |
| Units | Those of each entry |
| Numerical settings | Those of each entry |
| Repetitions | One more run of each program |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.10 GHz, 2 cores, 7 GiB, Linux 6.18; rustc 1.97.0 and Cargo 1.97.0; gcc 13.3.0; Python 3.13.18 with zlib-ng 1.3.1, zstandard 0.26.0 and colour-science 0.4.7; the zlib 1.3 of the system |

## Result

| Entry | Values that do not depend on time | Times of the new run |
| --- | --- | --- |
| [Reference orbits](2026-12-13-reference-orbits-run-again.md) | Identical | — |
| [Light arrivals and the local orbit](2026-12-13-light-arrivals-and-the-local-orbit-run-again.md) | 0 of 126 lines differ; the pericentres identical; receptions at 105 to 109 | Dense front: 11.137 ms sorted by date against 11.265 ms for a sweep |
| [Velocities in single precision](2026-12-13-velocities-in-single-precision-lose-the-phase.md) | Identical, the translation and the stagnation included | 0.711 ns with rounding to nearest, 4.383 ns with stochastic rounding, a ratio of 6.2 |
| [Size of the state and of a save](2026-12-13-the-size-of-the-state-and-of-a-save.md) | Every size identical | Speeds of compression and decompression lower, such as 94 against 110 MB/s for rows at zlib level 1 |
| [Generating against reading](2026-12-13-generating-a-star-against-reading-it.md) | — | Without `-ffast-math`: reading 1.850 ns, generating 160.756 ns, a ratio of 86.9 |
| [Dispersion, refraction and colour](2026-12-13-dispersion-refraction-and-colour-of-light.md) | Identical | — |
| [Coupling of the modules](2026-12-13-the-coupling-predicted-between-the-modules.md) | Identical | — |
| [Derived tree](2026-12-13-the-repository-against-the-derived-tree.md) | 57 packages, 0 violations; 10 violations for the nine seeded faults | `cargo check` in 1.58 s |

## Consequences

- A value that does not depend on time
  can stand in the documentation as measured.
- A time stands only with its machine and its run:
  the generation of a star fell below 95 times its reading
  on this run, so the ratio of
  [ADR 0033](../decisions/0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)
  holds as a rough factor of one hundred,
  and CRITERION-PERFORMANCE-23 decides on the qualification machine.

## Evidence

The raw outputs of this run, from the first programs,
stay outside the repository.
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
runs their successors in Rust,
whose programs and raw outputs are in [`evidence/`](evidence).
