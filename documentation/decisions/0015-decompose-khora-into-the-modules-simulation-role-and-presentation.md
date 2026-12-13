---
status: accepted
date: 2026-12-13
---

# Decompose Khôra into the modules simulation, role and presentation

## Context and Problem Statement

[ADR 0014](0014-structure-khora-as-a-modular-monolith-of-hexagonal-modules.md)
makes each orthogonal component of Khôra a module.
The decision list of the
[template](../reference/architecture/template.md)
classes the components of the product,
and three of them reach its last question:
the evolution of the universe,
what each player may perceive and decide,
and how a player perceives and acts.
Khôra has no history of commits for these components yet.
How many modules does the product have, and where do they part?

## Decision Drivers

- Each module writes its own data, and no other module writes it.
- Each module passes its tests with its neighbours replaced.
- The forecast change coupling of every pair
  stays at or below the threshold of the template.
- No change of focus or of view can grant a power,
  whatever the code of the view does.
- The universe runs with no player.
- Upkeep within the reach of one developer.

## Considered Options

1. One module for the whole product
2. Two modules: the simulation, and one module for the player
3. Three modules, with views written for each role
4. Three modules, with each role publishing its decisions as data
5. One module per phenomenon, such as gravity or collision

## Decision Outcome

Chosen option: "Three modules, with each role publishing
its decisions as data",
because it is the only option in which every pair of modules
meets the four conditions of orthogonality
with a forecast change coupling at or below 0.3,
and in which the code of the view has no way to write a grant.
The [modules](../reference/architecture/modules.md) page
gives the forecast and the record of each module,
and PRESENTATION-1 states the contract of the view.

### Consequences

- Good, because the view cannot write a mandate or a permission:
  the dependency rules keep the grants inside `role`
  ([DEPENDENCY-4](../reference/architecture/template.md),
  [VIEWPOINT-1](../reference/specification/observation.md)).
- Good, because `simulation` runs and passes its tests
  with no session, as information hiding asks of a module
  that hides one decision ([Parnas, 1972][parnas]).
- Good, because a new role on existing phenomena
  changes `role` alone in the forecast
  ([ROLE-4](../reference/specification/roles.md)).
- Good, because the presentation code stays apart
  from the code of the domain,
  which knows nothing of it ([Fowler, Separated Presentation][separated]).
- Bad, because an interface built for a genre
  ([ROLE-3](../reference/specification/roles.md))
  has to be expressible as data that the role publishes;
  a genre that needs a new kind of view changes two modules.
- Bad, because five connectors translate values
  between the three modules
  ([packages](../reference/architecture/packages.md)).

### Confirmation

Once the history holds fifty commits that touch two modules,
the change coupling that [Code Maat][code-maat] measures
stays at or below the threshold for every pair.

## Pros and Cons of the Options

### One module for the whole product

- Good, because it needs no connector,
  since a connector joins two modules
  ([CONNECTOR-1](../reference/architecture/template.md)).
- Bad, because laws, permissions and views then change
  in one module, although each is a separate decision
  likely to change ([Parnas, 1972][parnas]).
- Bad, because the architecture test reads only the graph of packages
  ([ADR 0018](0018-check-the-dependency-rules-with-an-architecture-test.md)),
  and a view and a grant would share one application.

### Two modules: the simulation, and one module for the player

- Good, because it needs two connectors instead of five
  ([ports](../reference/architecture/ports.md)).
- Bad, because the code that shows a situation
  and the code that decides what a role permits
  share one writer, against the separation of presentation code
  from domain code ([Fowler, Separated Presentation][separated]).

### Three modules, with views written for each role

- Good, because each role can draw exactly the view it wants
  ([modules](../reference/architecture/modules.md)).
- Bad, because every new role then changes both modules:
  the forecast change coupling of `role` and `presentation`
  reaches 0.60, above the threshold of 0.3
  ([modules](../reference/architecture/modules.md)).

### One module per phenomenon, such as gravity or collision

- Good, because each phenomenon would hide its own decisions
  ([Parnas, 1972][parnas]).
- Bad, because gravity, collision and the populations
  all write the same bodies,
  so their writes are not disjoint ([Bernstein, 1966][bernstein]).

## More Information

A role is a position from which a player acts,
in the way that a role of access control
is a collection of permissions ([NIST, RBAC][rbac]).

Revisit if the measured change coupling of `role`
and `presentation` exceeds 0.3,
or if a phenomenon comes to own data
that no other phenomenon writes, such as accounts of an economy.

- [Bernstein, 1966, Analysis of programs
  for parallel processing][bernstein]
- [Code Maat][code-maat]
- [Fowler, Separated Presentation][separated]
- [NIST, role-based access control,
  frequently asked questions][rbac]
- [Parnas, 1972, On the criteria to be used
  in decomposing systems into modules][parnas]

[bernstein]: https://www.scilit.net/publications/12b7d943e084581031adf9eb6fe3a55d
[code-maat]: https://github.com/adamtornhill/code-maat
[parnas]: https://www.cse.sc.edu/~mgv/csce590f20/ParnasCriteria.pdf
[rbac]: https://csrc.nist.gov/projects/role-based-access-control/faqs
[separated]: https://www.martinfowler.com/eaaDev/SeparatedPresentation.html
