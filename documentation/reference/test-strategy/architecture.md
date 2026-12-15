# Architecture

This page states the criteria for the rules of the
[architecture](../architecture/README.md) pages,
and the criteria that confirm the [decisions](../../decisions/).
The [fixtures](fixtures.md) page defines every fixture that they name.

## Structure

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-1 | DEPENDENCY-1, DEPENDENCY-2, DEPENDENCY-3, DEPENDENCY-4, DEPENDENCY-5, DEPENDENCY-6, DEPENDENCY-7, DEPENDENCY-8, DEPENDENCY-9, EXTERNAL-PACKAGE-1, EXTERNAL-PACKAGE-2, TEMPLATE-NODE-1, NAME-1, NAME-3, CONNECTOR-1, ADR 0014, ADR 0016, ADR 0017, ADR 0018, ADR 0019, ADR 0020 | Test | The architecture test of `check`, on the workspace of the repository and on a copy seeded with one fault per rule | Violations reported, with their rule | Count of violations | The list of seeded faults | Zero on the repository; every seeded fault reported, which FAULT-1 requires |
| CRITERION-ARCHITECTURE-2 | REALISATION-1 | Inspection | The compiler on the workspace, and a reading of each driving adapter | Driving ports that the application does not realise; driven ports that their adapters do not realise; driving adapters that do not call their port | Count | REALISATION-1 | Zero |
| CRITERION-ARCHITECTURE-3 | PORT-1 | Inspection | The tree of the repository | Driving ports without a test harness or without a caller; driven ports without a test double or without another driven adapter | Count of ports | PORT-1 | Zero |
| CRITERION-ARCHITECTURE-4 | NAME-2 | Inspection | The names of the configurations | Names taken from a device or a technology | Count of names | NAME-2 | Zero |
| CRITERION-ARCHITECTURE-5 | FORM-1, FORM-2, FORM-3 | Inspection | The record of each component, at the commit that adds its first code | Records that lack one of the thirteen fields of FORM-3; forms that differ from the first question of the decision list that answers yes; new modules created while an existing module could take the component | Count of records | FORM-1, FORM-2 and FORM-3 | Zero |
| CRITERION-ARCHITECTURE-6 | MODULE-1, MODULE-2, ADR 0015 | Analysis | The first fifty commits of the history that touch two modules | Change coupling of each pair of modules, as [Code Maat][code-maat] measures it | Ratio | The threshold s of the template | At or below s for every pair; above it, the two modules merge or their boundary moves |

## Data, revisions and ports

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-7 | OWNERSHIP-1, REVISION-1, REVISION-2, REVISION-3, ADR 0021 | Test | Readers that query `cloud` while intervals commit; a change refused after its preparation | Answers that mix two dates; parts of the refused change found in any revision; writers of one datum at one time | Count | One date per answer; the revision before the refused change | Zero for each |
| CRITERION-ARCHITECTURE-8 | REVISION-4 | Test | An order accepted by `role` and applied by `simulation`, with a fault injected between the two writes | Revisions in which one part of the change shows without the other | Count of revisions | REVISION-4 | Zero |
| CRITERION-ARCHITECTURE-9 | OWNERSHIP-2 | Test | Indices, caches, columns and published observations after a reload and after a change of level | Derived representations that name no source or no revision, or that name a revision older than the one they claim | Count | OWNERSHIP-2 | Zero |
| CRITERION-ARCHITECTURE-10 | IDENTITY-1, ADR 0023 | Test | The store of entities of `capture` rebuilt in another sequence | Links of the chronicle and receipts that lead to another entity | Count of links | The run before the rebuild, as the metamorphic relation of the store states | Zero |
| CRITERION-ARCHITECTURE-11 | PRESENTATION-1 | Test | The test harness of `presentation`, fed with recorded observations that a new role publishes, a test double of a role that `presentation` has never shown | Decisions, targets, constraints and reasons that the presentation fails to show; rules on what a role allows found in `presentation` | Count | The published observations | Zero for each, with no change to the code of `presentation` |
| CRITERION-ARCHITECTURE-12 | PORT-2 | Test | `cloud` and `production-galaxy`, the calls to each port of `simulation` counted per interval | Calls per interval, against the number of bodies | Count | One call per interval and per step level | The number of calls does not grow with the number of bodies |
| CRITERION-ARCHITECTURE-13 | PORT-3 | Inspection | The signatures of every port | Types that carry a reference to mutable state, a lock, a query of an entity component system or a handle of the graphics card | Count of types | PORT-3 | Zero |
| CRITERION-ARCHITECTURE-14 | CLOCK-1, CLOCK-2 | Test | A session with a test double of the monotonic clock, two front ends that observe it, and an order that supplies an elapsed time | Clocks that the session runs; elapsed times accepted from a player | Count | One clock; no time from a player | One clock; zero times accepted |
| CRITERION-ARCHITECTURE-15 | INTERVAL-1, ADR 0022 | Test | A century requested in one second, with a contact in its third year | Date at which the interval ends | Date unit | The date of the contact | The interval ends at the contact |
| CRITERION-ARCHITECTURE-16 | INTERVAL-2 | Test | `solar-system` advanced under two rates of display, such as 30 Hz and 144 Hz, with the same dated inputs | Bits of the state at the dates that both runs share | Count of differing dates | The run at the first rate | Zero |
| CRITERION-ARCHITECTURE-17 | ADR 0028 | Test | `cloud` advanced with one, two and three workers | Bits of every revision | Count of differing revisions | The run with one worker, as the metamorphic relation of the workers states | Zero |

## Numerics

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-18 | CELL-1, CELL-2, CELL-4, ADR 0030 | Inspection and test | The code that differences positions; a body moved across the boundary of its cell and back; the translation of CRITERION-UNIVERSE-6; the columns of the bodies after each step | Differences converted to binary32 before the subtraction of their keys; bits of the state after the return; bits of the translated run; bodies out of the sequence of their cell keys | Count | The state before the move; the run at the origin | Zero for each |
| CRITERION-ARCHITECTURE-19 | STEP-1, STEP-2, STEP-3, ADR 0022 | Inspection and test | The steps of `cloud`; a closed system of `cloud` with several step levels, at least eight runs from matched seeds | Steps that last other than a power of two of the date unit; total momentum; growth of the root mean square of the error of energy with time | Count; relative, as SAMPLING-4 states; exponent of a fit of the logarithms | Zero momentum change beyond the rounding of the state; the exponent ½ of a random walk | Zero steps; momentum at the rounding of the state; the interval of the exponent contains ½ and excludes 1 |
| CRITERION-ARCHITECTURE-20 | STEP-4 | Test | `earth-moon` sub-cycled inside the field of the Sun, over one year | Position of the Moon relative to the Earth | Degrees along the orbit of the Moon | The three bodies with one shared step | Within TOLERANCE-PHASE |
| CRITERION-ARCHITECTURE-21 | ROUNDING-1, ROUNDING-2, ROUNDING-3, ROUNDING-4, RESOLUTION-16, ADR 0031, ADR 0039 | Test | `two-body-eccentric` and `sun-earth`, the state stored and its pulls evaluated as the decisions state, against the binary64 reference with the same steps, at least eight runs from matched seeds; two witnesses: the velocities stored in binary32 with the same stochastic rounding, and, on `two-body-eccentric`, the initial velocities scaled by a declared factor, whose error of phase, predicted from Kepler's equation, stays within TOLERANCE-PHASE at 100 orbits and leaves it at 1 337 orbits; the pulls evaluated in binary32 reported beside them | Root mean square over the runs of the error of energy and of the error of phase of the relative orbit, sampled at log-spaced dates from 1 to 100 orbits; the exponent of the growth of each, fitted by least squares in log–log over that whole interval, with its 99 % interval | Energy relative to the initial energy; degrees; exponent | The binary64 reference | Each error at 100 orbits within its tolerance; each error extrapolated to 1 337 orbits, a century of the Moon, by the upper bound of its exponent, within TOLERANCE-ENERGY and TOLERANCE-PHASE; each witness fails |
| CRITERION-ARCHITECTURE-22 | ROUNDING-2, ADR 0031 | Test | An offset of 0.75 of its cell edge, stored in binary32 as the decision states, which receives 10⁶ additions of 10⁻¹⁰ of the edge | Change of the stored offset | Edges | The exact sum, 10⁻⁴ of the edge, and the binomial distribution of the stochastic roundings | Within the interval of that distribution at the probability that the criterion declares before the run; rounding to nearest, which leaves the offset unchanged, fails |
| CRITERION-ARCHITECTURE-23 | ROUNDING-2, ADR 0031 | Test | The objectives of CRITERION-PERFORMANCE-4 and CRITERION-PERFORMANCE-7, with stochastic rounding on, on the processor and on the graphics card | Time per update with stochastic rounding against rounding to nearest; the two objectives | ns; ratio | The same kernels with rounding to nearest | Both objectives still met |

## Graphics card and kernels

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-24 | ADR 0025 | Test | The dependency graph of `Cargo.lock`, as `dependencies.bans` checks it against the entries `deny` of `deny.toml`; each type exchanged with a shader, and the array that holds one; a witness for each kind of difference | Packages other than the adapters `vulkan` and the configurator `interactive` that depend on a binding of Vulkan; differences between the Rust type, by `offset_of!`, `size_of`, `align_of` and the types of its fields, and its twin in the SPIR-V: the offset, the type, the matrix stride and the order of each member, the alignment of an entry of an array, its size against the stride of the array, the offset of the array in its buffer, the size of a block | Count | The SPIR-V of the shaders: the types of the members and the decorations `Offset`, `ArrayStride`, `MatrixStride` and `RowMajor`, a matrix by rows refused | Zero for each; exactly one for each witness |
| CRITERION-ARCHITECTURE-25 | ADR 0027 | Test | The same build on a machine with a vector feature and on a machine without it | Tests that fail; results that differ beyond the tolerances | Count | The run on the machine without the feature | Zero for each |

## Modules tested apart

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-26 | ADR 0014, ADR 0015 | Test | The test suite of each module, with the test doubles of its driven ports in place of its neighbours, on a machine with no window, no writable file system and no graphics card | Tests that fail, and tests that need a neighbour, a window, a file or a graphics card | Count of tests | The test of orthogonality that the modules page gives for each module | Zero for each |
| CRITERION-ARCHITECTURE-27 | ADR 0016 | Inspection and test | The release profile of the workspace; the kernels of CRITERION-PERFORMANCE-18 built with that profile and with the default profile | Link-time optimisation other than fat, or more than one codegen unit; kernels that run slower with the release profile than with the default one | Count | The default release profile of Cargo | Zero for each |

## Project records

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-ARCHITECTURE-28 | ADR 0036 | Inspection | `documentation/roadmap.md`, `documentation/backlog.md` and every entry of `documentation/logbook/`, with the history of Git of these files | Increments that list no criterion or a criterion that the test strategy does not define; criteria of the test strategy that the roadmap does not place; items of the backlog active at once beyond one; entries of the logbook without a date, a kind or evidence; entries changed by a commit after the one that added them | Count | ADR 0036 and the criteria of the test strategy | Zero for each |

## References

- [Code Maat][code-maat]

[code-maat]: https://github.com/adamtornhill/code-maat
