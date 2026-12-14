# Roles

This page states the positions from which a player acts,
what each position may do, and how a player moves between them.
The [observation](observation.md) page states what a player perceives.

## The roles

| Role | Relationship to the universe | Usual scale | What the player does |
| --- | --- | --- | --- |
| Lineage | A line of living things, from one cell upward | Cell to organism, across generations | Feed, survive, reproduce, mutate, redesign an anatomy, cross thresholds |
| Wanderer | One person or a small band | Organism | Survive, train, travel, trade, fight, recruit, build |
| Colony | A community and the people who sustain it | Settlement | Assign work, build, feed, defend, endure what happens |
| Civilisation | A people acting through its institutions | Region to galaxy | Explore, expand, negotiate, research, govern |
| God | Influence over phenomena across the universe | Any | Shape conditions, observe responses, find believers or none |

One role can involve many activities,
and one activity can serve several roles.

| Identifier | Rule | Example |
| --- | --- | --- |
| ROLE-1 | Khôra MUST offer the lineage, wanderer, colony, civilisation and god roles. | Five complete roles in one universe, and room for more. |
| ROLE-2 | A role MUST define what the player perceives and the means to act on shared facts, and physical and social outcomes MUST follow the same laws in every role. | Rain changes the same field whether a god watches it or a farmer works it. |
| ROLE-3 | Each role SHOULD have an interface built for its genre, not one interface shared by every role. | A player of grand strategy and a player of the colony each find the tools that their genre relies on. |
| ROLE-4 | A new role that uses existing phenomena SHOULD require no change to the simulation. | An observer of a village and a farmer read the same harvest from different positions. |
| ROLE-5 | Each role MUST be complete on its own: its decisions, constraints and consequences sustain play with no role change. | A player spends a hundred hours as a wanderer without changing role. |
| ROLE-6 | A new role MUST bring a set of decisions that no other role offers. | A role that only renames the decisions of another role does not join Khôra. |

## Control

| Identifier | Rule | Example |
| --- | --- | --- |
| CONTROL-1 | Control MUST concern living subjects only, one at a time or together. A player MAY observe, use or affect a nonliving thing, through an intervention or a phenomenon. | A pilot flies a ship and a god changes the motion of a comet, and neither makes the object a living subject. |
| CONTROL-2 | A role MUST control a living subject only under a mandate that names that subject. | The colony decides for its colonists, not for the traders who pass through. |

## Mechanics

| Identifier | Rule | Example |
| --- | --- | --- |
| MECHANIC-1 | A borrowed mechanic MUST serve the decisions of the active role and keep the constraints of that role. | A god reads the forecast of the harvest to time the rain, and a colony reads it to share out the work. |
| MECHANIC-2 | Borrowing MUST keep a difference that matters in how each role can pursue the same goal. | A god brings rain but cannot assign the village crews, and a colony deploys its crews but cannot will rain into existence. |

The test of MECHANIC-2 is a decision that the player can name.
If a role change keeps every possible act, cost, constraint and response,
then changing the labels or the camera has created no new role.

## Entering

| Identifier | Rule | Example |
| --- | --- | --- |
| ENTRY-1 | A player MUST be able to begin in any role that the universe offers, or as a watcher. | The first minute can be spent as a cell, as a settler, as a god or with no role. |
| ENTRY-2 | Each role MUST be understandable on its own. | A newcomer can tell what they can influence, whose decisions they make, what matters and what may happen next. |

## Role change

| Identifier | Rule | Example |
| --- | --- | --- |
| ROLE-CHANGE-1 | A player MUST be able to change role deliberately, between the roles available, in either direction, in the same running universe. | Over one village, the player changes from god to colony and back. |
| ROLE-CHANGE-2 | Everything done in one role MUST persist as fact for every other role. | The wall that the colony built stands in front of the wanderer. |
| ROLE-CHANGE-3 | On leaving a role, the simulation MUST carry on the decisions left to living subjects and the processes already set in motion. | Crews keep digging after the player leaves the colony, and rain already in the air keeps falling. |
| ROLE-CHANGE-4 | A role change MUST respect RESOLUTION-7, RESOLUTION-8 and RESOLUTION-9. | The citizen whom the player becomes fits what the figures of the empire said. |
| ROLE-CHANGE-5 | A change between a role and the absence of role MUST change only the right to intervene, and MUST keep a valid focus and viewpoint. | Following a comet, the player leaves the god role and the view stays on the comet. |

## Delegation

| Identifier | Rule | Example |
| --- | --- | --- |
| DELEGATION-1 | A player SHOULD be able to entrust decisions to autonomous living subjects within the authority of the active role. | A crew sails on while the player attends to a settlement. |
| DELEGATION-2 | A player SHOULD be able to take back delegated decisions whenever the role still permits it. | The player returns to the duties of the pilot during the voyage. |

## Interventions

| Identifier | Rule | Example |
| --- | --- | --- |
| INTERVENTION-1 | In the god role, a player MAY create a body with a position, a mass and a velocity, remove a body, or impart a single impulse to a body, and each intervention MUST have a date and a target or a location. | The player adds a moon, removes an asteroid, or nudges a comet. |
| INTERVENTION-2 | An impulse MUST change the velocity of its body once, after which gravity decides the motion, and the god role MUST NOT offer a chosen destination, a guaranteed impact or continuous steering. | The player times one push and watches whether the planet captures the comet. |
| INTERVENTION-3 | Before confirmation, a preview MUST show the predicted path beside the unmodified path. Cancelling MUST leave the physical state untouched, and confirming MUST apply only the intervention. | The preview shows a capture, and the universe then computes what really happens. |
| INTERVENTION-4 | An intervention MUST NOT give a body a controller, a prescribed path or laws of its own. | A nudged comet obeys gravity like every other body. |
| INTERVENTION-5 | The simulation MUST record the energy and the momentum that each intervention adds to the universe, in the units weighted by mass parameters of the [notation](notation.md) page. | The energy balance shows what the god put in. |

## Orders

| Identifier | Rule | Example |
| --- | --- | --- |
| ORDER-1 | An order MUST name the identity of its target, its intended effect and the revision that the player observed. | An impulse names the comet, the change of velocity and the revision that the preview read. |
| ORDER-2 | On confirmation, the simulation MUST check the target and the rights again, and MUST refuse an order whose preview no longer holds. | After the player leaves the god role, confirming an old preview fails. |
| ORDER-3 | Every order MUST receive a receipt that states whether it took effect, at which revision and date, or why the simulation refused it. | The player sees that the impulse took effect at a given date. |
| ORDER-4 | An order MUST take effect at most once, and submitting it again MUST return its first receipt. | A double click applies one impulse. |
| ORDER-5 | The simulation MUST refuse an order for a retired identity, and MUST NOT redirect it to the successor of that identity. | An impulse aimed at a comet that has merged does not push the planet. |
| ORDER-6 | The simulation MUST refuse an order that the active role does not permit, whatever path the order takes. | A watcher cannot apply an impulse, even through a direct order. |

## Loss and freedom

| Identifier | Rule | Example |
| --- | --- | --- |
| LOSS-1 | Losing a living subject, or the ability to act in a role, MUST NOT end the universe. | The character of the player dies, and the player watches events unfold or chooses another role. |
| LOSS-2 | A loss MUST remain a fact of the universe. | The grave, the ruin and the conquered land are still there a thousand years later. |
| FREEDOM-1 | Khôra SHOULD NOT impose a goal, a main quest or a victory condition. | No victory screen: the player decides what winning is. |
| FREEDOM-2 | A player MAY take no role and watch the universe run. | Hands off, the player watches an orbit settle or an empire fall. |

## Lineage

| Identifier | Rule | Example |
| --- | --- | --- |
| LINEAGE-1 | A player MUST be able to play a lineage across generations, starting from a single cell. | One cell in a pond, and every one of its descendants. |
| LINEAGE-2 | The simulation MUST judge the anatomy that the player designs. | The player moves a fin, and the creature swims differently. |
| LINEAGE-3 | What a lineage evolved MUST remain fact in every other role. | The people of the colony have the anatomy, the senses and the diet that their ancestors evolved. |
| LINEAGE-4 | Every other lineage MUST evolve under the same rules and the same selection as the lineage of the player. | The predator that hunts the player earned its teeth the way the player earned a shell. |
| LINEAGE-5 | A lineage that grows minds MUST open the wanderer, colony and civilisation roles to the player. | The player walks as a wanderer among a species that the player evolved. |
| LINEAGE-6 | A player MUST be able to take the lineage role from any other role, wherever life exists. | From the throne, the player becomes a microbe in one of their own oceans. |
| LINEAGE-7 | Thresholds such as the first organism of many cells, the first nerve, the first tool and the first city SHOULD be events reached inside the simulation. | The first city is something that the species does, not a level that it reaches. |
