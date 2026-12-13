---
status: accepted
date: 2026-12-13
---

# Give each template node its own package

## Context and Problem Statement

The [template](../reference/architecture/template.md)
divides each module into a domain, an application,
ports and adapters,
and states rules on the dependencies between them.
Those template nodes can map to packages at several granularities:
one package for each node, one for each family of a module,
or one for each module, with language modules inside.
How many packages does a module hold?

## Decision Drivers

- Every rule of the template decided on the graph
  that Cargo reports, without reading the source code.
- A change that rebuilds only what it touches.
- A name of package that follows from its template node.
- A number of manifests that one developer can keep.

## Considered Options

1. One package per template node
2. One package per family of a module
3. One package per module, with a language module per template node

## Decision Outcome

Chosen option: "One package per template node",
because each dependency that a rule governs
is then an edge between two manifests,
which [`cargo metadata`][cargo-metadata] reports,
and each closed list of external packages
belongs to exactly one adapter.
The domain and the application of a module
are two packages, and a template node becomes a package
only once it receives code.
The release profile of the workspace sets `lto = "fat"`
and `codegen-units = 1`,
so that a call across two packages can still be inlined.

### Consequences

- Good, because the architecture test decides every rule
  of the template from the edges of the graph
  ([`cargo metadata`][cargo-metadata]).
- Good, because a crate is the unit of compilation and linking
  ([Rust reference, crates][rust-crates]),
  so a change to one adapter rebuilds that adapter
  and the packages that depend on it.
- Good, because the name of each directory
  equals the name of its package in a flat namespace
  ([Kladov, 2021][kladov]).
- Good, because Cargo refuses a cycle of dependencies
  that no test dependency breaks ([guppy, cycles][guppy-cycles]),
  so the domain can never import the application
  that depends on it.
- Bad, because the tree holds 57 manifests
  ([packages](../reference/architecture/packages.md)),
  which the workspace keeps short
  by inheriting shared fields and dependencies
  ([Cargo, workspaces][cargo-workspaces]).
- Bad, because the compiler decides to inline a function
  partly on whether the call crosses a crate boundary
  ([Rust Performance Book, inlining][perf-inlining]),
  so the release profile pays with longer builds
  for link-time optimisation,
  which can improve runtime speed by 10 to 20 % or more
  ([Rust Performance Book, build configuration][perf-build]).

### Confirmation

Every package occupies one template node
and carries the name that its path gives
([TEMPLATE-NODE-1](../reference/architecture/template.md)),
and the release profile keeps link-time optimisation
over the whole workspace (CRITERION-ARCHITECTURE-27).

## Pros and Cons of the Options

### One package per family of a module

- Good, because a module then holds at most five packages,
  one per family of the template
  ([template](../reference/architecture/template.md)).
- Bad, because one adapter package then holds several technologies,
  and its closed list admits the external packages of all of them
  ([EXTERNAL-PACKAGE-1](../reference/architecture/template.md)).

### One package per module, with a language module per template node

- Good, because a module then holds one manifest,
  since each package has one manifest
  ([Cargo, the manifest][cargo-manifest]).
- Bad, because a crate contains a tree of nested modules
  ([Rust reference, crates][rust-crates]),
  so a dependency between two template nodes
  is an import inside one crate, which the graph of Cargo does not show,
  and the test would have to read the source code.

## More Information

Revisit if the number of packages costs more build time or upkeep
than the boundaries protect;
the granularity of one package per family of ports
is then the first step back.

- [Cargo, `cargo metadata`][cargo-metadata]
- [Cargo, the manifest format][cargo-manifest]
- [Cargo, workspaces][cargo-workspaces]
- [guppy, cycles in Cargo graphs][guppy-cycles]
- [Kladov, 2021, Large Rust Workspaces][kladov]
- [Rust reference, crates and source files][rust-crates]
- [Rust Performance Book, build configuration][perf-build]
- [Rust Performance Book, inlining][perf-inlining]

[cargo-manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[cargo-workspaces]: https://doc.rust-lang.org/cargo/reference/workspaces.html
[guppy-cycles]: https://docs.rs/crate/guppy/0.15.2/source/src/graph/feature/cycles.rs
[kladov]: https://matklad.github.io/2021/08/22/large-rust-workspaces.html
[perf-build]: https://nnethercote.github.io/perf-book/build-configuration.html
[perf-inlining]: https://nnethercote.github.io/perf-book/inlining.html
[rust-crates]: https://doc.rust-lang.org/reference/crates-and-source-files.html
