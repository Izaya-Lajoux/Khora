# Revisions

This page states how one change reaches the universe:
the phases of an interval, the module that writes at each phase,
and the moment when a revision becomes visible.
[ADR 0021](../../decisions/0021-publish-each-change-as-a-committed-revision-with-one-writer.md)
and
[ADR 0022](../../decisions/0022-advance-the-universe-from-obligation-to-obligation.md)
decide this design.

## One change

The simulation owns the date and the revision of the universe.
The role numbers each change of the grants of a session,
and an offered order carries the number that it was offered under:
a change of role makes every older offer expire.
A view carries the revision, that number and the session.
An observation returns its offered orders from the same reading.
A reload starts a new session,
so a gesture of the earlier session cannot act on the universe.

| Phase | Module | What happens |
| --- | --- | --- |
| 1 · Collect | `role` | The requests of the session wait in a stable sequence, each confirmed order with its identity. |
| 2 · Decide | `role` | The role checks the active role, the permission, the target and the facts that the request needs, and the mandate for a decision of a living subject. |
| 3 · Prepare | `simulation` | The simulation reads one consistent revision, computes a candidate change up to the next safe date, and finds any earlier crossing, contact or deadline. |
| 4 · Settle | `simulation` | The simulation applies the law of simultaneous effects, checks the invariants and finds the consequences; a candidate that fails is refined or discarded. |
| 5 · Commit | `simulation`, then `role` | The simulation installs the physical change with its facts and causes; the role reconciles mandates, permissions and receipts. |
| 6 · Publish | `role`, then `presentation` | The role releases one coherent observation; the view may skip older images, while receipts and history stay available. |

One writer per session runs the six phases in sequence.
A reader sees the last complete revision
until the next revision is complete,
as a double buffer does ([Nystrom, 2014][nystrom-double-buffer]).
A candidate touches only the data that it changes:
no step copies the whole universe.

## Same date

At one date, the simulation settles first the contacts due,
then retires the identities that cease to exist,
then applies the external requests in their accepted sequence,
each with its immediate effects before the next one.
If advancing finds an earlier event,
the interval stops at that event and starts again from it.
A loop of zero duration that changes nothing
stops with a diagnostic.
Contacts that happen together settle as connected groups,
whatever the sequence of the requests
([COLLISION-8][collision]).

## Two writers

A later module may write facts of its own,
such as accounts beside the cargo of a transport.
A change with two writers over two sets of facts
then needs one coordinating use case:
it checks both revisions, prepares both changes,
and publishes both at one boundary, or discards both.
The previous committed state stays available
until both changes are installed,
and a checkpoint covers that same boundary.
A change that lasts a month becomes two dated facts,
a sale and an arrival, with the goods in transit between them.

## Rules

| Identifier | Rule | Example |
| --- | --- | --- |
| REVISION-1 | Every published change to the universe MUST belong to one committed revision at one date. | An impulse appears in the revision that applies it, at the date of its receipt. |
| REVISION-2 | A refused or failed change MUST leave no part of itself in any revision. | A refused impulse leaves no trace of an applied impulse. |
| REVISION-3 | A published revision MUST answer every query at its own date, and a reader MUST see the last complete revision until the next one is complete. | No view combines the moon of one date with the planet of another. |
| REVISION-4 | A change that two modules write MUST become visible at one boundary for both, or for neither. | A purchase never leaves the goods paid for and the cargo missing. |
| INTERVAL-1 | The simulation MUST end each interval at the earliest of the target date, a due obligation, a possible interaction and the limit of validity of a representation in use. | A request for a century cannot jump over a contact in its third year. |
| INTERVAL-2 | The integration step MUST NOT depend on the rate of the display or on how the host groups its updates. | Two windows at different refresh rates reach the same state at the same dates. |

## References

- [Specification, collision][collision]
- [Nystrom, 2014, Double Buffer][nystrom-double-buffer]

[collision]: ../specification/collision.md
[nystrom-double-buffer]: https://gameprogrammingpatterns.com/double-buffer.html
