---
status: accepted
date: 2026-12-12
---

# Allow a test dependency only towards a lower rank

## Context and Problem Statement

The dependency rules of the
[template](../reference/architecture/template.md)
govern the ordinary dependencies of each family.
Only DEPENDENCY-2 and DEPENDENCY-5 say anything
of development dependencies.
Cargo uses development dependencies only to build tests,
examples and benchmarks ([Cargo, the manifest format][cargo-manifest]),
so a development dependency can point back up the graph
and close a cycle that only the tests see.
Which test dependencies may a package declare?

## Decision Drivers

- No cycle in any graph that Cargo builds, tests included.
- One rule that the architecture test decides in one line.
- Tests that stay simple to write.

## Considered Options

1. Test permissions added to each family rule, one by one
2. One rule: a test dependency goes to a lower rank
3. No rule on test dependencies

## Decision Outcome

Chosen option: "One rule: a test dependency goes to a lower rank",
because the graph of tests then has no cycle
for the same reason as the graph of ordinary dependencies,
and the check compares two ranks for each edge
([DEPENDENCY-8](../reference/architecture/template.md)).

### Consequences

- Good, because the second consequence of the template,
  a graph without a cycle, then holds for test dependencies too,
  as the acyclic dependencies principle asks of packages
  ([Martin, 1996][martin-1996]).
- Good, because the rule needs the rank of each family and nothing else
  ([template](../reference/architecture/template.md)).
- Bad, because the test of an adapter or of a connector
  can depend neither on an application nor on another adapter,
  and writes its own stand-in, a test double
  ([Fowler, 2006][fowler-test-double]).

### Confirmation

The architecture test reports a test dependency
that does not go down a rank,
and a cycle between technical libraries.

## Pros and Cons of the Options

### Test permissions added to each family rule, one by one

- Good, because each family gets exactly the test permissions
  that its test doubles and harnesses need
  ([Fowler, Test Double][fowler-test-double]).
- Bad, because seven rules grow, and a cycle through test dependencies
  stays possible unless each permission goes down a rank
  ([Martin, 1996][martin-1996]).

### No rule on test dependencies

- Good, because it adds no rule to the template
  ([template](../reference/architecture/template.md)).
- Bad, because a test dependency can close a cycle
  that the graph of ordinary dependencies forbids
  ([Cargo, the manifest format][cargo-manifest]).

## More Information

Revisit if the cost of writing stand-ins
for the tests of adapters shows in the repository.

- [Cargo, the manifest format][cargo-manifest]
- [Fowler, 2006, Test Double][fowler-test-double]
- [Martin, 1996, Granularity][martin-1996]

[cargo-manifest]: https://doc.rust-lang.org/cargo/reference/manifest.html
[fowler-test-double]: https://martinfowler.com/bliki/TestDouble.html
[martin-1996]: https://staff.cs.utu.fi/~jounsmed/doos_06/material/Granularity.pdf
