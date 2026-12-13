---
date: 2026-12-13
kind: measurement
---

# The repository against the derived tree

The tree of 57 packages that the architecture derives
builds with Cargo and breaks none of the rules of the template.
The repository at commit `ec0c930` departs from it in 14 places,
all about where packages sit and what their manifests declare.

## Question

How far is the repository from the tree
that the [packages](../reference/architecture/packages.md) page derives,
and does that tree hold the rules of dependency?

## Conditions

| Field | Value |
| --- | --- |
| Commit | `ec0c930` of `main`, dated 2026-12-10, for the repository; none for the derived tree, mounted as empty manifests outside the repository |
| Configuration | `cargo metadata --no-deps --offline`, then a checker of the rules of the template on its output; `cargo check --workspace --all-targets --offline` on the derived tree |
| Fixture | The derived tree; the same tree with nine seeded faults; the repository |
| Seeds | None |
| Units | Count of packages and of violations; seconds |
| Numerical settings | None |
| Repetitions | One per tree |
| Date | 2026-12-13 |
| Machine | Linux, Cargo 1.97.0 |

## Result

| Tree | Packages | Violations |
| --- | --- | --- |
| Derived tree | 57: `simulation` 7, `role` 16, `presentation` 14, `toolchain` 16, shared kernel 1, configurators 3 | 0; `cargo check` ends with no error in 5.13 s |
| Derived tree with nine seeded faults | 57 | 10: the nine faults, one of them reported by two rules, DEPENDENCY-5 and DEPENDENCY-8 |
| Repository at `ec0c930` | 14 | 14: 13 under TEMPLATE-NODE-1, for the 12 packages of `toolchain/` and its configurator outside `source/`, and 1 under EXTERNAL-PACKAGE-2, for a configurator with no closed list |

## Consequences

- BACKLOG-1 to BACKLOG-6 bring the repository to the derived tree
  before INCREMENT-1 ([roadmap](../roadmap.md)).
- CRITERION-ARCHITECTURE-1 runs the same rules
  inside `check`, on the workspace and on a copy with seeded faults
  ([test strategy](../reference/test-strategy/architecture.md)).

## Evidence

The mounting program, the checker and their outputs
stay outside the repository until BACKLOG-8 carries them in.
