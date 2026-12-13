# Save

This page states what a save keeps
and how play resumes from it.
A save records a checkpoint and the state of the session
that resuming needs.
The galaxy follows from its seed and its generators
([galaxy](galaxy.md), POPULATION-6),
so a save keeps only what the player knows.

## One save

| Identifier | Rule | Example |
| --- | --- | --- |
| SAVE-1 | Every role and every scale of a universe MUST share one save. | The god and the colony of the same valley resume from the same save. |
| SAVE-2 | A save MUST restore a revision that can continue: the seeds and the versions of the generators, every body that SAVE-15 keeps, every container, date, level of resolution in use, obligation and chronicle entry, with the state of the session. | A universe stopped at a close approach that the player watches resumes at that approach. |
| SAVE-3 | A universe resumed and advanced MUST reach the same state as the same universe saved and advanced without a load, on the same executable and with the same numerical settings. | Loading before an impact that the player watches changes neither the impact nor what follows. |

SAVE-3 sets no requirement across different hardware:
the same results on two machines would be a separate requirement.
Writing a save returns to their generated motion
the explicit bodies that the player does not know (POPULATION-10),
so a universe saved and continued
and the same universe loaded from that save
hold the same bodies.

## What a save keeps

| Question at loading | Kept in the save | Rebuilt at loading |
| --- | --- | --- |
| Which universe was it? | Identity, revision, date, units, versions of the laws and of the generators, parameters, seeds | Attributes and generated motion that a key of a member reproduces at any date |
| Where was each thing going? | Positions and velocities of the bodies that SAVE-15 keeps, their reference frames, deadlines, phase of integration, the variables that the computation needs to continue | Weighted samples, spatial indices, densities and moments at the restored date |
| What happened to each stellar system? | Explicit members that SAVE-15 keeps, mergers, retired identities, the events that the player knows and their causes, obligations | Temporary predictions and buffers whose rebuilding a test has verified |
| How does play resume? | Active role, tracked focus, date of the pause, accepted orders, receipts, chronicle and links of causes | Windows, meshes, tiles and every display datum |

| Identifier | Rule | Example |
| --- | --- | --- |
| SAVE-4 | A checkpoint MUST hold the dated state of every body that SAVE-15 keeps, and MUST NOT hold the state of any other body. | A seed rebuilds the galaxy at any date, not a trajectory that a god perturbed: the perturbed star is in the save. |
| SAVE-5 | A checkpoint MUST hold the variables that decide how the computation continues: the error already spent, the pending obligations and the representations in use, and the simulation MUST finish or store any step in progress. | A stellar system saved during a long step resumes with the same error budget left. |
| SAVE-6 | For a population, a checkpoint MUST hold its seed, its recipe and the version of its generator, and for each body that SAVE-15 keeps, its velocity as well as its position, or every independent variable of a validated reduced model; a density alone MUST NOT stand for a state. | Two discs with the same seed and the same generator are the same disc at every date. |
| SAVE-15 | A checkpoint MUST keep the dated state of every explicit body that the player knows, the keys of the other bodies that the player knows, and no other state of a body. | A few thousand known bodies make the whole save, and the sky follows from the galaxy. |

A log of orders alone would require replaying
the whole autonomous evolution of the universe from its origin,
with every numerical decision.
The generators replace that replay:
they give the motion of every member at any date from its key.
A body that the player knows is a body that the player
has observed, selected or acted on,
or that a cause from the player has reached.
The sky that a player sees is computed, not kept:
it follows from the generated galaxy at the date
and from the place of the observer
([galaxy](galaxy.md), LIGHT-6),
and a compatible generator keeps the constellations in place
through a change of version (SAVE-9).

## Writing and loading

| Identifier | Rule | Example |
| --- | --- | --- |
| SAVE-7 | The previous save MUST stay readable until the new save is complete and verified, and the new save MUST become the current one in one atomic step. | A power cut during a save leaves the previous save intact. |
| SAVE-8 | Loading MUST build a candidate state and check its sizes, references, versions, masses and upcoming events before it replaces the running universe, and a load that fails MUST leave the previous save usable. | Loading refuses a damaged save before it can corrupt the session. |
| SAVE-9 | A save made with an earlier recipe or format MUST load through a compatible generator or through an explicit migration, which the save then records. | A galaxy saved before a change of its generator still holds the same stars. |
| SAVE-10 | An intervention committed before a save MUST survive it, whatever the active role at the time of the save. On resume, the saved role and a valid tracked focus MUST return independently, and a focus that no longer exists MUST give a free view and grant no power. | A watcher who saves after the impulse of a god still finds the impulse in the history. |
| SAVE-11 | Durable facts MUST stay in the save even when the save exceeds its size budget, and the save MUST then report which facts and which populations take the space. | A universe full of interventions grows, and says why. |
| SAVE-14 | If writing a save falls behind, the view MUST show the progress of the save. | During a long flight, the player sees that the save is still being written. |

## Branches and history

| Identifier | Rule | Example |
| --- | --- | --- |
| SAVE-12 | A player MAY keep named saves and branches, each with the data that it references, and automatic saves MUST follow a declared period of retention. | The player keeps the galaxy before and after a collision of stellar systems. |
| SAVE-13 | If Khôra offers an instrument view, a save MUST keep the dated history that light still has to carry to a receiver, MUST declare how far back that history reaches and what precedes the start of the universe, and a delivery acknowledged before a save MUST NOT happen again after resume. | A flare that the player saw before the save does not show a second time after it. |

A branch is a line of revisions apart from another line.
Within each line, SAVE-1 holds.

Every five minutes of real time while the session runs,
Khôra writes an automatic save,
unless nothing that a save records has changed since the previous one,
and keeps the ten most recent: the eleventh replaces the oldest.
A pause writes none, so the ten saves made before it stay (SAVE-12).

The [performance](performance.md) page states the size of a save
and the longest pause that saving may cause.
