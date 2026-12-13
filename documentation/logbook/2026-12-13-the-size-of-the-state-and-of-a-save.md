---
date: 2026-12-13
kind: measurement
---

# The size of the state and of a save

At 48 bytes per body, 300 million bodies take 13.41 GiB,
beyond the 6 GiB of the qualification machine.
A set of 9 110 bodies takes 437 280 bytes at the same size,
and 379 805 once compressed by Zstandard at level 3.
Blocks and codecs for a save of millions of records
ranked their options, then lost their object
once a save kept only the known bodies.

## Question

How much room do the state of the galaxy and a save take,
and what does the layout of a save change?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: programs written for the measurement, outside the repository |
| Configuration | Programs in Python; zlib 1.3 of the system and the zlib-ng 1.3.1 of Python, lzma, bz2, Zstandard |
| Fixture | A state of 36 or 48 bytes per body: key 8, offset 12, velocity 12 or 24, mass 4; synthetic bodies whose mantissas are random; for the storage trace, 131 072 records of 56 bytes drawn with the seed 137 and written as `<Q6d` |
| Seeds | 137 for the storage trace |
| Units | Bytes; gibibytes |
| Numerical settings | zlib at levels 1 and 6, lzma at level 0, bz2 at level 9, Zstandard at levels 3 and 19; blocks of 256 to 16 384 records |
| Repetitions | One per case: the sizes do not vary |
| Date | 2026-12-13 |
| Machine | Intel Xeon, 2 cores, Linux; Python 3.13.18 |

## Result

| Case | Size |
| --- | --- |
| 300 million bodies of 36 bytes, velocities in binary32 | 10.06 GiB |
| 300 million bodies of 48 bytes, velocities in binary64 | 13.41 GiB |
| 9 110 bodies of 48 bytes, raw | 437 280 bytes |
| The same, as rows compressed by Zstandard at level 3; at level 19 | 379 805; 379 339 bytes |
| The same, as columns with keys stored as gaps, compressed at level 3; at level 19 | 370 118; 368 816 bytes |
| Storage trace, zlib 1.3 at level 1, blocks of 1 024 records: base; revision with no change; 1 024 changes in one block | 6 425 733; 0; 50 196 bytes |
| Storage trace: 1 024 dispersed changes as rewritten blocks; the same as pairs of identifier and value; one component of velocity changed in every row | 6 425 741; 10 161; 6 425 779 bytes |
| 131 072 records of 36 bytes as rows, zlib at level 1: blocks of 1 024 against 16 384 | 3 421 892 against 3 421 737 bytes |
| The same as columns, zlib at level 1: blocks of 1 024 against 16 384 | 3 077 326 against 3 065 926 bytes |
| Every velocity changed, blocks of 1 024, zlib at level 1: rows against columns | 3 421 766 against 1 456 788 bytes |

## Consequences

- The simulation generates the galaxy from its seed,
  and a save keeps the bodies that the player knows
  ([ADR 0032](../decisions/0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md),
  SAVE-15, PERFORMANCE-12).
- A save is one file of one Zstandard frame,
  put in place by renaming it
  ([ADR 0029](../decisions/0029-write-each-save-as-one-file-put-in-place-by-renaming-it.md)).
- Columns and keys stored as gaps gain two more points
  for a more complex format, and stay unused.

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-the-size-of-the-state-and-of-a-save/`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`state-memory.rs`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/src/bin/state-memory.rs) | [`state-memory.txt`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/state-memory.txt) |
| [`storage.rs`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/src/bin/storage.rs) | [`storage.txt`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/storage.txt) |
| [`compact-save.rs`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/src/bin/compact-save.rs) | [`compact-save.txt`](evidence/2026-12-13-the-size-of-the-state-and-of-a-save/compact-save.txt) |
