# Universe and resolution

This page states the criteria for the rules of the
[universe](../specification/universe.md)
and [resolution](../specification/resolution.md) pages.
The [fixtures](fixtures.md) page defines every fixture that they name.

## Scales and containers

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-UNIVERSE-1 | SCALE-1, SCALE-2 | Inspection | The types of container of the universe and the settings of view, pace and resolution | Scales of the table of the universe page that lack a type of container with a parent at the scale above, or that lack a view, a pace or a level of resolution offered at every other scale | Count of scales | The eight scales of the universe page | Zero; until a scale exists, the count lists it as open, never as pass |
| CRITERION-UNIVERSE-2 | SCALE-4 | Test | Every body of `solar-system`, `cloud` and `production-galaxy`, at every revision of a run | Bodies whose chain of containers does not end at the universe | Count of bodies | The chain that SCALE-4 states | Zero |
| CRITERION-UNIVERSE-3 | SCALE-3, SCALE-5 | Test | A planetary system of `solar-system`, read from its stellar system at every revision of a century | Difference between the mass parameter of the container and the sum over its contents; difference between their momenta | m³ s⁻²; momentum relative to the sum of μ\|v\| of the contents | The sums over the contents | Difference of mass parameters exactly zero; momentum difference within TOLERANCE-MOMENTUM |
| CRITERION-UNIVERSE-4 | SCALE-6 | Demonstration | `solar-system`, view resting in turn on a moon, a planet, the Sun and the universe | Containers on which the view cannot rest, and containers that the view treats as the fixed reference of the others | Count of containers | Every container of the fixture | Zero |

## Positions

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-UNIVERSE-5 | POSITION-1, POSITION-5, CELL-3 | Test | Bodies of `solar-system` placed at the origin and at 10 light-years, each position converted to the universe frame and back | Distance between the position before and after the round trip, and between the position and an exact integer computation of it | m | The position computed exactly in integers | Within TOLERANCE-POSITION for every body |
| CRITERION-UNIVERSE-6 | POSITION-4 | Test | `two-body-eccentric` at the origin and moved by a whole number of cells to 10 light-years, the same seeds | Bits of the relative positions and velocities at every step | Count of differing steps | The run at the origin | Zero, which the metamorphic relation of translation states |
| CRITERION-UNIVERSE-7 | POSITION-2 | Test | The comet of `capture`, at the date at which it changes container | Jump of its position and of its velocity in the frame of the universe across the change | m; m s⁻¹ | Position and velocity just before the change, at the same date | Position within TOLERANCE-POSITION; velocity within the step of its stored representation |
| CRITERION-UNIVERSE-8 | POSITION-3 | Inspection | The packages of `simulation` and the data that they read | Paths by which a position that `role` or `presentation` rounds reaches a computation of `simulation` | Count of paths | The rules of dependency of the template, which forbid `simulation` to depend on `role` or `presentation` | Zero |

## Timeline and pace

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-UNIVERSE-9 | TIMELINE-1, TIMELINE-2 | Test | `cloud` with collision, over a century | Facts of the chronicle and revisions without a date, or with a date in another unit or on another timeline | Count of facts | The unit that the universe declares | Zero |
| CRITERION-UNIVERSE-10 | TIMELINE-3, EMERGENCE-2, RESOLUTION-3 | Test | `cloud`, no input during a declared duration of wall-clock time at a pace of a year per second, with no player | Date reached, and events in the chronicle over that time | Years; count of events | The date at start | Date later than at start, by the pace achieved; at least one event |
| CRITERION-UNIVERSE-11 | PACE-6 | Test | `cloud`, paused for a declared duration, then one explicit inspection of the forces on one body | Change of the date; computations of `simulation` started while paused, apart from those of the inspection | Date unit; count of computations | The paused state | Date unchanged; zero computations besides the one inspection |
| CRITERION-UNIVERSE-12 | PACE-1, PACE-3 | Demonstration | `solar-system` and `cloud`, with no role and with the god role | Paces reached, from one second per second to a century per second, and pauses and resumes requested at random moments | Count of requests not honoured | The requested paces and pauses | Zero |
| CRITERION-UNIVERSE-13 | PACE-4 | Test | `solar-system`, changes of pace at dates drawn with a declared seed | Spread of the dates of the bodies in each published revision | Date unit | The date of the revision | Zero for every revision |
| CRITERION-UNIVERSE-31 | TIMELINE-3, PACE-3, PACE-6, CLOCK-1 | Test | The empty universe of START-1 in the `batch` configuration, with a test double of the monotonic clock that advances by declared steps, at a pace of one day per second, paused at one declared step and resumed at a later one | Date of the universe after each step of the clock | Date unit | The time that the clock measured while the universe ran, multiplied by the pace | Equal at every step; unchanged from the pause to the resume |

## Interaction and emergence

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-UNIVERSE-14 | INTERACTION-1, INTERACTION-4 | Inspection | The policies of each phenomenon in `simulation` | Calls from the code of one phenomenon to the code of another, and rules written for a named pair of phenomena | Count of calls and rules | The shared state of the universe, the only path between phenomena | Zero |
| CRITERION-UNIVERSE-15 | INTERACTION-2, INTERACTION-3 | Test | For each phenomenon, one change made at a member and read at its container, and one change made at a container and read at its members; for gravity, `earth-moon` inside the field of the Sun | Change read at the other scale | Unit of the phenomenon | The change that the reference model of the phenomenon predicts | Within the tolerance of the phenomenon |
| CRITERION-UNIVERSE-16 | EMERGENCE-1 | Demonstration | `cloud` at the exact level, left alone for a declared duration | Groups whose bodies are bound to each other, and bodies that escape; rules of the code that name either outcome | Count of groups, bodies and rules | The start of the run | At least one bound group and one escape; zero rules that name them |
| CRITERION-UNIVERSE-17 | START-1 | Demonstration | A new session | Starting universes offered and started: empty, the Solar System, `cloud` and `production-galaxy` | Count of universes | The four of START-1 | Four, each started |

## Reference models and levels

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-UNIVERSE-18 | REFERENCE-MODEL-1, REFERENCE-MODEL-2, RESOLUTION-17 | Inspection | Every phenomenon and every level of resolution of the code | Phenomena with no reference model or more than one, reference models that state no law and no departure, and levels that lack an element of their contract | Count of missing elements | REFERENCE-MODEL-2 and the list of RESOLUTION-17 | Zero |
| CRITERION-UNIVERSE-19 | RESOLUTION-1, LEGIBILITY-8 | Demonstration | `solar-system`, one stellar system inspected at each of the four levels of gravity | Levels available per phenomenon; inspections that do not show the level, the contribution to the surroundings and the deadline | Count of levels; count of inspections | RESOLUTION-1 and LEGIBILITY-8 | At least two levels per phenomenon and four for gravity; zero inspections lacking an element |
| CRITERION-UNIVERSE-20 | RESOLUTION-2 | Test | Two stellar systems equally far from the view, a body about to reach one of them | Level of resolution of each system during the approach | Level of resolution, from 0 to 3 | The relevance that the body gives to the system that it reaches | The reached system exact before the body enters its region; the other not exact |
| CRITERION-UNIVERSE-21 | RESOLUTION-6 | Test | `capture` and `cloud` run once with no camera, then with repeated views of another region, at identical physical inputs and dates | Protected facts: dates, participants and outcomes | Count of facts missed, added or changed | The run with no camera | Zero, which the metamorphic relation of the camera states |
| CRITERION-UNIVERSE-22 | RESOLUTION-4, RESOLUTION-5 | Demonstration | `solar-system`, the exact level requested on a planet, on a stellar system and on a region of `production-galaxy` | Answers that do not state the level of the interior, the level of the surrounding field and the date reached, and views that do not show the cost in pace | Count of answers and views | RESOLUTION-5 | Zero |
| CRITERION-UNIVERSE-23 | RESOLUTION-7, RESOLUTION-10, ROLE-CHANGE-4 | Test | `solar-system` and `cloud`, every change of level of a run, and every change of level that a role change causes | Count of bodies, total mass parameter, momentum, energy and set of identities, before and after each change, and the dates of the change across the region | Count; m³ s⁻²; momentum relative to the sum of μ\|v\|; energy relative to the initial energy; date unit | The state before the change | Counts, mass parameters, identities and dates equal exactly; momentum within TOLERANCE-MOMENTUM; energy within TOLERANCE-ENERGY |
| CRITERION-UNIVERSE-24 | RESOLUTION-10 | Test | A reduction whose check the test forces to fail, a seeded fault | Level kept after the failed check, and the pace | Level of resolution, from 0 to 3; years per second | The level before the attempt | Finer level kept and the pace lowered |
| CRITERION-UNIVERSE-25 | RESOLUTION-8, SCALE-3 | Test | Each coarser level of each phenomenon over an interval Δt, both paths of the consistency equation of the resolution page | Quantities that the phenomenon promises to preserve, along each path | Unit of each quantity | The path through the reference model | Within the tolerance that the phenomenon states for each quantity |
| CRITERION-UNIVERSE-26 | RESOLUTION-9, ROLE-CHANGE-4 | Test | A moon of `solar-system` observed, its system aggregated, then restored | Identity of the restored moon and its position along the orbit | Count of changed identities; degrees | The same moon advanced at the exact level | Same identity; position within TOLERANCE-PHASE |
| CRITERION-UNIVERSE-27 | RESOLUTION-11 | Test | A population with a statistical rate of escape, inspected after its members were aggregated | Members made explicit by the inspection whose recorded escape predates their becoming explicit | Count of members | No individual escape outside an individual computation | Zero |
| CRITERION-UNIVERSE-28 | RESOLUTION-12, RESOLUTION-13, RESOLUTION-14 | Test | A body sent at a dormant stellar system; a fast visitor outside the region at both ends of a long step; a passage without contact that raises a measurable tide | Date and participants of the encounter; protected facts missed | Date unit; count of facts | The same fixture at the exact level | Same participants and sequence, date within its bracket; zero facts missed |
| CRITERION-UNIVERSE-29 | RESOLUTION-15 | Test | `cloud` with several levels in use, the contributions instrumented | Times that each pair of source and recipient contributes to one evaluation | Count per pair | One contribution | Exactly one for every pair |
| CRITERION-UNIVERSE-30 | RESOLUTION-16 | Test | `solar-system` over a century, with aggregation and dormancy allowed | Error charged to the budget of each preserved quantity, and the error measured against the exact level | Unit of the budget | The tolerance of the quantity | Measured error within the charged budget, and the budget within the tolerance |
