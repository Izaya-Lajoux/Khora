# Resolution

This page states how exact each computation of a phenomenon is,
and what stays true when that computation changes.

Two questions apply to every phenomenon:

- **Validity.** Does the reference model of the phenomenon
  reproduce reality, for the use that Khôra makes of it?
- **Consistency.** Do the coarser levels of resolution
  agree with the reference model?

No computation is exact with respect to reality.
Exact means exact with respect to the reference model.

## Reference models

| Identifier | Rule | Example |
| --- | --- | --- |
| REFERENCE-MODEL-1 | Each phenomenon MUST have one reference model, which is its exact level. | Gravity has one most detailed computation, and every cheaper one answers to it. |
| REFERENCE-MODEL-2 | Each reference model MUST state the law or the measurement of reality that it reproduces, and where it knowingly departs from it. | Two bodies alone follow Kepler's laws, and the [gravity](gravity.md) page lists what Newton's law leaves out. |

## Levels of resolution

The four levels apply to every phenomenon.

| Level | Name | How the simulation computes the phenomenon | An orbit | An organism | A town |
| --- | --- | --- | --- | --- | --- |
| 0 | exact | The reference model, stepped in full, element by element | Every body pulls every other, integrated step by step | Every cell feeds, divides and dies | Every inhabitant has needs and decides |
| 1 | reduced | A closed form or a simpler rule known to match level 0 | A Kepler ellipse | Each tissue follows the routine of its cells | Inhabitants follow schedules |
| 2 | aggregate | Statistics over a group | A belt described as a density | Organs as quantities and rates | Population, stocks, flows |
| 3 | dormant | A stored state, caught up when needed | A position derived from the date when asked | A state of health, updated on return | The town advanced in one step on return |

Consistency compares two paths over the same interval Δt:
advancing the detailed state and then summarising it,
or summarising the state and then advancing the summary.
The tolerance of the phenomenon applies to the quantities
that the phenomenon promises to preserve.

```text
aggregate(step_fine(state, Δt))  ≈  step_coarse(aggregate(state), Δt)
```

## Choice of the level

| Identifier | Rule | Example |
| --- | --- | --- |
| RESOLUTION-1 | Every phenomenon MUST be computable at more than one level of resolution. | The simulation integrates an orbit step by step, or reads it off an ellipse. |
| RESOLUTION-2 | The simulation MUST choose the level of resolution per phenomenon, per region and per interval, according to relevance. | The simulation computes two towns equally far from the view differently, because only one of them can affect the living subject that the player controls. |
| RESOLUTION-3 | Where the player is absent, the universe MUST keep evolving. | A town left for ten years has lived ten years. |
| RESOLUTION-4 | The exact level SHOULD be available on request for anything that the player chooses to examine. | The player points at anything and sees it computed in full. |
| RESOLUTION-5 | A request for the exact level MUST take priority within the declared model, its answer MUST state the level of the interior, the level of the surrounding field and the date reached, and the view MUST show what the request costs in pace. | A stellar system computed exactly inside an approximate galactic field reports both levels, and the pace drops while it does. |
| RESOLUTION-6 | Observation MAY raise the level of resolution of what it shows, and it MUST NOT change a protected fact. | A camera that moves at a frozen date changes no encounter, and an encounter out of view keeps the priority of one in view. |

## Facts across levels

| Identifier | Rule | Example |
| --- | --- | --- |
| RESOLUTION-7 | Apart from the return of POPULATION-10, a change of level MUST NOT change the facts: the conserved quantities and the identity of every known entity are the same before and after. | Zooming never creates or destroys a person, a ton of grain or a joule. |
| RESOLUTION-8 | A coarser level MUST summarise the reference model within a tolerance that each phenomenon states. | The summary of a battle agrees with the battle fought soldier by soldier. |
| RESOLUTION-9 | Restored detail MUST agree with the aggregate and with everything that the player has already observed. | The innkeeper whom the player met is still that innkeeper on return. |
| RESOLUTION-10 | A change of level MUST happen at one date for the whole region involved, and MUST preserve identity, mass, momentum, phase and contribution to the surroundings. If a check fails, the simulation MUST keep the finer level and slow the physical advance. | A failed reduction leaves the stellar system detailed, and the pace drops. |
| RESOLUTION-11 | A statistical result about a population MUST NOT become an individual event after the fact. | A population that loses stars on average never yields, on inspection, a named star that it ejected. |

## Obligations and protected facts

| Identifier | Rule | Example |
| --- | --- | --- |
| RESOLUTION-12 | While something can reach a phenomenon or leave it, the simulation MUST NOT leave that phenomenon dormant. | A comet aimed at a sleeping moon still hits it, on time. |
| RESOLUTION-13 | Before a coarser level computes an interval, the simulation MUST exclude, with a conservative bound, every protected fact that the interval could hold, or settle that fact at a finer level. | A star that crosses the outskirts of a quiet stellar system wakes it before it can deflect a planet. |
| RESOLUTION-14 | A reduced, aggregate or dormant representation MUST keep its contribution to its surroundings and a deadline. | A dormant stellar system still pulls on its neighbours, and its interior wakes at the date when its approximation expires. |
| RESOLUTION-15 | The simulation MUST count every interaction between a source and a recipient once, in one computation, across all the levels in use. | Once the barycentre of a stellar system pulls a distant star, its members do not pull that star again. |
| RESOLUTION-16 | Each quantity that a phenomenon promises to preserve MUST have an error budget, with its unit and its horizon, and the simulation MUST charge every omission, interpolation or change of level to that budget. | The error spent on the phase of a moon over a century stays within TOLERANCE-PHASE. |

## Contract of a level

| Identifier | Rule | Example |
| --- | --- | --- |
| RESOLUTION-17 | Each level of resolution of a phenomenon MUST declare its preconditions, the variables that it needs, its effects in and out, its domain of error, its next deadline, and how to reduce to it and to restore from it. | Kepler propagation declares that it needs a dominant attractor and a weak tide, and when it expires. |
