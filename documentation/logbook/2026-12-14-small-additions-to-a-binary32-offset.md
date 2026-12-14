---
date: 2026-12-14
kind: measurement
---

# Small additions to a binary32 offset

An offset of 0.75 of its cell edge, stored in binary32,
received 10⁶ additions of 10⁻¹⁰ of the edge
through the drift of the bodies, with keyed draws.
It rose by 1 693 steps of 2⁻²⁴, 1.009 × 10⁻⁴ of the edge,
against an exact sum of 10⁻⁴
and an interval of 1 481 to 1 882 steps
at a probability of 1 − 10⁻⁶.
Rounding to nearest, through the same drift,
left the offset at 0.75, outside that interval.

## Question

Does the stochastic rounding of ROUNDING-2,
on the integer bits,
with the draws keyed by the subject and the date,
keep additions far smaller than the gap of a binary32 offset,
as CRITERION-ARCHITECTURE-22 requires?

## Conditions

| Field | Value |
| --- | --- |
| Commit | 04c555e |
| Configuration | The test `criterion_architecture_22_small_additions_move_a_binary32_offset_within_the_binomial_interval` of the module `bodies` of `simulation-domain`, in the test profile of `check`, unoptimised |
| Fixture | One body in a frame of leaf edge 1 m, at the offset 0.75 on each axis, with a velocity of 10⁻¹⁰ m/s along x, drifted 10⁶ times by 1 s |
| Seeds | The seed 0x5EED of the universe, the purpose of the offset after a drift, the draw index 0, the persistent identifier 1, the dates 1 to 10⁶ |
| Units | Edges of the cell; steps of 2⁻²⁴ edge, the gap of a binary32 in [0.5, 1) |
| Numerical settings | The sum of the offset and the displacement in binary64, rounded to binary32 by adding 29 random bits of Philox4x32-10 to the discarded bits; the interval from the binomial distribution, computed exactly before the run |
| Repetitions | One run: the draws follow from their keys, so a second run gives the same bits |
| Date | 2026-12-14 |
| Machine | AMD Ryzen 9 9900X, WSL2 with 6 virtual processors; rustc 1.102.0-nightly of 2026-12-04 |

Each addition rounds up by one step with a probability p
that the bits of 0.75 + 10⁻¹⁰ in binary64 give:
the 29 bits that binary32 discards from that sum hold 900 720,
so p = 900 720 / 2²⁹ ≈ 1.677722 × 10⁻³,
the same at each addition while the offset stays in [0.5, 1).
The count of the steps up then follows the binomial distribution
of n = 10⁶ trials of p,
of mean 1 677.7 and standard deviation 40.9.
The test declares a probability of 10⁻⁶ outside the interval,
10⁻⁶/2 in each tail,
and computes the bounds from the probabilities of the distribution,
by the recurrence of one count to the next, in logarithms.

## Result

| Rounding | Steps up | Change of the offset, edges | Within the interval |
| --- | --- | --- | --- |
| Stochastic, keyed draws | 1 693 | 1.009107 × 10⁻⁴ | Yes |
| To nearest | 0 | 0 | No |
| Interval at 1 − 10⁻⁶ | 1 481 to 1 882 | 8.827448 × 10⁻⁵ to 1.121759 × 10⁻⁴ | — |
| Exact sum | — | 1.000000 × 10⁻⁴ | — |

- The mean of the distribution, n × p steps,
  gives 1.0000001 × 10⁻⁴ edge:
  the sum of 10⁻¹⁰ in binary64 on the grid of 2⁻⁵³ at 0.75.
- The measured change lies 0.37 standard deviation above that mean.
- A body now carries its persistent identifier, 8 bytes,
  the subject of its draws:
  56 bytes in all, against the 48 that
  [ADR 0030](../decisions/0030-represent-positions-as-cell-keys-and-single-precision-offsets.md)
  counts.
  The identifier lies in a column of its own,
  so the columns of the state proper keep their 48 bytes.

## Consequences

- CRITERION-ARCHITECTURE-22 holds on the processor.
  Its cost on the graphics card waits for BACKLOG-22.
- The tests of CRITERION-ARCHITECTURE-18 cover the return across a cell,
  the difference from the keys,
  the translation by whole cells and the sequence of the columns.
  The translation of a run, CRITERION-UNIVERSE-6,
  waits for the integrator of INCREMENT-2.
- The [numerics](../reference/architecture/numerics.md) page states
  the layout of the keys, the rounding on integer bits
  and the layout of the draws.
- The width of the date in the counter of the draws
  enters the backlog as BACKLOG-47,
  with the frame of the galaxy as BACKLOG-48,
  a tolerance of position relative to the scale as BACKLOG-49
  and chemistry in binary32 as BACKLOG-50.

## Evidence

The program is the module
[`bodies`](../../source/modules/simulation/domain/src/bodies.rs)
and its tests.
Its raw output is in
[`evidence/2026-12-14-small-additions-to-a-binary32-offset/`](evidence/2026-12-14-small-additions-to-a-binary32-offset).

| Program | Raw output |
| --- | --- |
| `cargo test -p simulation-domain criterion_architecture_22 -- --nocapture --test-threads=1` | [`tests.txt`](evidence/2026-12-14-small-additions-to-a-binary32-offset/tests.txt) |
