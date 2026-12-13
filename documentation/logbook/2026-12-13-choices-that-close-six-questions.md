---
date: 2026-12-13
kind: note
---

# Choices that close six questions

On 2026-12-13, five questions of the backlog closed,
the way to hold the qualification machine opened as a new one,
and the three parked questions stayed parked.

## Fact

| Question | Choice | Where it is stated |
| --- | --- | --- |
| The model of the first galaxy, and its name | The self-consistent model of the Milky Way of Binney and Vasiliev; the name of the Milky Way only once its four profiles match the stated observations | [Galaxy](../reference/specification/galaxy.md), the first galaxy |
| Capture, escape and close encounter | Definitions by the tidal radius, the specific energy and the sphere of three tidal radii, with a provisional entry kept apart from a confirmed one | [Observation](../reference/specification/observation.md), capture, escape and close encounter |
| The cadence and the retention of automatic saves | One every five minutes of real time, none when nothing that a save records has changed, the ten most recent kept | [Save](../reference/specification/save.md), branches and history |
| The galactic tolerances | Limits, as the specification already states them | [Galaxy](../reference/specification/galaxy.md), accuracy of the galactic field |
| The qualification machine | The development machine, held to four processor cores, 16 GB of memory and 4 GB of memory on its graphics card; how to hold it stays open | [Performance](../reference/specification/performance.md), qualification machine |
| The sequence of the later work packages, the audience and the licence | Still parked, each until the condition of its return | [Backlog](../backlog.md), parked items |

## Consequences

- The five questions that closed left the backlog,
  and BACKLOG-42 asks how to hold the qualification machine
  before INCREMENT-19.
- INCREMENT-3, INCREMENT-11 and INCREMENT-14 wait for nothing.
- LEGIBILITY-9 asks that an entry waiting for its confirmation
  read as provisional,
  and PERFORMANCE-12 allows 12 MiB for the current save,
  the recovery save and the ten automatic saves.
- CRITERION-ROLE-16, CRITERION-SAVE-7 and CRITERION-PERFORMANCE-11
  changed with them,
  and the glossary gained tidal radius, close encounter,
  capture and escape.

## Evidence

- The pages that state each choice, in the table above.
- The [backlog](../backlog.md) and the [roadmap](../roadmap.md).
