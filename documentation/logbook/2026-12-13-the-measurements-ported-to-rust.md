---
date: 2026-12-13
kind: measurement
---

# The measurements ported to Rust

The programs of the measured entries, ported to Rust,
give again every value that does not depend on time,
except the sizes of the records of 36 bytes that zlib writes:
the first run wrote them with the zlib-ng of Python,
and the port writes them with the C zlib,
which gives the sizes of the zlib 1.3 of the system.
The conclusions of those entries hold.

## Question

Do the programs in Rust that the repository now holds
give the values of the entries that the first programs established?

## Conditions

| Field | Value |
| --- | --- |
| Commit | The commit that adds `documentation/logbook/evidence/` |
| Configuration | Each program run as the [guide](../how-to-guides/run-the-measurements-of-the-logbook-again.md) runs it; `generate-or-read` built with `-C target-cpu=native` |
| Fixture | The fixtures of each entry |
| Seeds | The seeds of each entry, drawn by the same generators: the Mersenne Twister and the Gaussian of Python, PCG64 seeded as NumPy seeds it |
| Units | Those of each entry |
| Numerical settings | Those of each entry; zlib by the C zlib through flate2 and `libz-sys`; Zstandard, lzma and bz2 by the crates `zstd`, `liblzma` and `bzip2` |
| Repetitions | One run of each program |
| Date | 2026-12-13 |
| Machine | Intel Xeon at 2.30 GHz, 4 cores, 15 GiB, Linux 6.18; rustc and Cargo 1.102.0-nightly of 2026-12-05 |

## Result

| Entry | Values that do not depend on time | Times of this run |
| --- | --- | --- |
| [What Cargo accepts](2026-12-12-what-cargo-accepts.md) | The same five outcomes; Cargo also warns that `a` does not use `b` in the cycle of tests | — |
| [Derived tree](2026-12-13-the-repository-against-the-derived-tree.md) | 57 packages, 0 violations; 58 packages and 10 violations with the faults; 14 violations in the repository | `cargo check` in 0.74 s |
| [Coupling of the modules](2026-12-13-the-coupling-predicted-between-the-modules.md) | Identical | — |
| [Reference orbits](2026-12-13-reference-orbits-run-again.md) | Identical | — |
| [Light arrivals and the local orbit](2026-12-13-light-arrivals-and-the-local-orbit-run-again.md) | 0 of 126 lines differ from the first run; the numbers of the pericentres identical; receptions at 105 to 109 | Dense front: 8.291 ms sorted by date against 8.215 ms for a sweep |
| [Velocities in single precision](2026-12-13-velocities-in-single-precision-lose-the-phase.md) | Identical | 0.523 ns with rounding to nearest, 3.981 ns with stochastic rounding, a ratio of 7.6 |
| [Size of the state and of a save](2026-12-13-the-size-of-the-state-and-of-a-save.md) | The sizes of the storage trace, of Zstandard, lzma, bz2 and the raw sizes identical; the sizes of zlib for the records of 36 bytes differ, as the next table shows | — |
| [Generating against reading](2026-12-13-generating-a-star-against-reading-it.md) | — | Reading 1.103 ns, generating 135.581 ns, a ratio of 122.9; with the algebraic operations of Rust, 0.802 ns and 127.499 ns, a ratio of 158.9 |
| [Dispersion, refraction and colour](2026-12-13-dispersion-refraction-and-colour-of-light.md) | Identical | — |
| [Fourier terms](2026-12-13-the-fourier-terms-that-an-orbit-needs.md) | Identical | — |

| Size, in bytes | First run, zlib-ng 1.3.1 | Port, C zlib |
| --- | --- | --- |
| Records of 36 bytes as rows, zlib at level 1, blocks of 1 024 | 3 421 892 | 3 440 748 |
| The same as columns | 3 077 326 | 3 084 650 |
| Every velocity changed, blocks of 1 024: rows against columns | 3 421 766 against 1 456 788 | 3 440 483 against 1 459 451 |
| Records of 36 bytes as rows, zlib at level 6, blocks of 1 024 | 3 419 117 | 3 423 254 |

## Consequences

- The entries keep their values:
  each one links its program in Rust and its raw output,
  and the [guide](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
  runs them from a clone.
- A size that zlib writes depends on its implementation,
  so the entry on the size of a save states its implementation;
  the port gives the sizes of the C zlib,
  the same as the zlib 1.3 of the system in the first run;
  the order of the layouts does not change,
  since columns stay at less than half the size of rows
  when every velocity changes.
- BACKLOG-8 leaves the [backlog](../backlog.md).

## Evidence

The programs and their raw outputs are in
[`evidence/`](evidence), one folder per entry,
and each entry links its own.
