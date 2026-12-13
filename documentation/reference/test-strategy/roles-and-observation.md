# Roles and observation

This page states the criteria for the rules of the
[roles](../specification/roles.md)
and [observation](../specification/observation.md) pages.
The [fixtures](fixtures.md) page defines every fixture that they name.
A newcomer is a person who has never used the build;
a check with a newcomer follows the method of thinking aloud
([Nielsen, 2012][thinking-aloud]),
and records every hint given.

## Interventions and orders

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ROLE-1 | INTERVENTION-1 | Demonstration | `cloud` in the god role: create a body with a position, a mass and a velocity, remove a body, impart one impulse | Interventions that fail, or that lack a date and a target or a location | Count of interventions | INTERVENTION-1 | Zero |
| CRITERION-ROLE-2 | INTERVENTION-3 | Test | `capture`, an impulse previewed, then cancelled; the same impulse previewed, then confirmed | Bits of the state after the cancellation; difference between the state after the confirmation and a run that receives the same impulse as its only change | Count of differing bits | The state before the preview; the run with the impulse alone | Zero in both comparisons; the preview shows the predicted path beside the unmodified path |
| CRITERION-ROLE-3 | INTERVENTION-2, INTERVENTION-4, INTERACTION-5 | Test | Run A applies an impulse at a date; run B starts at that date from the state of A just after the impulse | Bits of the states of A and B at every later date | Count of differing steps | Run A | Zero; no controller, prescribed path or law of its own attached to the body |
| CRITERION-ROLE-4 | ORDER-4 | Test | One order submitted twice, and submitted again after its effect | Impulses applied; receipts returned | Count of impulses; count of receipts that differ from the first | The first receipt | One impulse; every later submission returns the first receipt |
| CRITERION-ROLE-5 | INTERVENTION-5 | Test | Every intervention of CRITERION-ROLE-1 | Energy and momentum that the record of the intervention states, against the change that the run measures | Energy relative to the initial energy; momentum relative to the sum of m\|v\| | The measured change | Within TOLERANCE-ENERGY and TOLERANCE-MOMENTUM |
| CRITERION-ROLE-6 | ORDER-1, ORDER-2, ORDER-3, ORDER-6, PORT-4, VIEWPOINT-1 | Test | `capture`: as god, following comet C, apply one impulse to C and preview another on planet P; leave for watcher; confirm the stale preview; then, as watcher, send an impulse through a direct order | Impulses applied; receipts and the reasons that they state; fields of each order | Count of impulses; count of refusals missing or without a reason; count of orders that lack a field | The sequence that this criterion states | One impulse, on C; P receives none; both later orders refused, with their reasons; every order names its target, its effect, the revision observed and its authority |
| CRITERION-ROLE-7 | ORDER-5 | Test | An order for the retired identity of a comet after its merger, as watcher and as god | Orders applied to the successor; receipts | Count of orders applied; count of orders not refused | ORDER-5 | Zero applied; every order refused |

## Viewpoint and tracking

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ROLE-8 | VIEWPOINT-2, ROLE-CHANGE-5, TRACKING-1, TRACKING-2 | Test | `capture`, the four combinations of watcher or god, and of following or free view; entering and leaving the god role while following | Rights of intervention after each change of focus; validity of the focus after each change of role; bits of the physical state with and without tracking | Count of changes that alter a right or lose a focus; count of differing bits | The rights of the role in force; the run without tracking | Zero for each |
| CRITERION-ROLE-9 | TRACKING-3, OBSERVATION-8 | Demonstration | The tracked comet of `capture` merges into the planet | Event shown; place of the released free view; role after the event; frames that interpolate the comet across the merger | Count of failures and of frames | TRACKING-3 and OBSERVATION-8 | Event shown, view at the encounter, role unchanged; zero frames |
| CRITERION-ROLE-10 | VIEWPOINT-3 | Demonstration | `solar-system`, the view moved from the surface of a moon to a neighbouring star | Frames with a cut, an empty image or a jump of the camera | Count of frames | A continuous path | Zero |
| CRITERION-ROLE-11 | OBSERVATION-7 | Demonstration | Any selected body of `cloud` and `solar-system` | Selections without a trail or without a predicted path | Count of selections | OBSERVATION-7 | Zero |

## Views and dates

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ROLE-12 | OBSERVATION-1, OBSERVATION-3 | Test | Every view of `acceptance-session`, the map view included, with the simulation slowed behind the display | Views that do not state the date of their data, and map views that do not state how they place each entity | Count of views | OBSERVATION-1 and OBSERVATION-3 | Zero |
| CRITERION-ROLE-13 | OBSERVATION-2, OBSERVATION-4, OBSERVATION-5, OBSERVATION-6, SAVE-13 | Test | `light-scene` with an instrument view: once straight through; once saved at 104, the camera moved far, reloaded and brought back; once with zooms at the fixed site | Dates of the receptions and how often each happens; date of acquisition recorded for each piece of knowledge; light received before and after each zoom | Years; count | The five dates of the fixture, each once | Every reception at its date, within one unit of the date, exactly once in each run; each piece of knowledge dated; light unchanged by a zoom |

## Legibility

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ROLE-14 | LEGIBILITY-1, LEGIBILITY-2 | Test | Every change of orbit of `capture` and `cloud`, caused by an encounter, an impulse or a collision | Causes that the chronicle gives, against the causes that `simulation` recorded at the commit of each change | Count of differing causes | The causes recorded at commit | Zero |
| CRITERION-ROLE-15 | LEGIBILITY-3 | Test | Bodies of `solar-system` | Ranking of the pulls that the view shows | Count of rankings that differ | The pulls computed by the reference model | Zero |
| CRITERION-ROLE-16 | LEGIBILITY-4, LEGIBILITY-5, LEGIBILITY-9 | Test | `cloud` over a century, the view kept on one region | Captures, escapes, collisions and close encounters, with their dates and bodies, in the chronicle and in the record of `simulation`; entries that wait for their confirmation | Count of entries missing from the chronicle; count of entries that wait for their confirmation and read as confirmed | The record of `simulation`, at the level at which it computed each pair, classified by the definitions of the [observation](../specification/observation.md) page | Zero for each |
| CRITERION-ROLE-17 | LEGIBILITY-6 | Test | Entries of the chronicle after previews, accepted orders and computed events | Entries whose kind is missing or wrong; previews read as events | Count of entries | The kinds of LEGIBILITY-6 | Zero |
| CRITERION-ROLE-18 | LEGIBILITY-7 | Test | The marginal cases of `capture` | Marginal outcomes committed as certain without a refinement | Count of outcomes | LEGIBILITY-7 | Zero |

## Roles

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ROLE-19 | ROLE-1, ROLE-6, MECHANIC-2 | Analysis | The decisions that each role publishes with its observations | Roles of ROLE-1 that Khôra lacks; roles whose set of decisions holds none that another role lacks; pairs of roles pursuing one goal with the same decisions | Count of roles and pairs | The published decisions | Zero for each |
| CRITERION-ROLE-20 | ROLE-2, ROLE-4, ROLE-CHANGE-2, LINEAGE-3 | Test | The same dated physical inputs issued from two roles; facts left by one role read from another | Bits of the physical state; facts missing in the second role | Count of differing bits and of missing facts | The run from the first role | Zero for each; a new role that uses existing phenomena changes no package of `simulation` |
| CRITERION-ROLE-21 | ROLE-3, ROLE-5, ENTRY-2 | Demonstration | A newcomer given one role and asked what they observe, what they can change, whose decisions they make and what may happen next; a session of the role played with no role change | Questions answered wrongly or after a hint; role changes that the session needed | Count of questions; count of role changes | The decisions that the role publishes | Zero for each; inconclusive until a newcomer has played |
| CRITERION-ROLE-22 | ENTRY-1, FREEDOM-2, ROLE-CHANGE-1 | Demonstration | Each starting universe, entered as a watcher and in each role; role changes in both directions in the running universe | Entries and changes refused; physical interventions offered outside the god role | Count | ENTRY-1 and ROLE-CHANGE-1 | Zero for each |
| CRITERION-ROLE-23 | CONTROL-1, CONTROL-2, PORT-4 | Test | Orders that claim control of a nonliving thing, and of a living subject that no mandate names | Orders accepted | Count of orders | CONTROL-1 and CONTROL-2 | Zero |
| CRITERION-ROLE-24 | DELEGATION-1, DELEGATION-2, ROLE-CHANGE-3 | Test | Decisions delegated to living subjects, then the role left for a declared duration, then the decisions taken back | Decisions that stop while the player is away; attempts to take back that fail while the role permits them | Count | DELEGATION-1 and ROLE-CHANGE-3 | Zero for each |
| CRITERION-ROLE-25 | LOSS-1, LOSS-2 | Test | The living subject under control dies; the universe then advances a thousand years | Date after the loss; the fact of the loss in the state and in the chronicle at the end | Years; count of missing facts | The date of the loss | Date advancing after the loss; zero missing facts |
| CRITERION-ROLE-26 | FREEDOM-1 | Inspection | The definitions of every role | Goals, main quests and conditions of victory imposed on the player | Count | FREEDOM-1 | Zero |
| CRITERION-ROLE-27 | MECHANIC-1 | Analysis | Each mechanic that two roles share | Uses of the mechanic that ignore the decisions or the constraints of the active role | Count of uses | MECHANIC-1 | Zero |
| CRITERION-ROLE-28 | LINEAGE-1, LINEAGE-5, LINEAGE-6 | Demonstration | A lineage played from one cell across generations until it grows minds; the lineage role taken from another role | Steps of that path that are refused | Count of steps | LINEAGE-1, LINEAGE-5 and LINEAGE-6 | Zero |
| CRITERION-ROLE-29 | LINEAGE-2, LINEAGE-4 | Test | One anatomy designed by the player and the same anatomy evolved by another lineage, under the same selection | Performance that the simulation computes for each, such as speed of swimming; rules that apply to one lineage only | The unit of the performance; count of rules | The other lineage | Same performance for the same anatomy; zero rules |
| CRITERION-ROLE-30 | LINEAGE-7 | Inspection | Thresholds of a lineage: the first organism of many cells, the first nerve, the first tool, the first city | Thresholds that a script reaches instead of an event of the simulation | Count | LINEAGE-7 | Zero |
| CRITERION-ROLE-31 | INTERVENTION-1, INTERVENTION-3, ORDER-2, TRACKING-1, TRACKING-3, LEGIBILITY-1, SAVE-10 | Demonstration | `acceptance-session` | Steps of the session whose outcome differs from the fixture | Count of steps | The seven steps of the fixture | Zero |

## References

- [Nielsen, 2012, Thinking aloud: the number one usability tool][thinking-aloud]

[thinking-aloud]: https://nngroup.com/articles/thinking-aloud-the-1-usability-tool/
