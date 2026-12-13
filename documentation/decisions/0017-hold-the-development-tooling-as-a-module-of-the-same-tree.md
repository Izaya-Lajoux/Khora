---
status: accepted
date: 2026-12-13
---

# Hold the development tooling as a module of the same tree

## Context and Problem Statement

The repository writes its checks, fixes and builds
as a program of the workspace, in Rust.
The [template](../reference/architecture/template.md)
gives one tree per repository,
in which every package occupies one template node.
Where do the packages of the tooling go,
beside the packages of the product?

## Decision Drivers

- One set of rules for every package, with no exception.
- One resolution of dependencies and one output directory.
- One command that checks the whole repository.
- Tooling tested like the product, in the language of the project.

## Considered Options

1. Several trees in one repository
2. One tree, in which the tooling is a module
   and its configurator a configuration among the others
3. The tooling in a workspace of its own

## Decision Outcome

Chosen option: "One tree, in which the tooling is a module
and its configurator a configuration among the others",
because it is the only option that adds no rule to the template:
`toolchain` is a module with its own reason to change,
and its configurator takes the template node
`source/configurators/development/`.
Every module of the tree, `toolchain` included,
lies under `source/modules/`,
and the shared kernel, the technical libraries and the configurators
lie under `source/`.

### Consequences

- Good, because the rules of the template apply to the tooling
  unchanged, the architecture test included
  ([ADR 0018](0018-check-the-dependency-rules-with-an-architecture-test.md)).
- Good, because all the packages share one `Cargo.lock`
  and one output directory ([Cargo, workspaces][cargo-workspaces]).
- Good, because every package lies under one directory
  beside the manifest of the workspace,
  as a flat layout keeps its packages under one directory
  ([Kladov, 2021][kladov]),
  and the names of packages leave out `source/modules/` and `source/`
  ([template](../reference/architecture/template.md)).
- Good, because the automation stays a program of the workspace,
  which needs no binary beyond Cargo and rustc
  ([cargo-xtask][xtask]).
- Bad, because the deliverables of the product
  leave out the packages of `toolchain`:
  no configurator of the product depends on them
  ([packages](../reference/architecture/packages.md)).
- Bad, because `toolchain` names the module,
  and the compiler of Rust with its tools
  takes the longer name Rust toolchain
  ([glossary](../reference/glossary.md)).

### Confirmation

No package lies outside a template node,
and the configurator of the tooling is the package
`configurator-development`.

## Pros and Cons of the Options

### Several trees in one repository

- Good, because the tooling reads apart from the product,
  as an `xtask` package does beside the packages of a project
  ([cargo-xtask][xtask]).
- Bad, because two modules with the same name in two trees
  give the same name of package in the flat namespace of the workspace
  ([Kladov, 2021][kladov]),
  so the template would need one more rule of uniqueness.

### The tooling in a workspace of its own

- Good, because each workspace has its own `Cargo.lock`
  ([Cargo, workspaces][cargo-workspaces]),
  so the product never resolves a dependency of the tooling.
- Bad, because two workspaces keep two lock files,
  two output directories and two runs of the checks
  ([Cargo, workspaces][cargo-workspaces]).

## More Information

Revisit if the tooling and the product need two versions
of one external package that one resolution cannot hold together.

- [Cargo, workspaces][cargo-workspaces]
- [cargo-xtask][xtask]
- [Kladov, 2021, Large Rust Workspaces][kladov]

[cargo-workspaces]: https://doc.rust-lang.org/cargo/reference/workspaces.html
[kladov]: https://matklad.github.io/2021/08/22/large-rust-workspaces.html
[xtask]: https://github.com/matklad/cargo-xtask
