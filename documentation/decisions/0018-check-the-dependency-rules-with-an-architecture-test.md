---
status: accepted
date: 2026-12-12
---

# Check the dependency rules with an architecture test

## Context and Problem Statement

The [template](../reference/architecture/template.md)
states rules that a tool can decide on the graph of packages:
the closed lists of external packages,
the dependencies of each family, the ranks of test dependencies,
the template node and the name of each package.
The command `check` of the module `toolchain`
runs the checks of the repository.
Which check enforces the rules of the template?

## Decision Drivers

- The rules hold at every push and in continuous integration.
- A failure names its rule, its package and its edge.
- The code of the check is tested like the code of the product.
- No tool beyond those of the development shell.

## Considered Options

1. A check `lints.architecture` in `check`,
   written in Rust in the toolchain
2. The bans of cargo-deny, already in `check`
3. Review by reading

## Decision Outcome

Chosen option: "A check `lints.architecture` in `check`,
written in Rust in the toolchain",
because it is the only option that decides every rule
of the template, and the toolchain already runs `check`.
The domain of `toolchain` holds the rules,
which its application evaluates;
the driven port `for-reading-workspaces`
and its adapter `cargo` read the graph
([ports](../reference/architecture/ports.md)).

### Consequences

- Good, because the check is a fitness function
  that protects a characteristic of the architecture
  at each integration
  ([Ford, Parsons, Kua and Sadalage, 2022][fitness]).
- Good, because the check reads `cargo metadata`
  with an explicit format version,
  which keeps its input stable across releases of Cargo
  ([`cargo metadata`][cargo-metadata]).
- Good, because the check itself has tests:
  the test double of `for-reading-workspaces`
  serves a workspace seeded with faults
  ([ports](../reference/architecture/ports.md)).
- Bad, because the toolchain gains one check, one port and one adapter
  to maintain ([packages](../reference/architecture/packages.md)).
- Bad, because the graph shows no semantics:
  whether the shared kernel holds only types,
  and whether the purpose of a port stays true,
  remain judgements of a reader
  ([template](../reference/architecture/template.md)).

### Confirmation

`check` fails on a workspace seeded with one fault for each rule,
and passes on the workspace of the repository.

## Pros and Cons of the Options

### The bans of cargo-deny, already in `check`

- Good, because the tool already runs in `check`
  and denies chosen crates in the graph ([cargo-deny][cargo-deny]).
- Bad, because a ban admits a denied crate
  only as a direct dependency of the wrappers that it names
  ([cargo-deny][cargo-deny]),
  and says nothing of the edges between members of the workspace.

### Review by reading

- Good, because a reviewer weighs what no graph of packages records,
  such as the reason to change of a component
  ([FORM-3](../reference/architecture/template.md)).
- Bad, because other ecosystems check such rules
  as ordinary unit tests, which run at every build
  ([ArchUnit][archunit]),
  while a rule checked by reading drifts unseen.

## More Information

- [ArchUnit][archunit]
- [Cargo, `cargo metadata`][cargo-metadata]
- [cargo-deny, the bans section][cargo-deny]
- [Ford, Parsons, Kua and Sadalage, 2022,
  Building Evolutionary Architectures, fitness functions][fitness]

[archunit]: https://archunit.org/
[cargo-deny]: https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[fitness]: https://oreilly.com/library/view/building-evolutionary-architectures/9781492097532/ch02.html
