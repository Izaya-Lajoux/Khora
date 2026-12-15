# Ports

This page states who calls whom across the boundaries of the modules,
what crosses each port, and what each port can refuse.
The [packages](packages.md) page gives the template node of each port.

## Callers

A row reads from left to right.
A connector translates the values of the port that requires it
and calls exactly one driving port of another module.
Only a configurator sees the applications and the adapters together.

| Caller | Driving adapter, or driven port and its adapter | Driving port called |
| --- | --- | --- |
| A player at a window | `presentation`, driving adapter `vulkan` | `presentation`, `for-playing-sessions` |
| A person or a script on the standard streams | `presentation`, driving adapter `standard-streams` | `presentation`, `for-playing-sessions` |
| `presentation` | `for-observing-universes`, connector `role` | `role`, `for-observing-universes` |
| `presentation` | `for-issuing-orders`, connector `role` | `role`, `for-issuing-orders` |
| `presentation` | `for-managing-sessions`, connector `role` | `role`, `for-managing-sessions` |
| The monotonic clock of the host | `role`, driving adapter `monotonic-clock` | `role`, `for-running-sessions` |
| `role` | `for-advancing-universes`, connector `simulation` | `simulation`, `for-evolving-universes` |
| `role` | `for-reading-universes`, connector `simulation` | `simulation`, `for-inspecting-universes` |
| `role` | `for-storing-saves`, adapter `file-system` | — |
| `simulation` | `for-evaluating-accelerations`, adapter `vulkan` | — |
| A developer, or continuous integration | `toolchain`, driving adapter `command-line` | `toolchain`, `for-operating-repository` |
| `toolchain` | `for-reading-workspaces`, adapter `cargo` | — |

The other driven ports of `toolchain` and their adapters
are documented in the code of their packages.

## What crosses each port

| Port | Request | Answer | Refusal or limit |
| --- | --- | --- | --- |
| `simulation`, `for-evolving-universes` | Start a universe from a recipe or from a checkpoint, a recipe in exact numbers, with no position and no floating-point number but the mass parameter of each body, a binary32 that the shared kernel states exactly ([ADR 0038](../../decisions/0038-carry-the-mass-parameter-and-keep-g-in-the-presentation.md), CRITERION-UNIVERSE-8); advance towards a date under a work allowance; apply a dated intervention; refine a region | The date reached, the committed revision, its facts, the retired identities and the next bound on progress | A base revision that no longer holds, a recipe that the simulation cannot hold, a singular initial state, an invalid checkpoint, an unsafe step |
| `simulation`, `for-inspecting-universes` | A revision with a scope and fields; or an intervention to preview; or a question about causes; or a request for a checkpoint. Offered so far: the facts of a revision in the root frame of the universe, for two fields, its bodies and their trail | Immutable facts, sealed with their revision, their date and their scope, every field read at that one revision: each body with its persistent identifier, its mass parameter, its exact position and its velocity in metres per second; the trail up to the revision, each row a date and the exact position and segment of each body, with the window that the simulation retains. Later: a preview, the bounded prediction tied to its revision; the causes that the simulation recorded; or a consistent checkpoint | An expired revision, named with the oldest retained: the trail retains a window of revisions, the bodies only the last one; a revision not yet committed, named with the newest; an incompatible scope, named with the root frame; a request not yet offered: a preview, causes, a checkpoint or the predicted path. Later: evidence too weak for the precision requested |
| `simulation`, `for-evaluating-accelerations` | The positions and mass parameters of the sources, the targets and the date of the force | The accelerations of the targets and a numerical status | A lost device or an unsupported precision: the policy evaluates on the processor |
| `role`, `for-running-sessions` | The elapsed monotonic time and the work allowance of the host | The date reached, the progress still owed, the pace achieved and the limit that bound it | A pause, an interrupted interval, a pace that the machine cannot hold |
| `role`, `for-managing-sessions` | Start, load, save, pause, resume, set a pace, change role, end | The new state of the session with its first observation, or the progress of a save | A universe that cannot start, with its reason; an unknown or damaged save, a role that the universe does not offer, an ineligible living subject |
| `role`, `for-issuing-orders` | A request for a preview, or an order: the identity of the request, the session, the observed revision, the intended decision or intervention, an explicit target, parameters and preconditions | A preview tied to its revision; then a receipt: applied at a revision and a date, or refused with a reason | A changed role, a missing mandate, an invalid quantity, a retired target, a preview that no longer holds |
| `role`, `for-observing-universes` | The session, the focus, the frame, the region, the interests, the known revision and a budget of detail | One permitted projection with its date and revision, the bodies that it shows at their exact positions, which the presentation alone rounds for display, the rows of their trail up to that revision, each a date and the exact position and segment of each body, read in the same answer, the orders it offers with their targets, constraints and reasons, and a continuation when it is partial | Facts beyond the perception of the role; a revision that the universe does not answer |
| `role`, `for-advancing-universes` and `for-reading-universes` | As the two driving ports of `simulation`, in the terms of `role` | As the two driving ports of `simulation` | As the two driving ports of `simulation` |
| `role`, `for-storing-saves` | Write one complete save file and put it in place by renaming it, or read a named save | The durable identifier of the save, or its verified contents | A missing, damaged or unsupported save, an incomplete write |
| `presentation`, `for-playing-sessions` | Open a view, change the focus, edit a draft of an order, confirm a bound order | A view with text, spatial data, offered orders, constraints and feedback; the spatial data so far, a drawing of the bodies and the lines of their trail, framed by the presentation in binary32 in a square of the view, which a front end only fits to its window | An offer that expired: the view refreshes without substituting a target |
| `toolchain`, `for-reading-workspaces` | The root of the workspace | Its packages with their paths, their dependencies with their kinds, and their closed lists | A manifest that Cargo cannot read |

The values of a conversation belong to its port.
A connector translates them where two meanings differ,
and the shared kernel carries the seven types
that the three modules of the product share.
The two connectors of `role` reach the same simulation:
the connector of `for-advancing-universes` holds its one writer,
and the connector of `for-reading-universes`
a reader of the revisions that the writer publishes
([ADR 0021](../../decisions/0021-publish-each-change-as-a-committed-revision-with-one-writer.md)).
The three connectors of `presentation` reach the same role.

## Rules

| Identifier | Rule | Example |
| --- | --- | --- |
| PORT-2 | A caller SHOULD NOT call an operation of a port once per element in the innermost loop of a computation, and each operation SHOULD take or return the whole set. | The simulation sends the positions of all the sources of an interval to `for-evaluating-accelerations` in one call. |
| PORT-3 | A port MUST carry values that it defines or that the shared kernel defines, and MUST NOT carry a reference to mutable state, a lock, a query of an entity component system or a handle of the graphics card. | An observation carries identities and positions, never a pointer into the store of the simulation. |
| PORT-4 | Every order MUST carry the authority that it relies on, a mandate for a decision of a living subject or a permission for an intervention, and MUST NOT take authority from the identifier of a selected entity. | Selecting a comet and pressing a key gives no power over the comet. |
| CLOCK-1 | The monotonic clock of the host MUST be the only source of elapsed wall-clock time for a session, and a player MUST NOT supply elapsed time. | A player asks for a faster pace; the clock alone says how much time has passed. |
| CLOCK-2 | A session MUST keep one clock, whatever the number of front ends that observe it. | A second view of the same session starts no second clock. |

A port starts with the operations that the current increment uses.
A family of requests with its own caller,
its own rule of authorisation and its own history of change
receives a port of its own and a matching harness,
and keeps the identity of requests and the meaning of receipts.
[Cockburn, 2025][cockburn-2025] names a port
by the purpose of its conversation.

## References

- [Cockburn, 2025,
  Hexagonal Architecture (Ports & Adapters)][cockburn-2025]

[cockburn-2025]: https://alistaircockburn.com/Talk%202025-11%20Hexagonal.pdf
