---
status: accepted
date: 2026-12-13
---

# Publish each change as a committed revision with one writer

## Context and Problem Statement

The simulation changes the universe while the view reads it,
the role checks orders against it,
and a save copies it.
Several workers may compute parts of one interval.
A player who sees a moon at one date
and its planet at another, or a purchase half applied,
sees a universe that never existed.
How do changes reach the universe and its readers?

## Decision Drivers

- No reader sees a state that mixes two dates
  ([REVISION-3](../reference/architecture/revisions.md)).
- A refused or failed change leaves nothing behind
  ([REVISION-2](../reference/architecture/revisions.md)).
- No contention between the simulation and the view.
- Results that do not depend on the number of workers
  ([ADR 0028](0028-make-results-independent-of-scheduling.md)).
- A save taken at a clean boundary.

## Considered Options

1. Shared state behind locks, read while the simulation writes it
2. One writer per session commits revisions,
   and readers see the last complete revision
3. A log of events as the state, rebuilt by replay
4. A complete copy of the universe at each step

## Decision Outcome

Chosen option: "One writer per session commits revisions,
and readers see the last complete revision",
because it removes contention on writes,
and a reader can never observe a change in progress.
The [revisions](../reference/architecture/revisions.md) page
states the phases and the rules.

### Consequences

- Good, because one execution context owns every mutation,
  which removes the contention of several writers
  on one item of data ([Thompson, 2011][single-writer]).
- Good, because a series of changes appears
  to readers as one instantaneous step
  ([Nystrom, 2014][double-buffer]).
- Good, because each receipt names the revision that applied its order
  ([ORDER-3](../reference/specification/roles.md)).
- Bad, because one writer runs the commit in sequence:
  workers prepare proposals that the writer installs
  ([Thompson, 2011][single-writer]).
- Bad, because the last complete revision stays in memory
  beside the one in preparation,
  within the budget of PERFORMANCE-11
  ([performance](../reference/specification/performance.md)).

### Confirmation

A test that reads the universe while an interval commits
never observes two dates in one answer.

## Pros and Cons of the Options

### Shared state behind locks, read while the simulation writes it

- Good, because it keeps no second copy of the state,
  as a double buffer does
  ([Nystrom, Double Buffer][double-buffer]).
- Bad, because mutual exclusion queues the writers
  as contention grows ([Thompson, 2011][single-writer]).
- Bad, because a reader between two locks can see a change half applied
  ([Nystrom, Double Buffer][double-buffer]).

### A log of events as the state, rebuilt by replay

- Good, because every change stays on record,
  and any past state can be rebuilt ([Fowler, 2005][event-sourcing]).
- Bad, because rebuilding the current state by replaying every event
  takes too long in practice ([Fowler, 2011][lmax]),
  and a checkpoint holds states, not a log of orders alone
  ([SAVE-4](../reference/specification/save.md)).

### A complete copy of the universe at each step

- Good, because every reader holds a consistent state
  ([Nystrom, Double Buffer][double-buffer]).
- Bad, because each step copies every body, changed or not:
  the 2²¹ stars of the spherical baseline,
  at 48 bytes per body, make 96 MiB per step
  ([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md),
  [performance](../reference/specification/performance.md)).

## More Information

Revisit if a measurement shows that the single writer
bounds the pace that the qualification machine reaches.

- [Fowler, 2005, Event Sourcing][event-sourcing]
- [Fowler, 2011, The LMAX Architecture][lmax]
- [Nystrom, 2014, Double Buffer][double-buffer]
- [Thompson, 2011, Single Writer Principle][single-writer]

[double-buffer]: https://gameprogrammingpatterns.com/double-buffer.html
[event-sourcing]: https://martinfowler.com/eaaDev/EventSourcing.html
[lmax]: https://martinfowler.com/articles/lmax.html
[single-writer]: https://mechanical-sympathy.blogspot.com/2011/09/single-writer-principle.html
