---
status: accepted
date: 2026-12-13
---

# Write each save as one file put in place by renaming it

## Context and Problem Statement

A save keeps the seeds of the galaxy,
the bodies that the player knows
and the state of the session
([save](../reference/specification/save.md),
[ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)),
a checkpoint of at most 1 MiB in a quiet session
([PERFORMANCE-12](../reference/specification/performance.md)).
The previous save stays readable until the new one is complete,
and the new one becomes current in one atomic step (SAVE-7).
Named saves and branches keep the data that they reference (SAVE-12).
How does the adapter `file-system` lay out a save?

## Decision Drivers

- An interrupted write never damages the only good save.
- A load verifies every byte before it trusts it.
- As few moving parts as the size of a save allows.

## Considered Options

1. One file put in place by renaming it
2. An embedded database
3. Chunks named by their content, under an index renamed into place

## Decision Outcome

Chosen option: "One file put in place by renaming it",
because a save of at most 1 MiB costs little to write whole,
the renaming makes the publication atomic,
and a hash of the contents stored in the file
lets a load verify every byte.
The contents form one Zstandard frame.
Each named save and each branch is a file of its own.

### Consequences

- Good, because a renaming replaces the old file in one atomic step
  ([POSIX, `rename`][posix-rename]),
  and a new file synchronised before the renaming
  leaves either the old or the new contents after a crash
  ([POSIX, rationale][posix-rationale]).
- Good, because a reader verifies contents by hashing them again
  and comparing with the hash that the writer recorded
  ([restic, design][restic]).
- Good, because a save is one file to copy, keep or delete,
  with no collection of unreachable data
  ([restic, design][restic]).
- Good, because Zstandard is a lossless format
  independent of the processor and of the operating system
  ([RFC 8878][rfc-8878]),
  and it shrank 9 110 synthetic bodies
  from 437 280 to 379 805 bytes at level 3,
  on synthetic states whose mantissas are random.
- Bad, because each save rewrites the whole file,
  whatever little has changed,
  which stays within the budget only while a save stays small
  ([PERFORMANCE-12](../reference/specification/performance.md)).

### Confirmation

A write interrupted between any two of its steps,
the renaming included, leaves the previous save readable,
and a load refuses a file whose hash does not match
(CRITERION-SAVE-3).

## Pros and Cons of the Options

### An embedded database

- Good, because a journal makes each commit atomic
  ([SQLite, atomic commit][sqlite]).
- Bad, because the journal first copies the original content
  of every page that the commit alters ([SQLite, atomic commit][sqlite]),
  so a save written whole is written twice.

### Chunks named by their content, under an index renamed into place

- Good, because saves and branches that share a chunk store it once,
  and a later save writes only the chunks that changed
  ([restic, design][restic]).
- Bad, because chunks that no save reaches any more stay on disk
  until a collection removes them,
  as the operation `prune` does for restic ([restic, design][restic]).

## More Information

Revisit if a checkpoint of the qualification journey
exceeds the budget of PERFORMANCE-12:
chunks named by their content then write only what changed.

- [POSIX, rationale for the base definitions,
  file system cache][posix-rationale]
- [POSIX, `rename`][posix-rename]
- [restic, design of the repository][restic]
- [RFC 8878, Zstandard compression][rfc-8878]
- [SQLite, atomic commit][sqlite]

[posix-rationale]: https://pubs.opengroup.org/onlinepubs/9799919799.2024edition/xrat/V4_xbd_chap01.html
[posix-rename]: https://pubs.opengroup.org/onlinepubs/9799919799/functions/rename.html
[restic]: https://restic.readthedocs.io/en/stable/100_references.html
[rfc-8878]: https://www.rfc-editor.org/rfc/rfc8878
[sqlite]: https://www.sqlite.org/atomiccommit.html
