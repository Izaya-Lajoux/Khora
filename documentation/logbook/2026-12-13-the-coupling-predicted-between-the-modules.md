---
date: 2026-12-13
kind: measurement
---

# The coupling predicted between the modules

Over fifteen expected changes,
`role` and `presentation` would change together
with a coupling of 0.600 if the presentation held a view for each role,
and of 0.222 if the role published its decisions as data,
against a threshold of 0.3.
`simulation` stays below the threshold with both.

## Question

Are `simulation`, `role` and `presentation` orthogonal,
as MODULE-1 and MODULE-2 ask, before any history exists,
and which contract between `role` and `presentation` keeps them so?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: a forecast, before any code of the modules |
| Configuration | An analysis: fifteen expected changes, each marked with the modules that it would touch under each contract |
| Fixture | Contract A: the presentation holds a view for each role. Contract B: the role publishes its decisions, targets and constraints as data, and the presentation draws them with no rule of its own |
| Seeds | None |
| Units | The Jaccard index of the sets of changes that touch each module, from 0 to 1 |
| Numerical settings | Threshold s = 0.3 |
| Repetitions | One |
| Date | 2026-12-13 |
| Machine | Linux, Python 3.13 |

## Result

| Contract | `simulation` and `role` | `simulation` and `presentation` | `role` and `presentation` |
| --- | --- | --- | --- |
| A | 1/14 = 0.071 | 4/15 = 0.267 | 6/10 = 0.600 |
| B | 1/14 = 0.071 | 3/11 = 0.273 | 2/9 = 0.222 |

## Consequences

- PRESENTATION-1 takes contract B
  ([modules](../reference/architecture/modules.md)),
  and [ADR 0015](../decisions/0015-decompose-khora-into-the-modules-simulation-role-and-presentation.md)
  keeps three modules.
- CRITERION-ARCHITECTURE-6 measures the real coupling
  on the first fifty commits that touch two modules
  ([roadmap](../roadmap.md)).

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-the-coupling-predicted-between-the-modules/`](evidence/2026-12-13-the-coupling-predicted-between-the-modules).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`predicted-coupling.rs`](evidence/2026-12-13-the-coupling-predicted-between-the-modules/src/bin/predicted-coupling.rs) | [`predicted-coupling.txt`](evidence/2026-12-13-the-coupling-predicted-between-the-modules/predicted-coupling.txt) |
