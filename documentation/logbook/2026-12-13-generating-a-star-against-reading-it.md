---
date: 2026-12-13
kind: measurement
---

# Generating a star against reading it

On one core, generating a star from its key
costs 95 to 163 times as much as reading its 12 bytes from memory.
The processor therefore keeps what it computes,
and the graphics card generates what it draws.

## Question

Where are the visible stars of a generated galaxy best produced:
generated at each frame, or generated once and read back?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: a program written for the measurement, outside the repository |
| Configuration | A program in C, built by gcc with `-O3 -march=native`, then with `-ffast-math` as well; one core used |
| Fixture | 2²⁴ = 16 777 216 stars: reading reads 12 bytes per star in sequence; generating draws six elements of orbit with two calls of Philox4x32-10 on the key, solves the equation of Kepler by five steps of Newton, then rotates the orbit |
| Seeds | The keys of the stars, 0 to 2²⁴ − 1 |
| Units | Nanoseconds per star; gigabytes per second |
| Numerical settings | Binary32 for the orbit and its six elements |
| Repetitions | Five passes over every star per build, the fastest kept |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.10 GHz, 2 cores, Linux; the version of gcc was not recorded |

## Result

| Build | Reading, per star | Bandwidth | Generating, per star | Ratio |
| --- | --- | --- | --- | --- |
| `-O3 -march=native` | 1.763 ns | 6.81 GB/s | 167.138 ns | 94.8 |
| The same with `-ffast-math` | 1.050 ns | 11.43 GB/s | 171.519 ns | 163.4 |

At 167 ns per star, one core generates about 199 000 stars
in the 33.3 ms of a frame.

## Consequences

- The graphics card generates and draws the stars from their keys,
  and redraws only what changes
  ([ADR 0033](../decisions/0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md),
  PERFORMANCE-18).
- CRITERION-PERFORMANCE-22 checks the drawing from keys
  from INCREMENT-3 on any graphics card,
  and CRITERION-PERFORMANCE-23 with BACKLOG-24
  checks the count of stars on the qualification machine.

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-generating-a-star-against-reading-it/`](evidence/2026-12-13-generating-a-star-against-reading-it).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`generate-or-read.rs`](evidence/2026-12-13-generating-a-star-against-reading-it/src/bin/generate-or-read.rs) | [`generate-or-read.txt`](evidence/2026-12-13-generating-a-star-against-reading-it/generate-or-read.txt) |
