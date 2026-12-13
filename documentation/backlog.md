# Backlog

The backlog ranks the work to do next, in the form of
[ADR 0036](decisions/0036-keep-the-roadmap-the-backlog-and-the-logbook-as-three-project-records.md).
One item is active at a time.
The next items wait by rank,
and the parked items wait for the condition of their return.
An item is one of three kinds:

- A task changes the repository.
- An experiment settles an open choice by a measurement,
  with the outcome that decides each way declared before it runs.
- A question waits for a choice of the author.

Of two items, the one whose failure would void the other ranks first.
Between two independent items, the shorter one that reaches play does.
A parked item returns when it changes a decision that a player can reach,
breaks a promise of the current build,
or answers a question that blocks the next milestone.
An item leaves the backlog once done,
and the [logbook](logbook/README.md) keeps what it measured.
The [roadmap](roadmap.md) names the increments that wait for each item.

## Active item

| Item | Kind | Work | Done when | Before |
| --- | --- | --- | --- | --- |
| BACKLOG-1 | Task | Move the twelve packages of `toolchain/` to `source/modules/toolchain/`, its configurator apart (ADR 0017) | `cargo metadata` lists the twelve packages under `source/modules/toolchain/`, and `check` passes | INCREMENT-1 |

| Card | Value |
| --- | --- |
| Starting state | The repository that the [logbook](logbook/2026-12-13-the-repository-against-the-derived-tree.md) measured on 2026-12-13: the packages of `toolchain/` and its configurator outside `source/` |
| Expectation | Only paths change, and Cargo builds the same graph of packages |
| Verification | The packages listed by `cargo metadata` before and after the move, compared path by path |
| Resume | Open the repository at `main` and move `toolchain/` with `git mv` |

## Next items

| Item | Kind | Work | Done when | Before |
| --- | --- | --- | --- | --- |
| BACKLOG-2 | Task | Split the package of the application of `toolchain` into `toolchain-domain` and `toolchain-application` (ADR 0016, DEPENDENCY-2, DEPENDENCY-9) | The domain depends only on the shared kernel, and `check` passes | INCREMENT-1 |
| BACKLOG-3 | Task | Move the configurator of `toolchain` to `source/configurators/development/`, as the package `configurator-development` (ADR 0017, NAME-2) | `cargo metadata` lists `configurator-development` at that path, and `check` passes | INCREMENT-1 |
| BACKLOG-4 | Task | Place the configurator of the unattended configuration at `source/configurators/unattended/`, as the package `configurator-unattended` (NAME-2) | CRITERION-ARCHITECTURE-4 counts no name of a configuration taken from a device | INCREMENT-1 |
| BACKLOG-5 | Task | Declare the table `[package.metadata.architecture]` with its key `allowed-external-packages` in every manifest (ADR 0019) | Every manifest declares its closed list | INCREMENT-1 |
| BACKLOG-6 | Task | Add `lints.architecture` to `check`, with the driven port `for-reading-workspaces` and the adapter `cargo` (ADR 0018) | CRITERION-ARCHITECTURE-1 passes on the workspace and on its copy with seeded faults | INCREMENT-1 |
| BACKLOG-8 | Task | Carry into the repository, in English, the programs and the raw outputs of the measured entries of the logbook dated 2026-12-12 and 2026-12-13 | Every measured entry links its program and its raw output, and a how-to guide runs each program again from a clone | — |
| BACKLOG-43 | Task | Build planar tori in Rust from orbits integrated in a potential of flat rotation: radial anomaly, Fourier residuals, binary angles, velocities from the series (ADR 0037) | Over 100 periods each torus stays within TOLERANCE-PHASE of the integration and the energy of its states within TOLERANCE-ENERGY, and the time of one evaluation is measured | INCREMENT-3 |
| BACKLOG-44 | Experiment | Build the tori of the first galaxy in three dimensions, in the radial anomaly and the vertical angle, from nearly circular to the most eccentric orbits (ADR 0037) | CRITERION-GALAXY-27 passes on the grid; a family of orbits where it fails takes a generating function over an isochrone toy | INCREMENT-3 |
| BACKLOG-45 | Experiment | Measure the share of the first galaxy on orbits without a torus, from the drift of their frequencies between the two halves of an integration (ADR 0037) | The share is known; if those members fit within the memory that PERFORMANCE-11 allows as explicit members, they become explicit, otherwise each takes the nearest regular torus and carries its error | INCREMENT-3 |
| BACKLOG-10 | Experiment | Choose the layout of the bodies and the kernel of interaction: records, columns or blocks of columns; portable or vector forms; leaves of 8 to 64 bodies read out of sequence (ADR 0027) | CRITERION-PERFORMANCE-18 decides, with the losing candidates kept (RECORD-2) | INCREMENT-6 |
| BACKLOG-11 | Experiment | Optimise at link time across all the packages, against the default profile (ADR 0016) | CRITERION-ARCHITECTURE-27 decides; no kernel faster with the release profile refutes it | INCREMENT-6 |
| BACKLOG-12 | Experiment | Split the motion inside stellar systems as [WHFast][whfast] does, with velocities in binary32, which would bring a body back to 36 bytes (ADR 0031) | CRITERION-ARCHITECTURE-21 decides with the split; a phase beyond TOLERANCE-PHASE within 100 orbits refutes it | — |
| BACKLOG-13 | Experiment | Choose the policy that picks the level of resolution: tune it on some scenes, freeze it, then evaluate it on reserved scenes; drop every policy that misses a protected fact or breaks a tolerance, keep those that no other beats on every cost, and take the one with the smallest worst relative overhead | COMPARISON-6 holds on the scenes of CRITERION-UNIVERSE-28, and the run records the choice | INCREMENT-10 |
| BACKLOG-16 | Experiment | Count the full evaluations of the force per T₀ of the converged spherical baseline, which sets the time left to each evaluation within the 1 800 s of PERFORMANCE-5 | CRITERION-GALAXY-4 converges and gives the count | INCREMENT-15 |
| BACKLOG-17 | Experiment | Choose the default galactic solver: the tree or the fast multipole method at matched error, with a persistent pool of workers, a build of monopoles alone and a resident hierarchy among the candidates (ADR 0024) | CRITERION-PERFORMANCE-16 decides, and an automatic switch rests on a measured crossover (COMPARISON-8) | INCREMENT-15 |
| BACKLOG-18 | Experiment | Keep the explicit bodies resident on the graphics card and send them by differences, which removes the round trip of each step (ADR 0026) | CRITERION-PERFORMANCE-17 and the bytes per step that PERFORMANCE-16 reports decide; a loss of the device that loses a fact refutes it (CRITERION-PERFORMANCE-15) | INCREMENT-15 |
| BACKLOG-19 | Experiment | Choose the smallest resolution of the disc and the halo that keeps the arms, the heating of the disc, the wake and the path of the satellite | CRITERION-GALAXY-9, CRITERION-GALAXY-10 and CRITERION-GALAXY-11 converge | INCREMENT-16 |
| BACKLOG-42 | Question | Choose how the development machine is held to four processor cores, 16 GB of memory and 4 GB of memory on its graphics card (PERFORMANCE-2) | The performance page states how each size is held | INCREMENT-19 |
| BACKLOG-22 | Experiment | Measure the cost of stochastic rounding on the graphics card (ROUNDING-2) | CRITERION-ARCHITECTURE-23 decides | INCREMENT-19 |
| BACKLOG-23 | Experiment | Draw the distant sky into a cube image refreshed about once per second instead of at every frame (LIGHT-4) | CRITERION-PERFORMANCE-21 and CRITERION-GALAXY-18 decide; a frame that moves a landmark beyond TOLERANCE-CENTROID refutes it | INCREMENT-19 |
| BACKLOG-24 | Experiment | Generate the visible stars on the graphics card of the qualification machine (ADR 0033) | CRITERION-PERFORMANCE-23 decides; fewer stars than a frame needs refute it | INCREMENT-19 |
| BACKLOG-46 | Experiment | Replace the stored coefficients of the tori by polynomials in the actions only where reading the tables bounds the frame (ADR 0037) | The trace of CRITERION-PERFORMANCE-23 shows whether reading the tables of tori bounds the frame | INCREMENT-19 |
| BACKLOG-25 | Experiment | Compare the energy of two settings that reach the same pace (PERFORMANCE-17) | CRITERION-PERFORMANCE-20 decides; a card with no counter of energy leaves it inconclusive (RECORD-3) | INCREMENT-19 |

## Parked items

| Item | Kind | Idea | Returns when |
| --- | --- | --- | --- |
| BACKLOG-26 | Question | The sequence of the later work packages of the roadmap | The work reaches MILESTONE-5 |
| BACKLOG-27 | Question | Whom Khôra is for | A build is about to go into someone else's hands |
| BACKLOG-28 | Question | The licence of the repository and of its builds | A build is about to go into someone else's hands |
| BACKLOG-29 | Question | A price for the interventions of the god, such as an energy, a rarity or a limited reach | The newcomer of CRITERION-ROLE-21 sees no reason to choose one intervention over another |
| BACKLOG-30 | Question | What crosses from one branch to another: what the player learned, what the player made, or nothing | Named branches enter play (SAVE-12) |
| BACKLOG-31 | Question | Several players in one universe, with their rights over time and branches | A second player comes into scope |
| BACKLOG-32 | Experiment | Index the arrivals of light: emissions sorted by epoch into octrees of spatial cells, and the dated path of an emitter cut at each impulse or merger, against a direct search of every arrival | An instrument view enters a work package |
| BACKLOG-33 | Experiment | Keep a flare as a shell of light between two dates, which goes on travelling after its source fades, and test emitters and receivers by pairs of cells | An instrument view enters a work package |
| BACKLOG-34 | Experiment | Keep past trajectories as pieces with their interval of validity, and reuse a dated tile of observation while its flux, direction and dates stay within their budgets | An instrument view enters a work package |
| BACKLOG-35 | Experiment | Gather diffuse light in a hierarchy of pixels of equal area on the sphere, and subtract a star from it once the simulation resolves the star | BACKLOG-23 fails |
| BACKLOG-36 | Experiment | Wake a region when a certified bound that excludes any contact before a date expires | The scheduling of intervals dominates the profile of INCREMENT-10 or of a later increment |
| BACKLOG-37 | Experiment | Advance each region until its next guaranteed message, as a conservative parallel simulation does | Two regions compute in parallel |
| BACKLOG-38 | Experiment | Eclipses at the date of passage, echoes of light after scattering, and beams split where a cloud or a receiver fills a small part of them | An instrument view enters a work package |
| BACKLOG-39 | Experiment | Knowledge with the age of its evidence, relays that carry orders, and the place of an event found from several observatories | The civilisation role enters a work package |
| BACKLOG-40 | Experiment | Fluxes kept equal across levels of resolution for fields on a mesh | The first phenomenon on a mesh enters a work package |
| BACKLOG-41 | Experiment | Share the history that two branches have in common, and compute again only what one branch changed | Named branches enter play (SAVE-12), or a save exceeds PERFORMANCE-12 |

[whfast]: https://arxiv.org/abs/1506.01084
