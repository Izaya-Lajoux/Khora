# Collision

This page states what happens when two bodies touch.
Collision is the second phenomenon of Khôra:
it changes masses, and the new masses change gravity.
Gravity and collision meet only through the state that they share,
as INTERACTION-1 requires.

## Reference model

| Identifier | Rule | Example |
| --- | --- | --- |
| COLLISION-1 | Two bodies that touch MUST merge into one body. | A comet that reaches a planet becomes part of it. |
| COLLISION-2 | A body MUST have a radius, given at its creation, either from its mass and its density by the presentation or as its nominal radius, and a merger MUST give the merged body the sum of the two volumes. | A denser planet of the same mass is smaller, and a comet must come closer to hit it; two equal bodies merge into one of about 1.26 times their radius. |
| COLLISION-3 | The simulation MUST find the first contact along the computed path of the two bodies, including a fast passage and a tangent approach, and MUST bracket its date tightly enough that the participants, the sequence and the outcome match the reference computation. | A comet that would cross a planet between two steps still hits it. |
| COLLISION-4 | The merged body MUST appear at the barycentre of the two bodies, at the date of contact. | The planet that swallows a comet moves slightly, at the moment of impact. |
| COLLISION-5 | The mass parameter of the merged body MUST equal the sum of the two mass parameters, exactly. | No mass appears or disappears in a merger, and G takes no part in it. |
| COLLISION-6 | The momentum of the merged body MUST equal the sum of the two momenta, within TOLERANCE-MOMENTUM. | The planet recoils by exactly what the comet brought. |
| COLLISION-7 | The simulation MUST record the kinetic energy lost in the merger and the angular momentum of the relative motion as quantities of the merged body, in the units weighted by mass parameters of the [notation](notation.md) page. | The energy balance of the universe accounts for every impact. |
| COLLISION-8 | Where several contacts can happen in one interval, the simulation MUST settle the earliest first, and MUST settle their sequence before it commits the interval. | Of two comets heading for one planet, the first to arrive changes the path of the second. |

## Levels of resolution of collision

| Level | Name | For collision |
| --- | --- | --- |
| 0 | exact | The simulation finds the first contact along the computed paths of the two bodies. |
| 1 | reduced | A conservative bound on the paths of two bodies over an interval excludes any contact, and where the bound fails, the exact level settles the contact. |
| 2 | aggregate | A population carries a statistical rate of encounters, which never yields an individual collision, as RESOLUTION-11 requires. |
| 3 | dormant | A stored deadline before which no contact can happen, at which the simulation reviews the region, as RESOLUTION-14 requires. |

## Departures from reality

| Departure | What it leaves out |
| --- | --- |
| Merger only | Fragments, craters, rebound |
| No heat | The heating of the merged body, as a phenomenon |
| No spin | The rotation of the merged body, which COLLISION-7 records only as a quantity |

## Identities

| Identifier | Rule | Example |
| --- | --- | --- |
| COLLISION-9 | A merger MUST keep the identity of the more massive body, retire the identity of the other body, and record the event with its date and both identities. If the two masses are equal, the merger model MUST declare which identity survives. | The comet retires, the planet stays the same planet, and the chronicle links both to the impact. |
| COLLISION-10 | A retired identity MUST lead to the event that retired it and to its successor. | Searching for the comet after the impact finds the impact and the planet that took its mass. |
| COLLISION-11 | Weighted samples, samples of a dark halo and the boundaries of a spatial index MUST NOT have a collision surface. | Two samples of the halo that pass close to each other prove no collision of stars. |
