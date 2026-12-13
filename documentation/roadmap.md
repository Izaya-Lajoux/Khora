# Roadmap

The roadmap sets the sequence in which Khôra grows,
in the form of
[ADR 0036](decisions/0036-keep-the-roadmap-the-backlog-and-the-logbook-as-three-project-records.md).
Work package 1, gravity and the galaxy,
reaches five milestones through nineteen increments.
Each increment is playable from end to end
and lists the criteria that it adds.
It meets its definition of done
when these criteria and those of every earlier increment
pass on one commit, as VERDICT-5 states
([method](reference/test-strategy/method.md)).
The last increment of a milestone completes it.
The [test strategy](reference/test-strategy/README.md)
defines every criterion,
the [backlog](backlog.md) holds the items that an increment waits for,
and the [logbook](logbook/README.md) records what the work tried and measured.

## Milestones

| Milestone | Name | What a player can do | Increments |
| --- | --- | --- | --- |
| MILESTONE-1 | The round trip | Select one star in the whole disc, enter its stellar system, watch a planet orbit, then save, quit and come back to the same star | INCREMENT-1 to INCREMENT-5 |
| MILESTONE-2 | The local universe | Enter a cloud as a watcher, follow a comet, become a god, preview and apply one impulse, watch the impact, read why it happened and resume from a save | INCREMENT-6 to INCREMENT-14 |
| MILESTONE-3 | The living galaxy | Watch a satellite galaxy perturb a disc and its halo, follow a star across an arm, and rise from a planet into its sky | INCREMENT-15 to INCREMENT-17 |
| MILESTONE-4 | The galactic save | Save while a satellite galaxy perturbs the disc, visit another region and come back to the moving arm | INCREMENT-18 |
| MILESTONE-5 | Qualification | Make the whole journey on the qualification machine and compare it with play that never stopped | INCREMENT-19 |

## Work package 1: gravity and the galaxy

### The round trip

The repository first takes the tree that the
[packages](reference/architecture/packages.md) page derives,
so that the architecture test checks the product
from its first line of code.

| Increment | What a player can do | Criteria that it adds | Waits for |
| --- | --- | --- | --- |
| INCREMENT-1 | Start an empty universe and watch its date advance; pan, pause and resume; run the same sequence with no window | CRITERION-UNIVERSE-31, CRITERION-ARCHITECTURE-1, CRITERION-ARCHITECTURE-2, CRITERION-ARCHITECTURE-3, CRITERION-ARCHITECTURE-4, CRITERION-ARCHITECTURE-5, CRITERION-ARCHITECTURE-13, CRITERION-ARCHITECTURE-14, CRITERION-ARCHITECTURE-26, CRITERION-ARCHITECTURE-28 | BACKLOG-1, BACKLOG-2, BACKLOG-3, BACKLOG-4, BACKLOG-5, BACKLOG-6 |
| INCREMENT-2 | Watch a planet orbit its star with its trail, the orbit checked against the reference, and drawn through Vulkan | CRITERION-UNIVERSE-6, CRITERION-UNIVERSE-8, CRITERION-UNIVERSE-18, CRITERION-GRAVITY-1, CRITERION-GRAVITY-2, CRITERION-GRAVITY-5, CRITERION-GRAVITY-8, CRITERION-ARCHITECTURE-18, CRITERION-ARCHITECTURE-21, CRITERION-ARCHITECTURE-22, CRITERION-ARCHITECTURE-24 | — |
| INCREMENT-3 | See the whole disc, select one star near an arm, and enter its stellar system through the identity of that star | CRITERION-GALAXY-6, CRITERION-GALAXY-7, CRITERION-GALAXY-14, CRITERION-GALAXY-15, CRITERION-GALAXY-17, CRITERION-GALAXY-19, CRITERION-PERFORMANCE-22, CRITERION-GALAXY-27 | BACKLOG-43, BACKLOG-44, BACKLOG-45 |
| INCREMENT-4 | Zoom out and in again, move sideways on the approach and cross a cell: the star keeps its place, its colour and its light | CRITERION-GALAXY-18, CRITERION-GALAXY-20 | — |
| INCREMENT-5 | Save, quit, reopen and go on: the next orbit matches a run that never stopped | CRITERION-SAVE-2, CRITERION-SAVE-3, CRITERION-SAVE-10 | — |

### The local universe

| Increment | What a player can do | Criteria that it adds | Waits for |
| --- | --- | --- | --- |
| INCREMENT-6 | Watch three bodies, the Solar System and a cloud of a thousand bodies move under one law, and start in any of the four starting universes | CRITERION-UNIVERSE-11, CRITERION-UNIVERSE-16, CRITERION-UNIVERSE-17, CRITERION-GRAVITY-3, CRITERION-GRAVITY-4, CRITERION-ROLE-11, CRITERION-PERFORMANCE-18, CRITERION-ARCHITECTURE-7, CRITERION-ARCHITECTURE-12, CRITERION-ARCHITECTURE-16, CRITERION-ARCHITECTURE-17, CRITERION-ARCHITECTURE-19, CRITERION-ARCHITECTURE-25, CRITERION-ARCHITECTURE-27 | BACKLOG-10, BACKLOG-11 |
| INCREMENT-7 | As a god, create, remove and push bodies, preview an impulse before confirming it, and see the universe keep its laws | CRITERION-ROLE-1, CRITERION-ROLE-3, CRITERION-ROLE-4, CRITERION-ROLE-5, CRITERION-ROLE-20, CRITERION-ROLE-21, CRITERION-ROLE-22, CRITERION-ROLE-26, CRITERION-ARCHITECTURE-8, CRITERION-ARCHITECTURE-11 | — |
| INCREMENT-8 | Play from one second per second to a century per second, pause at any moment, and see the pace that the simulation reaches | CRITERION-UNIVERSE-12, CRITERION-UNIVERSE-13, CRITERION-GRAVITY-13, CRITERION-PERFORMANCE-13, CRITERION-PERFORMANCE-14 | — |
| INCREMENT-9 | Climb the containers from a moon to the universe, slide the view from a moon to a neighbouring star, and move a stellar system ten light-years away unchanged | CRITERION-UNIVERSE-2, CRITERION-UNIVERSE-3, CRITERION-UNIVERSE-4, CRITERION-UNIVERSE-5, CRITERION-UNIVERSE-15, CRITERION-GRAVITY-7, CRITERION-GRAVITY-9, CRITERION-GRAVITY-11, CRITERION-ROLE-10, CRITERION-ARCHITECTURE-20 | — |
| INCREMENT-10 | Inspect gravity computed at four levels of resolution, chosen by relevance, with every fact unchanged across a change of level | CRITERION-UNIVERSE-19, CRITERION-UNIVERSE-20, CRITERION-UNIVERSE-22, CRITERION-UNIVERSE-23, CRITERION-UNIVERSE-24, CRITERION-UNIVERSE-25, CRITERION-UNIVERSE-26, CRITERION-UNIVERSE-27, CRITERION-UNIVERSE-28, CRITERION-UNIVERSE-29, CRITERION-UNIVERSE-30, CRITERION-ARCHITECTURE-9 | BACKLOG-13 |
| INCREMENT-11 | Watch two bodies merge, and a third body change its orbit because of it | CRITERION-UNIVERSE-7, CRITERION-UNIVERSE-14, CRITERION-UNIVERSE-21, CRITERION-GRAVITY-12, CRITERION-GRAVITY-14, CRITERION-GRAVITY-15, CRITERION-GRAVITY-16, CRITERION-GRAVITY-17, CRITERION-GRAVITY-19, CRITERION-GRAVITY-20, CRITERION-ROLE-2, CRITERION-ROLE-18, CRITERION-ARCHITECTURE-15 | — |
| INCREMENT-12 | Ride with a comet, change role without losing it, see a stale preview refused, and follow it into the body that it merges with | CRITERION-ROLE-6, CRITERION-ROLE-7, CRITERION-ROLE-8, CRITERION-ROLE-9, CRITERION-ROLE-27 | — |
| INCREMENT-13 | Ask why a planet moved and read the causes in the chronicle, what happened out of view included | CRITERION-UNIVERSE-9, CRITERION-UNIVERSE-10, CRITERION-GRAVITY-18, CRITERION-ROLE-14, CRITERION-ROLE-15, CRITERION-ROLE-16, CRITERION-ROLE-17, CRITERION-ARCHITECTURE-10 | — |
| INCREMENT-14 | Save in one role and resume in another, keep named saves, and play the whole local session again | CRITERION-SAVE-5, CRITERION-SAVE-6, CRITERION-SAVE-7, CRITERION-SAVE-8, CRITERION-ROLE-12, CRITERION-ROLE-31 | — |

### The living galaxy

| Increment | What a player can do | Criteria that it adds | Waits for |
| --- | --- | --- | --- |
| INCREMENT-15 | Watch the spherical baseline turn, its solver chosen at matched error, with or without the graphics card | CRITERION-GALAXY-1, CRITERION-GALAXY-2, CRITERION-GALAXY-3, CRITERION-GALAXY-4, CRITERION-GRAVITY-6, CRITERION-PERFORMANCE-12, CRITERION-PERFORMANCE-15, CRITERION-PERFORMANCE-16, CRITERION-PERFORMANCE-17 | BACKLOG-16, BACKLOG-17, BACKLOG-18 |
| INCREMENT-16 | Watch a satellite galaxy perturb a disc and its halo, follow a star across an arm, and see a deflected star keep its own orbit | CRITERION-GALAXY-8, CRITERION-GALAXY-9, CRITERION-GALAXY-10, CRITERION-GALAXY-11, CRITERION-GALAXY-12, CRITERION-GALAXY-16, CRITERION-GALAXY-21 | BACKLOG-19 |
| INCREMENT-17 | Rise from the surface of a planet into orbit: more and more stars appear in the colours of their temperatures, refracted near the horizon, and a nebula glows through its own medium | CRITERION-GALAXY-22, CRITERION-GALAXY-23, CRITERION-GALAXY-24, CRITERION-GALAXY-25, CRITERION-GALAXY-26 | — |

### The galactic save

| Increment | What a player can do | Criteria that it adds | Waits for |
| --- | --- | --- | --- |
| INCREMENT-18 | Save while the satellite perturbs the disc, visit another region, come back to the moving arm, and open a save of an earlier generator | CRITERION-SAVE-1, CRITERION-SAVE-4, CRITERION-GALAXY-5, CRITERION-GALAXY-13 | — |

### Qualification

| Increment | What a player can do | Criteria that it adds | Waits for |
| --- | --- | --- | --- |
| INCREMENT-19 | Make the whole journey on the qualification machine, through 300 million represented bodies, then try one billion | CRITERION-PERFORMANCE-1, CRITERION-PERFORMANCE-2, CRITERION-PERFORMANCE-3, CRITERION-PERFORMANCE-4, CRITERION-PERFORMANCE-5, CRITERION-PERFORMANCE-6, CRITERION-PERFORMANCE-7, CRITERION-PERFORMANCE-8, CRITERION-PERFORMANCE-9, CRITERION-PERFORMANCE-10, CRITERION-PERFORMANCE-11, CRITERION-PERFORMANCE-19, CRITERION-PERFORMANCE-20, CRITERION-PERFORMANCE-21, CRITERION-PERFORMANCE-23, CRITERION-SAVE-9, CRITERION-ARCHITECTURE-23 | BACKLOG-42, BACKLOG-22, BACKLOG-23, BACKLOG-24, BACKLOG-46, BACKLOG-25 |

## Later work packages

Their sequence stays open until the work reaches MILESTONE-5
(BACKLOG-26).
Each brings its own rules and criteria,
and makes these criteria of the test strategy possible.

| Work package | What it adds | Criteria that it makes possible |
| --- | --- | --- |
| Living subjects and the colony role | A community whose people work, eat and follow the decisions of a council, and who go on while the player is away | CRITERION-ROLE-23, CRITERION-ROLE-24 |
| The wanderer role | One person or a small band, with senses, needs, possessions and relationships, who can die | CRITERION-ROLE-25 |
| The lineage role | A line of living things from one cell upward, whose forms the universe selects | CRITERION-ROLE-28, CRITERION-ROLE-29, CRITERION-ROLE-30 |
| The civilisation role | Institutions, settlements and reports that take time to travel | None yet: its rules come with its specification |
| An instrument view | The light that a receiver detects, at the date when it arrives | CRITERION-ROLE-13 |
| A relativistic model of gravity | Terms beyond Newton for weak fields, declared with the observable that they serve | CRITERION-GRAVITY-10 |

## Criteria that wait for a condition

| Criterion that waits | Runs when |
| --- | --- |
| CRITERION-ARCHITECTURE-6 | The history holds fifty commits that touch two modules |
| CRITERION-UNIVERSE-1 | Every scale of the [universe](reference/specification/universe.md) page exists |
| CRITERION-ROLE-19 | Every role of ROLE-1 exists |
