---
date: 2026-12-12
kind: measurement
---

# What Cargo accepts

Cargo refuses a cycle of ordinary dependencies
and accepts the same cycle when one of its links serves tests only.
It builds and packages a package whose name has 70 characters,
and it builds a manifest that holds the table
that the architecture test reads, with no warning.

## Question

Which structures of packages does Cargo accept,
among those that the rules of dependency and of naming rely on?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: the measurement made its own packages, outside the repository |
| Configuration | Cargo on empty packages, offline |
| Fixture | Two packages `a` and `b`; a package whose name has 70 characters; a manifest with `[package.metadata.architecture]`; a package named `core` |
| Seeds | None |
| Units | Outcome that Cargo reports |
| Numerical settings | None |
| Repetitions | One per case |
| Date | 2026-12-12 |
| Machine | Linux, Cargo 1.97.0 |

## Result

| Case | Outcome |
| --- | --- |
| `a` depends on `b` and `b` on `a`, both as ordinary dependencies | Refused: a cyclic dependency of packages |
| The same cycle, with `b` depending on `a` for its tests only | Accepted: `cargo test` succeeds |
| A package whose name has 70 characters | Created, built and packaged |
| A manifest with `[package.metadata.architecture]` and the key `allowed-external-packages` | Built with no warning |
| A package named `core` | A warning: a reader can take the name for the library `core` of Rust |

## Consequences

- DEPENDENCY-8 allows a test dependency only towards a lower rank
  ([template](../reference/architecture/template.md),
  [ADR 0020](../decisions/0020-allow-a-test-dependency-only-towards-a-lower-rank.md)),
  since Cargo itself would accept the cycle.
- The [glossary](../reference/glossary.md) sets no limit
  on the length of a name,
  and keeps the names of the libraries of the Rust distribution,
  such as `core`, out of the names of packages.
- The closed list of the external packages of a package
  lives in its manifest
  ([ADR 0019](../decisions/0019-declare-the-allowed-external-packages-in-each-manifest.md)).

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-12-what-cargo-accepts/`](evidence/2026-12-12-what-cargo-accepts).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`cargo-cases.rs`](evidence/2026-12-12-what-cargo-accepts/src/bin/cargo-cases.rs) | [`cargo-cases.txt`](evidence/2026-12-12-what-cargo-accepts/cargo-cases.txt) |
