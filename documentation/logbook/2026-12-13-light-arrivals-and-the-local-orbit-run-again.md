---
date: 2026-12-13
kind: measurement
---

# Light arrivals and the local orbit run again

Two programs, one that searches for the arrivals of light
at a receiver and one that integrates a local orbit
with and without the first post-Newtonian term,
give again the same 126 lines of measurement
and the same file of pericentres, byte for byte.
Their times vary from run to run.

## Question

Do the programs that established the arrivals of light
of `light-scene` and the reference of a local orbit
give the same values when they run again?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: programs kept outside the repository |
| Configuration | A program in Rust for the searches and the orbits, a program in Python for the scenes, each run as written |
| Fixture | `light-scene`; searches on a disc of 8 192 and of 262 144 sources and on a dense front of 262 144 sources; an orbit of a test mass around a fixed mass |
| Seeds | Those that the programs fix |
| Units | Years; relative errors; radians per turn; milliseconds |
| Numerical settings | Binary64; 1 024, 2 048 and 4 096 steps per orbit |
| Repetitions | As the programs set them for their medians |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.30 GHz, 2 cores, 7 GiB, Linux; rustc 1.97.0; Python 3.13.18 |

## Result

| Observable | Value |
| --- | --- |
| Deterministic values that differ, over 126 lines and 5 columns | 0 |
| File of pericentres | Identical, byte for byte |
| Receptions of `light-scene` at the observer, in years | 105, 106, 107, 108 and 109 |
| Relative error of the Newtonian orbit at 1 024, 2 048 and 4 096 steps | 1.422 × 10⁻⁹; 8.889 × 10⁻¹¹; 5.550 × 10⁻¹² |
| Advance of the periapsis per turn under the first post-Newtonian term: formula, then 1 024 steps | 8.285519 × 10⁻⁵; 8.285508 × 10⁻⁵ |
| Median time of the dense front, sorted by date against a sweep | 9.494 ms against 9.948 ms |

## Consequences

- The fixture `light-scene` keeps its five receptions
  ([fixtures](../reference/test-strategy/fixtures.md)),
  which CRITERION-ROLE-13 checks once an instrument view exists.
- The ways of indexing arrivals wait
  in BACKLOG-32 to BACKLOG-34 ([backlog](../backlog.md)):
  on the dense front, sorting by date and a sweep
  differ by less than the spread of their times.

## Evidence

The two programs and their raw output stay outside the repository
until BACKLOG-8 carries them in.
