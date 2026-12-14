# Method

This page states how a run records its result,
how it decides its verdict, how it compares candidates
and how it samples what it checks.
The rules apply to every criterion of the test strategy.

## Records

| Identifier | Rule | Example |
| --- | --- | --- |
| RECORD-1 | Every result MUST record the commit of the repository, the configuration, the fixture, its seeds, the units, the numerical settings, the number of repetitions, the date of the run and the machine, and a qualification result MUST also record what PERFORMANCE-2 lists. | A result read a year later still says which build, which seed and which processor produced it. |
| RECORD-2 | A result MUST keep its raw data beside its summary, and a comparison MUST keep the results of the candidates that it rejects. | The losing solver of a benchmark stays in the record, with its error and its time. |
| RECORD-3 | A run MUST record a quantity that it cannot read, such as a hardware counter that the machine lacks, as unavailable, never as zero. | A machine without cache counters reports them as unavailable. |

## Verdicts

| Identifier | Rule | Example |
| --- | --- | --- |
| VERDICT-1 | A criterion MUST declare the condition of its verdict, its threshold and any equivalence margin before its first run. | The margin between two solvers is fixed before either is timed. |
| VERDICT-2 | A run that cannot decide MUST give the verdict inconclusive, and an inconclusive verdict MUST NOT count as pass. | A confidence interval that straddles the threshold calls for more runs, not for a pass. |
| VERDICT-3 | When the denominator of a relative observable can vanish, the criterion MUST declare an absolute scale before the run, and a zero denominator MUST NOT give pass. | A group whose total momentum is zero uses the initial sum of μ\|v\| as its scale. |
| VERDICT-4 | A setting that is faster than the reference setting MUST pass the same physical criteria before its cost counts. | A coarser opening angle that breaks TOLERANCE-FIELD does not enter the comparison of times. |
| VERDICT-5 | Every criterion that an increment lists MUST pass on one commit before the increment meets its definition of done, and every criterion whose method is test MUST pass when it runs alone. | An increment whose tests pass only in a given sequence has not met its definition of done. |
| VERDICT-6 | When a criterion fails and every rule that it verifies states an objective rather than an absolute requirement, the run MUST record the reason for which the objective is not met, and the verdict MUST stay fail. | A pace below the objective on the qualification machine is recorded as fail, with the limit that the run reached. |

## Comparisons

| Identifier | Rule | Example |
| --- | --- | --- |
| COMPARISON-1 | A comparison MUST change one factor at a time, such as the spatial approximation, the step, the precision, the representation of the dark halo or the resolution, and MUST then run the combination of the winners from end to end. | The step is halved with the solver fixed, then the solver is changed with the step fixed. |
| COMPARISON-2 | A comparison of cost MUST reject every candidate that fails a physical criterion, and MUST compare the others at the same achieved error. | A tree and a fast multipole method meet at the same error of the force before their times are compared. |
| COMPARISON-3 | A comparison of elapsed time MUST alternate the candidates over at least seven pairs of runs of the same accepted work, after a warm-up, and MUST decide on the confidence interval of the paired differences against the equivalence margin. | Harness, session, harness, session: seven times, then an interval on the seven differences. |
| COMPARISON-4 | When the interval straddles the equivalence margin, the comparison MUST add pairs of runs or keep the current choice and record the comparison as open. | An undecided benchmark leaves the current solver in place. |
| COMPARISON-5 | When two candidates differ by less than the equivalence margin, the comparison SHOULD keep the simpler one. | A grouped kernel that saves nothing measurable gives way to the plain one. |
| COMPARISON-6 | A comparison MUST freeze a setting that it tunes before it evaluates that setting on scenes and seeds that the tuning never used. | The thresholds of the choice of level, tuned on ten scenes, face ten other scenes once fixed. |
| COMPARISON-7 | The reference of a comparison MUST NOT share the computation under test, such as its kernel of pairs, its summation or its rounding. | The direct summation that checks the tree runs in binary64 in a package of its own. |
| COMPARISON-8 | An automatic switch between two methods MUST rest on a crossover that a comparison measured, with separate thresholds for entering and for leaving it. | The switch from the tree to the fast multipole method has two thresholds, so that it does not flap. |

A comparison that tunes and evaluates on the same scenes
overestimates the setting that it selects
([Cawley and Talbot, 2010][cawley-talbot]).
An equivalence margin turns "no measurable difference" into a test
that can pass or fail
([Lakens, 2017][lakens]).
Repeated runs at every level that varies,
summarised by an interval on the size of the effect,
make a benchmark rigorous within a bounded time
([Kalibera and Jones, 2013][kalibera-jones]).

## Sampling

| Identifier | Rule | Example |
| --- | --- | --- |
| SAMPLING-1 | On a fixture small enough for it, a check of accuracy MUST compare every target with an independent direct reference. | The force on each of a thousand bodies is checked against direct summation in binary64. |
| SAMPLING-2 | On a larger fixture, a check of accuracy MUST use at least 4 096 targets stratified across the domain, plus a set of hard targets at cell boundaries, in the core, near a cancellation of the force and beside each encounter, and MUST report the hard targets apart. | The report of the production galaxy gives the stratified p99 and, beside it, the worst hard target. |
| SAMPLING-3 | A report MUST present a sampled maximum as a lower bound of the true maximum. | "The largest error found is 8 × 10⁻⁴" never reads as "the error never exceeds 8 × 10⁻⁴". |
| SAMPLING-4 | A check of a conserved quantity MUST normalise linear momentum by the initial sum of μ\|v\| and angular momentum by the initial sum of μ\|r × v\| in the barycentric reference frame, where μ is the mass parameter of each body, and MUST account apart for the energy that mergers dissipate, the work of interventions and of external fields, and the numerical error. A group whose sum of mass parameters is zero has no barycentre, and its check MUST declare the reference frame that it uses instead. | The energy balance of a cloud shows its mergers, its impulses and its numerical drift on three lines. |
| SAMPLING-5 | When chaos decides the outcome of a check, the check MUST compare distributions over runs with matched seeds, at least eight per candidate, and MUST add runs until the interval of the difference decides. | Two solvers each run eight discs from the same eight seeds, and the onsets of their bars are compared as two distributions. |

SAMPLING-5 follows from the instability of the N-body problem:
small differences between two runs grow exponentially
([Miller, 1964][miller]),
so two single runs of a chaotic system
cannot show which method is right.

## Faults

| Identifier | Rule | Example |
| --- | --- | --- |
| FAULT-1 | Every check that forbids something MUST keep a seeded fault on which it fails. | The architecture test keeps a copy of the workspace with a port that imports an adapter, and reports it. |
| FAULT-2 | A check of a write to storage MUST interrupt the write between every two of its steps, the renaming of the save file included, and MUST repeat the write on a full disk. | A save cut after its temporary file and before the renaming leaves the previous save readable. |

A check that has never failed on a seeded fault
gives no evidence that it can fail
([Jia and Harman, 2011][jia-harman]).
Applications that update files can lose data
at points between their steps that a test never visits
([Pillai and others, 2014][pillai]).

## Metamorphic relations

| Identifier | Rule | Example |
| --- | --- | --- |
| METAMORPHIC-1 | Where no reference gives the expected result, a criterion SHOULD compare two runs that a metamorphic relation links. | The same stellar system, moved by a whole number of cells, gives the same bits at every step. |

| Relation | First run | Second run | What stays equal |
| --- | --- | --- | --- |
| Translation | A fixture at the origin | The same fixture moved by a whole number of cells | Every bit of the relative state |
| Pace | A century at a slow pace | The same century at the fastest pace | Periods, energy and phase, within their tolerances |
| Camera | No camera | Any path of the camera, at the same physical inputs | Every protected fact |
| Workers | One worker | Two or three workers | Every bit of every revision |
| Save | An uninterrupted run | The same run, saved and resumed at a date | Every bit of every later revision |
| Store | The store of entities in one sequence | The same store rebuilt in another sequence | Every link of the chronicle and every receipt |
| Phenomenon | Gravity alone | Gravity with collision, on a fixture without contact | Every criterion of gravity |

A metamorphic relation checks a result through its link to another run
when no single run has a known expected output
([Chen and others, 2018][chen]).

## References

- [Cawley and Talbot, 2010, On over-fitting in model selection
  and subsequent selection bias in performance evaluation][cawley-talbot]
- [Chen and others, 2018, Metamorphic testing:
  a review of challenges and opportunities][chen]
- [Jia and Harman, 2011, An analysis and survey
  of the development of mutation testing][jia-harman]
- [Kalibera and Jones, 2013, Rigorous benchmarking
  in reasonable time][kalibera-jones]
- [Lakens, 2017, Equivalence tests: a practical primer][lakens]
- [Miller, 1964, Irreversibility in small stellar
  dynamical systems][miller]
- [Pillai and others, 2014, All file systems are not created equal][pillai]

[cawley-talbot]: https://www.jmlr.org/papers/v11/cawley10a.html
[chen]: https://i.cs.hku.hk/~tse/Papers/2010s/hlmtCSUR.html
[jia-harman]: https://web.eecs.umich.edu/~weimerw/2020-481F/readings/mutation-testing.pdf
[kalibera-jones]: https://kar.kent.ac.uk/id/document/3127886
[lakens]: https://pmc.ncbi.nlm.nih.gov/articles/PMC5502906
[miller]: https://articles.adsabs.harvard.edu/pdf/1964ApJ...140..250M
[pillai]: https://usenix.org/node/186195
