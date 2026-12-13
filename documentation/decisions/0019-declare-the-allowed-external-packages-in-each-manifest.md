---
status: accepted
date: 2026-12-12
---

# Declare the allowed external packages in each manifest

## Context and Problem Statement

EXTERNAL-PACKAGE-1 of the
[template](../reference/architecture/template.md)
gives each package a closed list of the external packages
that it may depend on,
and the list of a port is empty.
The architecture test of
[ADR 0018](0018-check-the-dependency-rules-with-an-architecture-test.md)
compares the dependencies of each package with its list.
Where does each list live?

## Decision Drivers

- The list stands next to the package that it governs.
- The architecture test reads it without parsing another format.
- Cargo builds the package exactly as before.
- No other tool claims the key.

## Considered Options

1. A table `package.metadata.architecture` in each manifest
2. The wrappers of cargo-deny, listed for each external package
3. One table `workspace.metadata` in the manifest of the workspace

## Decision Outcome

Chosen option: "A table `package.metadata.architecture`
in each manifest",
because the list then moves with its package,
and Cargo leaves that table to the tools that read it.
The key is `allowed-external-packages`,
as the [glossary](../reference/glossary.md) names it.

### Consequences

- Good, because Cargo ignores the metadata tables
  without a warning and leaves their format to external tools
  ([Cargo, workspaces][cargo-workspaces]).
- Good, because `cargo metadata` reports the metadata
  of each package in its output ([`cargo metadata`][cargo-metadata]).
- Good, because the table takes the name of the check that reads it,
  `lints.architecture` ([ADR 0018](0018-check-the-dependency-rules-with-an-architecture-test.md)).
- Bad, because each of the 57 manifests carries a table
  ([packages](../reference/architecture/packages.md)).
- Bad, because Cargo ignores the table
  ([Cargo, the manifest][cargo-manifest]),
  so only the architecture test refuses a package that lacks the key.

### Confirmation

The architecture test reports every package
whose manifest lacks the key,
and every external package that a list omits.

## Pros and Cons of the Options

### The wrappers of cargo-deny, listed for each external package

- Good, because cargo-deny already reads the graph of packages
  and refuses the external packages that its list bans
  ([cargo-deny, bans][cargo-deny]),
  and `check` already runs it.
- Bad, because the list turns inside out,
  by external package instead of by package,
  and a wrapper only exempts a direct dependency of a denied crate
  ([cargo-deny][cargo-deny]):
  each external package would have to be denied first.

### One table `workspace.metadata` in the manifest of the workspace

- Good, because every list sits in the manifest of the workspace,
  whose `workspace.metadata` table Cargo leaves to tools
  ([Cargo, workspaces][cargo-workspaces]).
- Bad, because the list stands outside the manifest of its package
  ([Cargo, the manifest][cargo-manifest]),
  and moving a package leaves its list behind.

## More Information

- [Cargo, `cargo metadata`][cargo-metadata]
- [Cargo, the manifest format][cargo-manifest]
- [Cargo, workspaces, the metadata tables][cargo-workspaces]
- [cargo-deny, the bans section][cargo-deny]

[cargo-deny]: https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html
[cargo-manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[cargo-workspaces]: https://doc.rust-lang.org/cargo/reference/workspaces.html
