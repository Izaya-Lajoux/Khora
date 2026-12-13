# Save

This page states the criteria for the rules of the
[save](../specification/save.md) page.
The [fixtures](fixtures.md) page defines every fixture that they name.
Unless its conditions say otherwise,
a criterion of this page resumes on the same executable
and with the same numerical settings, as SAVE-3 requires.

## Resuming

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-SAVE-1 | SAVE-2, SAVE-3, SAVE-4, SAVE-5 | Test | `solar-system`, `capture` and `disc-stress`, saved and resumed: in a quiet interval, during a long step, just before a closest approach that the player watches, and once part of an error budget is spent | Bits of the canonical state, the deadlines, the obligations, the identities and the budgets left, at resume; then the events and the states at the dates that both runs share | Count of differing values and events | The same run, saved and continued without a load | Zero, which the metamorphic relation of the save states |
| CRITERION-SAVE-2 | SAVE-6 | Inspection | The checkpoint of each population, of each body that SAVE-15 keeps and of each validated reduced model | Seeds, recipes and versions of generators that the checkpoint omits; independent variables omitted, velocities included; states that only a density stands for | Count of variables | The variables that the population, the body or the model needs to continue | Zero |
| CRITERION-SAVE-3 | SAVE-7, SAVE-8, ADR 0029 | Test | A save interrupted between every two of its steps, the renaming of the save file included; a save written on a full disk; a save with one byte damaged | Save that loads after each fault, and its revision; states that mix two saves; damaged saves that a load accepts | Count of faults that leave no readable save; count of mixed states and accepted damaged saves | The previous save | Zero for each, which FAULT-2 requires |
| CRITERION-SAVE-4 | SAVE-9 | Test | A save of `production-galaxy` written with an earlier recipe, loaded through the compatible generator and through an explicit migration | Members whose key or initial attributes differ; loads that record no migration | Count | The members of the earlier save | Zero for each |
| CRITERION-SAVE-5 | SAVE-10 | Test | `acceptance-session`: an impulse committed as god, then a save as watcher with a tracked focus; once more with the focus body removed before the save | Impulse in the history after resume; role and focus restored; powers granted with a missing focus | Count of missing impulses; count of wrong restorations; count of powers | The state at the save | Zero for each; a missing focus gives a free view |
| CRITERION-SAVE-6 | SAVE-11, SAVE-14 | Test | `cloud` with dispersed interventions until its save exceeds the size budget, and a writer slowed to fall behind | Durable facts missing after resume; report of the facts and populations that take the space; progress of the save on screen while the writer lags | Count of facts; count of missing reports and frames without progress | SAVE-11 and SAVE-14 | Zero for each |
| CRITERION-SAVE-7 | SAVE-12 | Test | Named saves and branches of `capture`, then a pruning; eleven automatic saves, then a pause of one hour | Named saves or branches that the pruning removes; automatic saves kept beyond the ten most recent; automatic saves written during the pause | Count of saves | SAVE-12 and the retention that the [save](../specification/save.md) page declares | Zero for each |
| CRITERION-SAVE-8 | SAVE-1 | Test | `capture` resumed in two roles from one save | Saves that the two roles need for one line of revisions | Count of saves | One save per line | One |
| CRITERION-SAVE-10 | SAVE-2, SAVE-3 | Test | A star of `production-galaxy` selected and its stellar system entered, with the two bodies of `two-body-eccentric`; a save written, the process ended, the save loaded and one more orbit run | Persistent identifier of the star; date and bits of the state of both bodies at resume, then at every date that both runs share | Count of differing identifiers, dates and bits | The same run, saved and continued without a load | Zero, which the metamorphic relation of the save states |

## What a checkpoint keeps

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-SAVE-9 | SAVE-15, ADR 0032 | Test | `qualification-journey` and `acceptance-session`, saved at each automatic cadence, after interventions by a god and a journey across the disc | States of bodies outside SAVE-15 in the checkpoint; explicit bodies that the player knows and keys of known bodies missing from it; stars of the sky that move after a load through a later version of the generator | Count of bodies | The bodies that the player knows at the save, and the sky before the save | Zero for each |
