# Modules

This page passes the components of Khôra through the decision list
of the [template](template.md),
states the modules that result and records each one.
[ADR 0015](../../decisions/0015-decompose-khora-into-the-modules-simulation-role-and-presentation.md)
chooses this decomposition.

## Components and their forms

Columns 1 to 5 are the questions q1 to q5 of the template:
1 the technology, 2 the assembly, 3 the absence of a domain rule,
4 the sharing by agreement, 5 the variation of a rule.
A dash marks a question that the list did not reach.

| Component | 1 | 2 | 3 | 4 | 5 | Form |
| --- | --- | --- | --- | --- | --- | --- |
| Evolution of the universe: timeline, bodies, containers, frames, laws, obligations | no | no | no | no | no | Module `simulation` |
| Contacts and mergers of bodies | no | no | no | no | no | Joins `simulation`: it writes the bodies that the evolution writes |
| Galactic populations, their members and their light | no | no | no | no | no | Joins `simulation`: it writes the populations that gravity evolves |
| Levels of resolution in use and their deadlines | no | no | no | no | no | Joins `simulation`: a change of level writes the state that the evolution writes |
| Chronicle of facts and causes | no | no | no | no | no | Joins `simulation`: the simulation records each fact and its causes in the commit that produces it |
| Evaluation of gravitational accelerations | no | no | no | no | yes | Policy of `simulation` |
| Integration scheme | no | no | no | no | yes | Policy of `simulation` |
| Detection of the first contact | no | no | no | no | yes | Policy of `simulation` |
| Choice among admissible representations | no | no | no | no | yes | Policy of `simulation` |
| Sessions, roles, mandates, orders, receipts and saves | no | no | no | no | no | Module `role` |
| Views, focus, viewpoint, tracking frame, selection and drafts of orders | no | no | no | no | no | Module `presentation` |
| Checks, fixes and builds of the repository | no | no | no | no | no | Module `toolchain` |
| Evaluation of the dependency rules | no | no | no | no | no | Joins `toolchain`: it writes nothing of its own |
| Date, duration, revision identifier, persistent identifier, mass parameter, exact position, sealed answer | no | no | no | yes | — | Shared kernel |
| Vector algebra, spatial index | no | no | yes | — | — | Technical library or external package, chosen at first use |
| Window and drawing through Vulkan | yes | — | — | — | — | Driving adapter `vulkan` |
| Text exchanged on the standard streams | yes | — | — | — | — | Driving adapter `standard-streams` |
| Monotonic clock of the host | yes | — | — | — | — | Driving adapter `monotonic-clock` |
| Saves in files | yes | — | — | — | — | Driven adapter `file-system` |
| Evaluation of accelerations on the graphics card | yes | — | — | — | — | Driven adapter `vulkan` |
| Calls from one module to another | yes | — | — | — | — | Connectors: their driven actor is a module |
| Graph of the workspace, read from Cargo | yes | — | — | — | — | Driven adapter `cargo` |
| Assemblies for play, for runs without a person and for development | no | yes | — | — | — | Configurators `interactive`, `batch`, `development` |

## Orthogonality

**Disjoint writes.**
O(X) is the set of data that X writes.

| Module | O(module) |
| --- | --- |
| `simulation` | Dates, identities, bodies, containers and frames, populations, representations in use, obligations, error budgets, facts and their causes |
| `role` | Sessions, active roles, mandates and grants, requested paces, orders, receipts, saves |
| `presentation` | Focus, viewpoint, tracking frame, selection, drafts of orders, layout |
| `toolchain` | Reports of checks, artifacts of builds |

The four sets are pairwise disjoint.
The five components that join `simulation`
write data of the evolution, or have none of their own,
so they fail this condition.

**Separate tests.**
Each module passes its tests with its neighbours
replaced by test doubles:
`simulation` with no session,
`role` with scripted outcomes in place of the simulation,
`presentation` with recorded observations and no window,
`toolchain` with test doubles in place of its tools.

**Isolated internal changes.**
A module reaches another only through a connector,
which sees two ports and never the inside of a module
(DEPENDENCY-4).

**Distinct reasons to change.**
Khôra has no history of commits for these modules yet,
so a forecast applies the change coupling of the template
to fifteen expected changes.
The presentation column assumes the contract of PRESENTATION-1;
the last column says what the presentation would also change
without that contract.

| Expected change | `simulation` | `role` | `presentation` | Without PRESENTATION-1 |
| --- | --- | --- | --- | --- |
| 1 · Replace direct summation by a tree for the galaxy | yes | | | |
| 2 · Add contacts and mergers of bodies | yes | | yes | |
| 3 · Add galactic populations and diffuse light | yes | | yes | |
| 4 · Add a relativistic correction for tight binaries | yes | | | |
| 5 · Evaluate accelerations on the graphics card | yes | | | |
| 6 · Add the behaviour of organisms | yes | | | |
| 7 · Add the colony role on existing phenomena | | yes | | presentation too |
| 8 · Add the wanderer role on existing phenomena | | yes | | presentation too |
| 9 · Add delegation to living subjects | | yes | | presentation too |
| 10 · Add the instrument view | yes | yes | yes | |
| 11 · Add a text front end on the standard streams | | | yes | |
| 12 · Name branches of saves | | yes | | presentation too |
| 13 · Change the unit of dates for the molecular scale | yes | | | |
| 14 · Rank what pulls a body | yes | | | presentation too |
| 15 · Bind an order to the revision that its preview read | | yes | yes | |

| Pair | Forecast ĉ | Without PRESENTATION-1 |
| --- | --- | --- |
| `simulation`, `role` | 1/14 ≈ 0.07 | 1/14 ≈ 0.07 |
| `simulation`, `presentation` | 3/11 ≈ 0.27 | 4/15 ≈ 0.27 |
| `role`, `presentation` | 2/9 ≈ 0.22 | 6/10 = 0.60 |

With PRESENTATION-1, every pair stays at or below s = 0.3.
Without it, `role` and `presentation` would fail MODULE-2.
Change 13 touches the shared kernel as well as `simulation`:
the date carries one meaning in the three modules.
No expected change of the product touches `toolchain`.

## Records

**`simulation`**

| Field | Content |
| --- | --- |
| Definition | Evolves the universe along its timeline, with or without a player, and records what happens and why. |
| Form | Module: the last question, orthogonal to the three other modules. |
| Subdomain | Core domain. |
| Template node | `simulation/` |
| Reason to change | A law, a representation or a level of resolution of a phenomenon. |
| Writes | Dates, identities, bodies, containers and frames, populations, representations in use, obligations, error budgets, facts and their causes. |
| Reads | Dated interventions and requests for detail, through its driving ports; types of the shared kernel. |
| Offers | `for-evolving-universes`, `for-inspecting-universes`. |
| Requires | `for-evaluating-accelerations`. |
| Invariants | One timeline ([TIMELINE-1][universe]); one writer, which publishes each revision whole, and readers that each read the last revision published, with no lock held while they read ([REVISION-3][revisions], [ADR 0021](../../decisions/0021-publish-each-change-as-a-committed-revision-with-one-writer.md)); each interaction counted once ([RESOLUTION-15][resolution]); the count of represented bodies ([POPULATION-1][galaxy]). |
| Test of orthogonality | Its test suite passes with no session, with a test double in place of the graphics card. |
| Open questions | Where does a cheaper representation stop being safe, for each phenomenon still to write? |
| What would refute it | Having to write a mandate, an order or a receipt. |

**`role`**

| Field | Content |
| --- | --- |
| Definition | Binds a player to a universe through a session and a role, decides which orders the role allows, and records the outcome of each order. |
| Form | Module: the last question, orthogonal to the three other modules. |
| Subdomain | Core domain. |
| Template node | `role/` |
| Reason to change | What a role perceives, decides and may initiate, and how a player enters, changes or leaves a role. |
| Writes | Sessions, active roles, mandates and grants, requested paces, orders, receipts, saves. |
| Reads | Revisions, observations, previews and checkpoints, through its driven ports; elapsed time from the host clock. |
| Offers | `for-running-sessions`, `for-managing-sessions`, `for-issuing-orders`, `for-observing-universes`. |
| Requires | `for-advancing-universes`, `for-reading-universes`, `for-storing-saves`. |
| Invariants | At most one effective controller for an exclusive decision of a living subject; an order takes effect at most once ([ORDER-4][roles]); each intervention carries its own permission. |
| Test of orthogonality | Its test suite passes with scripted outcomes in place of the simulation, a target that disappears included. |
| Open questions | Which decisions can a later role delegate on their own? |
| What would refute it | An autonomous process that has to run on after its session ends: it belongs in `simulation`. |

**`presentation`**

| Field | Content |
| --- | --- |
| Definition | Turns the situation of a player into something to perceive and to act on, and keeps each offered order bound to its meaning until the player confirms it. Its domain writes dates, paces, masses and distances for the player, masses in kilograms with the uncertainty of G, turns an exact position into metres from an anchor for display, then frames those metres in binary32 for the graphics card, the only roundings of a position for a view, which nothing turns back into a position, and its drafts of orders turn a mass in kilograms into a mass parameter. |
| Form | Module: the last question, orthogonal to the three other modules under PRESENTATION-1. |
| Subdomain | Supporting subdomain. |
| Template node | `presentation/` |
| Reason to change | A task of a player needs another view or another way to act. |
| Writes | Focus, viewpoint, tracking frame, selection, drafts of orders, layout. |
| Reads | Observations, offered orders, receipts and refusals, through its driven ports. |
| Offers | `for-playing-sessions`. |
| Requires | `for-observing-universes`, `for-issuing-orders`, `for-managing-sessions`. |
| Invariants | Every submitted order means what the view offered ([ORDER-1][roles]); a change of focus grants nothing ([VIEWPOINT-1][observation]); its domain alone holds G, and every order leaves in mass parameters ([GRAVITY-3][gravity], [ADR 0038](../../decisions/0038-carry-the-mass-parameter-and-keep-g-in-the-presentation.md)). |
| Test of orthogonality | Its test suite passes against recorded observations and refusals, with no window. |
| Open questions | Which information belongs on screen for each role? |
| What would refute it | A change of device that alters what a player may do: that decision moves back to `role`. |

**`toolchain`**

| Field | Content |
| --- | --- |
| Definition | Runs the checks, fixes and builds of the repository, the architecture test among the checks. |
| Form | Module: the last question, orthogonal to the three other modules. |
| Subdomain | No subdomain: infrastructure of development. |
| Template node | `toolchain/` |
| Reason to change | A check, a fix, a build or a command of the repository. |
| Writes | Reports of checks, artifacts of builds. |
| Reads | The working tree and its history, and the graph of the workspace, through its driven ports. |
| Offers | `for-operating-repository`. |
| Requires | `for-executing-jobs`, `for-inspecting-changes`, `for-reporting-progress`, `for-reading-workspaces`. |
| Invariants | A run of the checks goes to the end and reports each failure. |
| Test of orthogonality | Its tests pass with test doubles in place of the development shell, Git, the terminal and Cargo. |
| Open questions | — |
| What would refute it | A check that needs code of the product. |

**The shared kernel and the adapters.**

FORM-3 asks for a record before the first code of each component.
The components of INCREMENT-1 that are no module
take one column each.

| Field | Shared kernel | `monotonic-clock` | `standard-streams` | `vulkan` of `presentation` | Connectors | `cargo` |
| --- | --- | --- | --- | --- | --- | --- |
| Definition | The types that the three modules of the product carry with one meaning. | Runs the session of `role` on the monotonic clock of the host. | Plays a session from lines of text on the standard streams. | Plays a session in a window, and draws it through Vulkan. | Translates the values of one port into those of a driving port of another module. | Reads the graph of the workspace from `cargo metadata`. |
| Form | Shared kernel: q4. | Driving adapter: q1. | Driving adapter: q1. | Driving adapter: q1. | Driven adapters: q1, whose driven actor is a module. | Driven adapter: q1. |
| Subdomain | Core domain, shared by agreement. | No subdomain: infrastructure. | No subdomain: infrastructure. | No subdomain: infrastructure. | No subdomain: infrastructure. | No subdomain: infrastructure. |
| Template node | `shared-kernel/` | `role/driving-adapters/for-running-sessions/monotonic-clock/` | `presentation/driving-adapters/for-playing-sessions/standard-streams/` | `presentation/driving-adapters/for-playing-sessions/vulkan/` | `<module>/driven-adapters/<driven-purpose>/<other-module>/` | `toolchain/driven-adapters/for-reading-workspaces/cargo/` |
| Reason to change | The meaning of a date, a duration, a revision, a mass parameter, an exact position or a sealed answer. | The clock of a platform. | The syntax of the requests or of the views. | The windowing system, or Vulkan. | A change of either port. | The output format of Cargo. |
| Writes | Nothing. | Nothing. | The standard output. | The window. | Nothing. | Nothing. |
| Reads | Nothing. | The monotonic clock. | The standard input. | The events of the window. | The answers of the port called. | The manifests, through Cargo. |
| Offers | Its types. | Nothing. | Nothing. | Nothing. | Its driven port. | `for-reading-workspaces`. |
| Requires | Nothing. | `for-running-sessions`. | `for-playing-sessions`. | `for-playing-sessions`. | One driving port of another module. | Cargo. |
| Invariants | Types only (DEPENDENCY-6); a mass parameter is zero or a normal binary32 number greater than zero; an exact position holds a cell code of 63 bits and offsets in [0, 1); a sealed answer gives its payload only with its date. | The only source of elapsed time (CLOCK-1). | One view for each request. | The window holds the loop of the program. | No rule of either module. | The format version 1. |
| Test of orthogonality | — | Its port has a harness without it. | The batch configuration runs without a window. | Its port has a harness without it. | Each module passes its tests with a test double in place of the connector. | `toolchain` passes its tests with its test double. |
| Open questions | — | — | — | Which text stays in the title once Vulkan draws the view? | — | — |
| What would refute its form | A function that decides a domain rule. | A rule about the pace. | A rule about what a role allows. | A rule about what a role allows. | A rule of a module. | A rule of the architecture. |

## Policies of the simulation

| Policy | Realisations | Decision |
| --- | --- | --- |
| Evaluation of gravitational accelerations | Direct summation, which is the reference model ([GRAVITY-1][gravity]); a Barnes–Hut tree with quadrupoles; a symmetric Cartesian fast multipole method; an evaluation on the graphics card, which calls `for-evaluating-accelerations` | [ADR 0024](../../decisions/0024-compute-gravity-on-one-spatial-hierarchy-against-direct-summation.md), [ADR 0027](../../decisions/0026-keep-a-complete-processor-path-for-the-physics.md) |
| Integration scheme | Kick-drift-kick with one shared step; hierarchical splitting of the step once a comparison admits it | [ADR 0022](../../decisions/0022-advance-the-universe-from-obligation-to-obligation.md) |
| Detection of the first contact | Search of overlapping swept envelopes along the integrated paths, over the spatial hierarchy | [ADR 0024](../../decisions/0024-compute-gravity-on-one-spatial-hierarchy-against-direct-summation.md) |
| Choice among admissible representations | The cheapest admissible representation over the interval, the cost of a change of level included | [ADR 0022](../../decisions/0022-advance-the-universe-from-obligation-to-obligation.md) |

## Shared kernel and libraries

The shared kernel holds seven types,
which the three modules of the product carry with one meaning:
the date, as an epoch and an integer count
of the unit that the universe declares;
the duration; the revision identifier;
the persistent identifier of an entity;
the mass parameter of a body, in m³ s⁻²,
zero or a normal binary32 number greater than zero
([ADR 0038](../../decisions/0038-carry-the-mass-parameter-and-keep-g-in-the-presentation.md));
the exact position, the bits of a cell code and its offsets
with the frame that holds them,
which no reader rounds on the way
([POSITION-3][universe]);
and the sealed answer, an answer of the simulation
tied to its revision, its date, the unit of that date and its scope,
whose payload leaves only with its date
([OBSERVATION-1][observation]).
It holds no function that decides a domain rule
(DEPENDENCY-6):
the constructors of the mass parameter and of the exact position
keep the invariant that defines each type, as a value object does,
and decide no rule of a module.

Khôra has no technical library yet.
Vector algebra and the spatial index are generic subdomains:
at first use, each becomes an external package
in the closed list of the package that uses it,
or a technical library when no external package fits.

## Rules of ownership

| Identifier | Rule | Example |
| --- | --- | --- |
| OWNERSHIP-1 | Each authoritative datum MUST have one module that writes it, and inside that module one writer at a time. | The simulation alone writes the date; the role reads it. |
| OWNERSHIP-2 | Every other representation of a datum, such as an index, a cache, a column for vector instructions or a published observation, MUST name its source and the revision that it derives from. | A spatial index rebuilt after a reload names the revision it reflects. |
| IDENTITY-1 | A persistent identifier MUST name one entity for the whole history of a universe, and MUST NOT derive from a storage handle, a row, a sort sequence or a drawing index. | Rebuilding the store of entities in another sequence keeps every link of the chronicle. |
| PRESENTATION-1 | The presentation MUST NOT hold a rule about what a role allows, and MUST show the decisions, targets, constraints and reasons that the role publishes with each observation. | A new role adds its decisions to the observation, and the presentation shows them with no change of its own. |

## References

- [Specification, universe][universe]
- [Specification, resolution][resolution]
- [Specification, gravity][gravity]
- [Specification, galaxy][galaxy]
- [Specification, roles][roles]
- [Specification, observation][observation]

[universe]: ../specification/universe.md
[resolution]: ../specification/resolution.md
[gravity]: ../specification/gravity.md
[galaxy]: ../specification/galaxy.md
[roles]: ../specification/roles.md
[observation]: ../specification/observation.md
[revisions]: revisions.md
