---
status: accepted
date: 2026-12-12
---

# Structure Khôra as a modular monolith of hexagonal modules

## Context and Problem Statement

Khôra simulates one universe from the cell to the galaxy
and lets a player act on it from several roles.
One developer writes and keeps it for years.
Its parts change for different reasons:
a law of physics, a permission of a role, a view,
a technology such as the graphics card or the file system.
How does the program divide into parts,
and how do those parts depend on each other?

## Decision Drivers

- Upkeep within the reach of one developer.
- Boundaries that follow the reasons to change,
  so that one change stays inside one part.
- A technology that changes in one package,
  without touching a rule of the domain.
- Tests of each part with no window, no file and no graphics card.
- Boundaries that a tool can check at every push.
- Calls between parts that stay inside one process,
  since the simulation and the view share one machine.

## Considered Options

1. A layered monolith
2. A modular monolith of hexagonal modules, joined by connectors
3. Services that run in separate processes
4. One store of entities for the whole program, organised by plugins

## Decision Outcome

Chosen option: "A modular monolith of hexagonal modules,
joined by connectors",
because it draws the boundaries along the reasons to change,
keeps each technology at an adapter of one module,
keeps every call inside one process,
and gives rules that a tool decides on the graph of packages.
The [template](../reference/architecture/template.md)
states the forms, the tree and the rules
that this decision adopts.

### Consequences

- Good, because each module hides one design decision
  that is likely to change ([Parnas, 1972][parnas]).
- Good, because a technology changes at an adapter,
  and the application never sees it ([Cockburn, 2005][cockburn-2005]).
- Good, because all the code stays in one codebase
  with boundaries that are defined and respected
  ([Westeinde, 2019][shopify]).
- Good, because the rules of the template decide
  on the graph of packages that Cargo reports
  ([ADR 0018](0018-check-the-dependency-rules-with-an-architecture-test.md)).
- Bad, because a connector translates the values of two ports
  where a direct call would not
  ([Evans, 2015][evans-2015], anticorruption layer).
- Bad, because the configurators wire the adapters by hand
  ([Seemann, 2011][seemann]),
  and the tree holds 57 packages
  ([packages](../reference/architecture/packages.md)).

### Confirmation

The architecture test passes on every push,
and every package occupies one template node
([TEMPLATE-NODE-1](../reference/architecture/template.md)).

## Pros and Cons of the Options

### A layered monolith

- Good, because presentation, domain and data layers
  are a familiar split ([Fowler, 2015][fowler-layering]).
- Bad, because this layering does not suit the higher modules
  of a larger system, whose top level divides better
  into modules of the domain that are layered inside
  ([Fowler, 2015][fowler-layering]).
- Bad, because each feature then needs work in every layer
  ([Fowler, Conway's Law][conway]).

### Services that run in separate processes

- Good, because each service deploys on its own
  ([Lewis and Fowler, 2014][microservices]).
- Bad, because each call crosses a process boundary
  through a mechanism such as an HTTP interface
  ([Lewis and Fowler, 2014][microservices]).
- Bad, because systems built as services from the start
  have mostly ended in serious trouble,
  while successful ones began as a monolith
  ([Fowler, 2015][monolith-first]).

### One store of entities for the whole program, organised by plugins

- Good, because a plugin adds systems and configuration
  to one application object ([Bevy, Plugin][bevy-plugin]).
- Bad, because a system reaches every entity
  that carries the components it names ([hecs][hecs]),
  so the store gives no boundary of ownership between parts.

## More Information

[ADR 0015](0015-decompose-khora-into-the-modules-simulation-role-and-presentation.md)
applies the decision list of the template to Khôra.

Revisit if a module has to run in another process or on another host,
or if a measurement shows that connectors cost more
than the boundaries protect.

- [Bevy, the trait Plugin][bevy-plugin]
- [Cockburn, 2005, Hexagonal architecture][cockburn-2005]
- [Evans, 2015, Domain-Driven Design Reference][evans-2015]
- [Fowler, 2015, Monolith First][monolith-first]
- [Fowler, 2015, Presentation Domain Data Layering][fowler-layering]
- [Fowler, Conway's Law][conway]
- [hecs, a minimal entity component system][hecs]
- [Lewis and Fowler, 2014, Microservices][microservices]
- [Parnas, 1972, On the criteria to be used
  in decomposing systems into modules][parnas]
- [Seemann, 2011, Composition Root][seemann]
- [Westeinde, 2019, Deconstructing the Monolith][shopify]

[bevy-plugin]: https://docs.rs/bevy/latest/bevy/app/trait.Plugin.html
[cockburn-2005]: https://gist.github.com/timabell/4f6b6d222b7742f4784b3b306a0cfd43
[conway]: https://martinfowler.com/bliki/ConwaysLaw.html
[evans-2015]: https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf
[fowler-layering]: https://martinfowler.com/bliki/PresentationDomainDataLayering.html
[hecs]: https://docs.rs/hecs/latest/hecs/
[microservices]: https://www.martinfowler.com/articles/microservices.html
[monolith-first]: https://www.martinfowler.com/bliki/MonolithFirst.html
[parnas]: https://www.cse.sc.edu/~mgv/csce590f20/ParnasCriteria.pdf
[seemann]: https://blog.ploeh.dk/2011/07/28/CompositionRoot/
[shopify]: https://shopify.engineering/deconstructing-monolith-designing-software-maximizes-developer-productivity
