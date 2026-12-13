---
status: accepted
date: 2026-12-13
---

# Keep the store of entities private to its module

## Context and Problem Statement

Khôra composes many kinds of entities:
bodies, members of populations, later organisms and towns.
An entity component system stores components on entities
and runs systems over the entities that carry chosen components.
Several modules may need such a store:
the simulation for the universe,
the presentation for what it draws.
Where does a store of entities live?

## Decision Drivers

- One module writes each datum
  ([OWNERSHIP-1](../reference/architecture/modules.md)).
- A persistent identity survives a reload and any reordering
  ([IDENTITY-1](../reference/architecture/modules.md)).
- The layout of data stays free to follow each computation.
- No framework owns the program, its store or its main loop.

## Considered Options

1. A store private to each module that owns entities
2. One store shared by every module
3. A framework that owns the store, the schedule and the main loop

## Decision Outcome

Chosen option: "A store private to each module that owns entities",
because ownership then follows the modules,
and the module can start with plain columns for each kind of entity
and adopt an entity component system inside itself
when the kinds multiply, without changing a port.

### Consequences

- Good, because the store of the simulation
  and the store of what the view draws stay apart,
  and the view can rebuild its own from an observation,
  as Bevy draws from a sub-application
  that exchanges data with the main one
  ([Bevy, RenderPlugin][bevy-render]).
- Good, because a library of entity component system
  can live inside one module, organised as that module wants
  ([hecs][hecs]).
- Good, because a handle of the store never crosses a port
  ([PORT-3](../reference/architecture/ports.md)),
  so the persistent identifier is the only name
  that facts, orders and saves carry.
- Bad, because the module translates between its handles
  and persistent identifiers at each port
  ([IDENTITY-1](../reference/architecture/modules.md)).
- Bad, because two modules that need to visit the same entities
  at every step reveal a wrong boundary, which this option cannot hide
  ([MODULE-2](../reference/architecture/template.md)).

### Confirmation

Rebuilding the store of the simulation in another sequence
keeps every link of the chronicle and every receipt.

## Pros and Cons of the Options

### One store shared by every module

- Good, because systems in place of the applications
  reach every entity that carries a set of components
  with one query ([bevy_hecs][bevy-hecs]).
- Bad, because any system may write any component it names
  ([hecs][hecs]),
  so one writer per datum holds only by convention.

### A framework that owns the store, the schedule and the main loop

- Good, because plugins add systems and configuration
  to one ready application ([Bevy, Plugin][bevy-plugin]).
- Bad, because the framework draws through wgpu
  ([Bevy, RenderPlugin][bevy-render]),
  which [ADR 0025](0025-program-the-graphics-card-through-vulkan.md)
  does not choose.
- Bad, because the runner of the framework provides the main loop
  ([Bevy, App][bevy-app]),
  and the loop and the store then belong to no module.

## More Information

[Martin, 2007][martin-2007] presents entity systems
as a way to rewrite the logic of a program long after its release.

- [Bevy, RenderPlugin][bevy-render]
- [Bevy, the structure App][bevy-app]
- [Bevy, the trait Plugin][bevy-plugin]
- [bevy_hecs][bevy-hecs]
- [hecs][hecs]
- [Martin, 2007, Entity Systems are the future
  of MMOG development][martin-2007]

[bevy-app]: https://docs.rs/bevy/latest/bevy/app/struct.App.html
[bevy-hecs]: https://docs.rs/bevy_hecs
[bevy-plugin]: https://docs.rs/bevy/latest/bevy/app/trait.Plugin.html
[bevy-render]: https://docs.rs/bevy/latest/bevy/render/struct.RenderPlugin.html
[hecs]: https://docs.rs/hecs/latest/hecs/
[martin-2007]: https://t-machine.org/index.php/2007/09/03/entity-systems-are-the-future-of-mmog-development-part-1/
