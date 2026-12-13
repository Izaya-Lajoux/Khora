# Test strategy

This test strategy states how a result shows
that Khôra keeps a rule of its [specification](../specification/README.md)
or of its [architecture](../architecture/README.md).
Every rule of both is verified by at least one criterion,
and every decision is confirmed by at least one criterion.
The [glossary](../glossary.md) defines every term.

## Criteria

A criterion has an identifier made of `CRITERION`, a subject and a number,
such as `CRITERION-GRAVITY-2`,
and states seven fields.

| Field | What the field states |
| --- | --- |
| Verifies | The rules, tolerances and decisions that the criterion checks |
| Method | Inspection, analysis, demonstration or test |
| Conditions | The fixture, the configuration and the settings of the run |
| Observable | The quantity or the fact that the run reads |
| Unit | The unit of the observable, with its denominator when it is relative |
| Reference | What the observable is compared with: an analytic result, the reference model, a binary64 reference, a baseline or a list that the run records first |
| Verdict | The condition for pass |

A run records its result as the [method](method.md) page states.

## Verification methods

| Method | What it does | Typical use in Khôra |
| --- | --- | --- |
| Inspection | Examines the product, its code or its records, without running it | A dependency, a field of a record, a name |
| Analysis | Predicts conformance by calculation or by a model | Change coupling, the bound of an aggregate |
| Demonstration | Shows a capability through use, without detailed data | A role, a view, a starting universe |
| Test | Uses the product to record detailed data and compares them with a reference | Every tolerance, every count and every identity |

The four methods are those of
the [NASA systems engineering handbook][nasa-verification].

## Verdicts

| Verdict | Meaning |
| --- | --- |
| pass | The observable meets the condition of the verdict. |
| fail | The observable breaks the condition of the verdict. |
| inconclusive | The run cannot decide, such as when the interval of an estimate straddles its threshold. |
| error | The check itself failed to run, and says nothing about the product. |

A verdict only gets worse during a run:
fail prevails over inconclusive, and inconclusive over pass,
as in the verdicts of the
[ETSI test notation][etsi-verdicts].

## Where criteria run

| Level | What runs | What replaces the neighbours |
| --- | --- | --- |
| Package | The tests of one package | The test doubles of its driven ports |
| Module | The test harness of each driving port | The test doubles of the module |
| Unattended | The `unattended` configuration on a fixture | Nothing: the whole product runs, with no person present |
| Qualification | The `interactive` and `unattended` configurations on the qualification machine | Nothing |

The [performance](../specification/performance.md) page
states the qualification machine.

## Pages

| Page | Question that it answers | Topics |
| --- | --- | --- |
| [Method](method.md) | How does a run record, compare and sample its results? | `RECORD`, `VERDICT`, `COMPARISON`, `SAMPLING`, `FAULT`, `METAMORPHIC` |
| [Fixtures](fixtures.md) | On which fixed scenarios do the criteria run? | — |
| [Universe and resolution](universe-and-resolution.md) | How does a run show the scales, the timeline and the levels of resolution? | `CRITERION-UNIVERSE` |
| [Gravity and collision](gravity-and-collision.md) | How does a run show that bodies move and merge as the reference models say? | `CRITERION-GRAVITY` |
| [Galaxy](galaxy.md) | How does a run show the galaxy, its populations and its light? | `CRITERION-GALAXY` |
| [Roles and observation](roles-and-observation.md) | How does a run show what a player perceives and may do? | `CRITERION-ROLE` |
| [Save](save.md) | How does a run show that play resumes from a save? | `CRITERION-SAVE` |
| [Performance](performance.md) | How does a run show the cost on the qualification machine? | `CRITERION-PERFORMANCE` |
| [Architecture](architecture.md) | How does a run show the structure, the revisions and the numerics? | `CRITERION-ARCHITECTURE` |

## References

- [ETSI ES 201 873-1, the core language of the testing
  and test control notation, clause 24.1][etsi-verdicts]
- [NASA systems engineering handbook, 5.3,
  product verification][nasa-verification]

[etsi-verdicts]: https://www.etsi.org/deliver/etsi_ES/201800_201899/20187301/04.13.01_60/es_20187301v041301p.pdf
[nasa-verification]: https://www.nasa.gov/seh/5-3-product-verification
