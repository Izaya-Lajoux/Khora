# Architecture

This architecture describes how Khôra is built:
one process, one workspace of packages,
and four modules that each follow the same hexagonal template.

```text
 window, text                 monotonic clock
      │                              │
      ▼                              ▼
 presentation ─────────────────► role ─────────► simulation
                                     │                 │
                                     ▼                 ▼
                                file system       graphics card

 toolchain: checks, fixes and builds of the repository
```

An arrow goes from the caller to the called.
Between two modules, an arrow is a connector:
a driven adapter of one module
that calls a driving port of the next module.
Between a module and a technology, an arrow is an adapter.
`simulation` evolves the universe with or without a player.
`role` decides what each player may perceive and do.
`presentation` shows the situation of a player
and turns gestures into orders.
`toolchain` runs the checks, the fixes and the builds,
the architecture test among them.

## Pages

| Page | Question that it answers | Topics |
| --- | --- | --- |
| [Template](template.md) | How does a component receive a form, and what may each form depend on? | `FORM`, `MODULE`, `EXTERNAL-PACKAGE`, `DEPENDENCY`, `REALISATION`, `PORT`, `TEMPLATE-NODE`, `CONNECTOR`, `NAME` |
| [Modules](modules.md) | Which modules does Khôra have, and why these? | `OWNERSHIP`, `IDENTITY`, `PRESENTATION` |
| [Packages](packages.md) | Which packages, where, depending on what, and connected how? | — |
| [Ports](ports.md) | Who calls whom, and what crosses each port? | `PORT`, `CLOCK` |
| [Revisions](revisions.md) | How does one change reach the universe? | `REVISION`, `INTERVAL` |
| [Numerics](numerics.md) | How does the simulation hold a position, step its time and round its numbers? | `CELL`, `STEP`, `ROUNDING` |

A rule has an identifier made of a topic and a number,
as in the [specification](../specification/README.md),
and no identifier repeats a topic of the specification.
The [decisions](../../decisions/) record why the architecture
takes this shape,
the [test strategy](../test-strategy/README.md) states
how a result confirms each rule and each decision,
and the [glossary](../glossary.md) defines every term.
