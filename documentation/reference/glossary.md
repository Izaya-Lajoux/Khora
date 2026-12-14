# Glossary

This page defines the terms of Khôra
and the names that the repository gives them.
A concept has one term, and a term names one concept.

Terms from Rust and Cargo keep the meaning
that the [Cargo glossary][cargo-glossary] gives them.
Nix terms keep the meaning that the Nix and NixOS manuals give them.
A term of a tool or of a method that a reader could take
for a term of this page
takes the name of the tool or the method before it,
as the section on terms of tools and methods lists.

## Names in the repository

A name in the repository uses full English words,
in lowercase, with hyphens between the words.
It has no abbreviation and no acronym,
and it is never the name of a library of the Rust distribution,
such as `core` or `std`.
Its length has no limit, in words or in characters.
The name of a package derives from its path:
the segments of the path, joined by hyphens,
with each family name in the singular.

| Where | Name | What it names |
| --- | --- | --- |
| `<repository>` | `khora` | The repository: the workspace of Khôra |
| `<module>` | `simulation` | The module that evolves the universe and records what happens in it, with or without a player |
| `<module>` | `role` | The module that holds the roles of the players: what each role perceives and decides, the sessions, the observations and the orders |
| `<module>` | `presentation` | The module that turns the situation of a player into something to perceive and to act on |
| `<module>` | `toolchain` | The module that runs the checks, fixes and builds of the repository |
| `<configuration>` | `interactive` | The assembly in which a person plays |
| `<configuration>` | `batch` | The assembly that runs with no person present: tests, measurements and qualification runs |
| `<configuration>` | `development` | The assembly of `toolchain` that the development shell runs |
| Table of `package.metadata` | `architecture` | The data of a package that the architecture test reads |
| Key in that table | `allowed-external-packages` | The closed list of the external packages that the package may depend on |

The table `package.metadata.architecture` reads as follows
in the manifest of a package:

```toml
[package.metadata.architecture]
allowed-external-packages = ["clap"]
```

[Cargo ignores the `package.metadata` table][cargo-metadata]
and leaves it to the tools that read it.
The [packages](architecture/packages.md) page gives
the purposes of the ports and the technologies of the adapters.

## The universe and its computation

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| universe | Everything that the simulation computes, in one state and on one timeline. | univers | Project |
| timeline | Ordered set of the instants of a universe, shared by every scale and every role. | ligne du temps | Project |
| instant | Point of the timeline. | instant | Project |
| pace | Duration of the timeline that elapses per second of wall-clock time. | allure | Project |
| date | Value that designates an instant, in the unit that the universe declares. | date | Project |
| entity | Thing that exists in the universe and has a state: a molecule, a cell, a person, a town, a star. | entité | Project |
| persistent identifier | Identifier that names one entity for the whole history of a universe, whatever its storage. | identifiant persistant | Project |
| body | Physical entity with a mass, a position and a velocity, in the sense of mechanics. | corps | Project |
| mass parameter | Product GM of the Newtonian constant of gravitation and the mass of a body, in m³ s⁻²: the only form in which the simulation and the role carry a mass. | paramètre de masse | [IAU 2015 Resolution B3][iau-b3] |
| organism | Living entity made of cells, such as a person, an animal or a plant. | organisme | Project |
| container | Entity that holds bodies or other containers: a planetary system, a stellar system, the universe. | conteneur | Project |
| reference frame | Origin and axes in which a container places its contents. | repère | Project |
| placement | Position of the origin of a reference frame in the reference frame of its parent. | placement | Project |
| octree | Tree that divides a cube into eight equal cubes at each of its levels. | octree | [Bédorf, Gaburov and Portegies Zwart, 2012][bedorf-2012] |
| leaf edge | Edge of the smallest cells of the octree of a reference frame, a power of two metres that each frame chooses. | arête des feuilles | Project |
| cell key | Integer that holds the indices of a cell of an octree on the three axes. | clé de cellule | Project |
| offset | Position of a body inside its cell, in units of the edge of the cell. | décalage | [TPIC, 2026][tpic] |
| step level | Rank k of a step that lasts the longest step divided by 2ᵏ. | niveau de pas | [Makino and others, 2006][makino-2006] |
| stochastic rounding | Rounding to one of the two neighbouring representable numbers, with probabilities that make the expected result exact. | arrondi stochastique | [Croci and Giles, 2022][croci-giles] |
| draw | Words that a counter-based generator gives for one subject of one update, from the seed of the universe, the purpose of the draw, the draw index, the persistent identifier of the subject and the date. | tirage | [Salmon and others, 2011][random123] |
| purpose of a draw | What a draw serves, such as the rounding of the offset of a position after a drift. | finalité d'un tirage | Project |
| draw index | Number that tells apart several updates of one subject at one date. | indice de tirage | Project |
| orbit | Path of a body under gravity, described by its shape and by the position of the body along it. | orbite | Project |
| population | Set of entities of one kind represented together by a collective state. | population | Project |
| explicit member | Member of a population whose state the simulation stores individually. | membre explicite | Project |
| unresolved member | Member of a population whose state follows from its key, the recipe of its population, the version of its generator and the date. | membre irrésolu | Project |
| generator | Procedure that gives the attributes and the motion of every member of a population from its key, the recipe of the population and the date. | générateur | Project |
| generated motion | Position and velocity that a generator gives a member at a date, with no stored state. | mouvement généré | [Binney, Wright and Vasiliev, 2025][agama-tori] |
| known body | Body that the player has observed, selected or acted on, or that a cause from the player has reached. | corps connu | Project |
| limiting magnitude | Faintest apparent magnitude that an observer detects at a place, given the brightness of the sky and the extinction. | magnitude limite | [Crumey, 2014][crumey-2014] |
| atmospheric refraction | Bending of light through an atmosphere, which raises the apparent altitude of a star above its true altitude. | réfraction atmosphérique | [Bennett, 1982][bennett-1982] |
| colour-matching functions | Three functions of the wavelength that give the CIE XYZ values of a spectrum for the standard observer of 1931. | fonctions colorimétriques | [Wyman, Sloan and Shirley, 2013][cie-fits] |
| hero wavelength | Wavelength drawn for a path from the spectrum that its light source emits, which guides its sampling, with companions spread evenly through the same distribution. | longueur d'onde héros | [Wilkie and others, 2014][hero-wavelength] |
| participating medium | Matter that light crosses and that absorbs, scatters or emits it: an atmosphere, interplanetary dust, a nebula. | milieu participant | [Kutz and others, 2017][spectral-tracking] |
| optical depth | Integral of the coefficient of extinction along a path, which sets how much of the light crosses it. | épaisseur optique | [Kutz and others, 2017][spectral-tracking] |
| spectral tracking | Unbiased drawing of free paths in a medium whose coefficients depend on the wavelength, for several wavelengths at once. | suivi spectral | [Kutz and others, 2017][spectral-tracking] |
| weighted sample | Numerical source that carries the mass of many unresolved members of a population, or of part of a dark halo. | échantillon pondéré | Project |
| scale | Range of sizes and of characteristic durations at which things exist and act, from the molecule to the galaxy. | échelle | [Merriam-Webster][mw-scale], sense of relative size |
| phenomenon | Process that changes entities over time: gravity, metabolism, trade, war. | phénomène | Project |
| law | Regularity of reality that a reference model reproduces. | loi | Project |
| reference model | Most detailed computation of a phenomenon, against which the simulation checks every other computation of it. | modèle de référence | Project |
| validity | Degree to which a reference model represents reality, for the use that Khôra makes of it, within the departures that it states. | validité | [DoD Instruction 5000.61, 2024][dodi-5000-61], validation |
| consistency | Agreement of a coarser level of resolution with the reference model, on the aggregate results of the same case. | cohérence | [Davis and Bigelow, 1998][davis-bigelow], consistency in the aggregate |
| baseline | Scenario or computation kept for comparison only, against which a test checks a result. | témoin | Project |
| resolution | Level of detail at which a computation depicts a phenomenon and its components. | résolution | [Davis and Bigelow, 1998][davis-bigelow] |
| level of resolution | One of the computations of a phenomenon, from the reference model down to a stored state: exact, reduced, aggregate or dormant. | niveau de résolution | Project, after [Davis and Bigelow, 1998][davis-bigelow] |
| relevance | What decides the level of resolution of a phenomenon in a place: observation, living subjects, intended interventions and causal reach. | pertinence | Project |
| deadline | Date at which a representation of a phenomenon stops being valid and the simulation reviews it. | échéance | Project |
| obligation | Work that the simulation owes the universe at a date: a review at a deadline, a scheduled event or an accepted intervention not yet applied. | obligation | Project |
| fact | Statement that is true of the universe at a date, whatever the scale or the role that reads it. | fait | [Jensen and others, 1998][temporal-glossary], valid time of a fact |
| event | Fact that holds at one instant and changes the universe: a merger, an applied impulse, a death. | événement | Project |
| protected fact | Fact that the simulation settles individually and never loses, alters by a change of level of resolution or infers afterwards: a collision, a capture, an escape, an applied intervention, a fact that a player observed. | fait protégé | Project |
| revision | Complete state of a universe, published at a date. | révision | Project |
| commit | Act of recording a set of changes as one block in a history, and the record that it leaves: a new revision of the universe, or a state of the repository that Git records. | validation | Project |
| chronicle | Searchable record of the links among facts, which explains what happened and why. | chronique | Project |
| tidal radius | Radius of the sphere around a body within which the gravity of a pair outweighs the tide of everything else, from the largest eigenvalue of the effective tidal tensor; the Hill radius on a circular orbit around a point mass. | rayon de marée | [Renaud, Gieles and Boily, 2011][renaud-2011] |
| close encounter | Passage of a body through the sphere of three tidal radii around a body of at least its mass. | rencontre proche | Project |
| capture | Passage of a body into a bound orbit within three tidal radii of a body of at least its mass, confirmed after one revolution around it. | capture | [Granvik, Vaubaillon and Jedicke, 2012][granvik-2012] |
| escape | Passage of a bound body out of the sphere of three tidal radii, with a positive energy relative to the body that held it. | échappement | Project |
| checkpoint | Authoritative state from which the universe continues: the seeds and versions that rebuild the generated galaxy, the states that the save keeps and the work due after them. | point de reprise | Project |
| save | Durable record of a checkpoint and of the state of the session needed to resume. | sauvegarde | Project |
| branch | Line of revisions that evolves apart from another line, from a common revision. | branche | Project |

The four levels of resolution have the following names.

| Level | Name | How the simulation computes the phenomenon |
| --- | --- | --- |
| 0 | exact | The reference model, stepped in full, element by element. |
| 1 | reduced | A closed form or a simpler rule known to match level 0. |
| 2 | aggregate | Statistics over a group. |
| 3 | dormant | A stored state, caught up when needed. |

## Taking part in the universe

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| player | Person who plays Khôra. | joueur | Project |
| role | Position from which a player acts, which defines what the player perceives, whose decisions the player makes and which interventions the player can initiate. | rôle | Project, after [role-based access control][rbac-faq] |
| active role | Role that currently shapes the decisions, means, constraints and feedback of a player. | rôle actif | Project |
| role change | Deliberate change of the active role, which replaces the available decisions and keeps the universe. | changement de rôle | Project |
| watcher | Player who observes without a role, free to navigate, inspect and set the pace. | spectateur | Project |
| session | Binding of one player to one universe, from its start to its end or to a reload. | session | Project |
| living subject | Living individual, lineage or collective whose decisions a player can make. | sujet vivant | Project |
| lineage | Line of living things linked by descent. | lignée | Project |
| control | Making decisions for a living subject within the scope of a role. | contrôle | Project |
| mandate | Grant that lets a role control one living subject. | mandat | Project |
| delegation | Handing over of decisions to autonomous living subjects within the authority of a role. | délégation | Project |
| influence | Power of a role to change conditions or to start events whose consequences the universe computes. | influence | Project |
| intervention | Dated act of influence, such as adding mass or imparting an impulse, after which the simulation computes the outcome. | intervention | Project |
| order | Request of a player to act, which a view offers and the player submits: a decision for a living subject or an intervention. | ordre | Project |
| preview | Predicted outcome of an order, tied to the revision that it read, which the player confirms or cancels. | aperçu | Project |
| receipt | Record that states whether an order took effect, at which revision, or why the simulation refused it. | accusé de réception | Project |
| observation | Dated part of a revision that a role may perceive. | observation | Project |
| focus | What a player pays attention to, from a single comet to a whole society. | point d'attention | Project |
| viewpoint | Position, frame and scale from which a player observes. | point de vue | Project |
| map view | View of a universe at one date of its timeline. | vue cartographique | Project |
| instrument view | View of what a receiver detects during an interval of reception, built from the light that reaches it. | vue instrumentale | Project |
| tracking | Observation from a moving frame anchored to an identified body, independent of any permission to intervene. | suivi | Project |
| mechanic | Repeatable interaction that serves different decisions in different roles. | mécanique | Project |

## Counting what a view of a galaxy computes

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| represented body | Body that belongs to the population of the universe. | corps représenté | Project |
| numerical source | Element that contributes to the computation of a field. | source numérique | Project |
| active target | Element that receives a new evaluation at a date. | cible active | Project |
| displayed point | Element that contributes to the image. | point affiché | Project |

## Delivering the work

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| work package | Deliverable piece of Khôra, playable when its last increment meets the definition of done. | lot | Project; Unverified: PMBOK, for the term |
| increment | Part of a work package, playable from end to end, that adds to all the earlier ones. | incrément | [Scrum Guide, 2020][scrum-guide] |
| definition of done | Formal description of the state of an increment when every one of its acceptance lines holds on the same build. | définition de fini | [Scrum Guide, 2020][scrum-guide] |
| milestone | Point of the roadmap at which several increments join into one journey that a player makes from end to end. | jalon | [SEBoK, milestone][sebok-milestone], after PMI: a significant point or event in a project |
| roadmap | Project record that sets the sequence of the increments and the milestones that they reach. | feuille de route | Project |
| backlog | Ranked list of the work to do next, from which one item is active at a time. | backlog | [Scrum Guide, 2020][scrum-guide], product backlog |
| experiment | Measurement that settles an open choice, run once the outcome that decides each way is declared. | essai | [Merriam-Webster, experiment][mw-experiment], sense 1c |
| logbook | Project record of dated entries, each a measurement or a note, kept as written. | journal de bord | Project, after [Schnell, 2015][schnell], laboratory notebook |
| project record | Document that records the project's own work, such as a decision, the roadmap, the backlog or an entry of the logbook. | enregistrement de projet | Project, after [architectural decision records][adr] |

## Verifying the work

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| criterion | Part of a check that names the rules it verifies, its method, its conditions, its observable, its unit, its reference and the condition of its verdict. | critère | Project |
| verdict | Outcome of a check: pass, fail, inconclusive or error. | verdict | [ETSI ES 201 873-1, clause 24.1][etsi-verdicts] |
| verification method | One of inspection, analysis, demonstration and test, by which a check shows that a rule holds. | méthode de vérification | [NASA systems engineering handbook, 5.3][nasa-verification] |
| fixture | Fixed scenario, with its initial state, its settings and its horizon, on which a check runs. | montage | [Meszaros, 2007][meszaros], test fixture |
| metamorphic relation | Relation between the inputs and the outputs of two runs, used where no reference gives the expected output of one run. | relation métamorphique | [Chen and others, 2018][chen] |
| equivalence margin | Largest difference between two candidates that counts as no practical difference, declared before their comparison. | marge d'équivalence | [Lakens, 2017][lakens], equivalence bounds |
| seeded fault | Fault placed on purpose in a copy of the product, to show that a check detects it. | faute semée | [Jia and Harman, 2011][jia-harman], mutation testing |

## The structure of the repository

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| component | Piece of software designated by what it does, which the decision list classifies before it receives a form. | composant | Unverified: ISO/IEC/IEEE 24765:2017 |
| decision list | Ordered list of questions whose first positive answer gives the form of a component. | crible | [Rivest, 1987][rivest] |
| form | One of the six outcomes of the decision list: adapter, configurator, technical library, shared kernel, policy or module. | forme | Project |
| reason to change | Design decision, liable to change, that forces a component to change. | raison de changer | [Parnas, 1972][parnas] |
| orthogonality | Relation between two components that have distinct reasons to change, disjoint writes, separate tests and isolated internal changes. | orthogonalité | [Hunt and Thomas, 2003][hunt-thomas], for the term |
| change coupling | Measure of how often two components change in the same versions. | couplage de changement | [Code Maat][code-maat]; Unverified: D'Ambros, Lanza and Robbes, 2009 |
| module | Component that the decision list keeps as a hexagon, with its reason to change, its data and its rules under its own directory. | module | [Parnas, 1972][parnas] |
| language module | Unit of Rust that scopes names and their visibility (`mod`). | module de langage | Project |
| domain | Part of a module that holds its rules and its state, and depends only on the shared kernel and technical libraries. | domaine | [Evans, 2015][evans-2015] |
| application | Part of a module that realises its driving ports and coordinates its domain and its driven ports. | application | [Cockburn, 2005][cockburn-2005]; [Evans, 2015][evans-2015] |
| port | Conversation with a purpose between an application and the outside, which the application defines as an interface. | port | [Cockburn, 2025][cockburn-2025] |
| driving port | Port through which an actor starts an interaction, and that the application realises. | port pilotant | [Cockburn, 2025][cockburn-2025] |
| driven port | Port through which the application starts an interaction, and that an adapter realises. | port piloté | [Cockburn, 2025][cockburn-2025] |
| driving actor | Entity outside an application that starts an interaction with it. | acteur pilotant | [Cockburn, 2025][cockburn-2025] |
| driven actor | Entity outside an application with which the application starts an interaction. | acteur piloté | [Cockburn, 2025][cockburn-2025] |
| adapter | Package that translates between a port and a technology: it calls a driving port or realises a driven port. | adaptateur | [Cockburn, 2005][cockburn-2005] |
| connector | Driven adapter whose driven actor is another module: it realises a driven port by calling a driving port of that module. | connecteur | Project; Unverified: Shaw and Garlan, 1996, for the term |
| configurator | Executable package that chooses one adapter per port, connects the adapters to the applications and starts the whole. | configurateur | [Cockburn, 2025][cockburn-2025]; [Seemann, 2011][seemann] |
| configuration | Named assembly of applications and adapters that one configurator starts, named after its use. | configuration | Project |
| test double | Realisation of a driven port that replaces a driven actor during a test. | doublure de test | [Fowler, 2006][fowler-test-double], restricted to driven ports |
| test harness | Test environment of a driving port: it connects test doubles to the driven ports, calls the driving port and compares the answers with the expected ones. | harnais de test | Unverified: Comité français des tests logiciels, 2018 |
| shared kernel | Small set of types that several modules share and change only by agreement. | noyau partagé | [Evans, 2015][evans-2015] |
| technical library | Component with no domain rule and no input or output, whose equivalent exists outside the repository. | bibliothèque technique | Project; [Evans, 2015][evans-2015], generic subdomains |
| policy | Interchangeable rule inside a component, offered as several realisations behind one interface. | politique | Unverified: Evans, 2003 |
| subdomain | Part of the problem that the software handles, classed by its value: the core domain, a supporting kind or a generic kind. | sous-domaine | [Evans, 2015][evans-2015] |
| bounded context | Boundary inside which a model and its vocabulary keep one meaning. | contexte délimité | [Evans, 2015][evans-2015] |
| anticorruption layer | Translation that isolates a model from the model of another context. | couche anticorruption | [Evans, 2015][evans-2015] |
| invariant | Statement that holds in every observable state of a component. | invariant | Unverified: Meyer, 1988 |
| dependency | Directed relation between two packages: the manifest of the first declares the second. | dépendance | Project |
| external package | Package that is not a member of the workspace. | package externe | Project, with the terms of the [Cargo glossary][cargo-glossary] |
| rank | Integer that decreases along every allowed dependency: 0 for the shared kernel and the technical libraries, 1 for ports, 2 for adapters, 3 for applications, 4 for configurators. | rang | Project; Unverified: Lakos, 1996, who says level |
| template node | Node of the template tree: a directory, a package or a language module, depending on the granularity. | place | Project |
| family | Set of the packages stored under one directory name of the template. | famille | Project |
| template | Parameterised tree of directories that every module follows. | gabarit | Project |
| granularity | Partition of the template nodes into packages. | grain | [Martin, 1996][martin-1996] |
| architecture test | Fitness function that reads the dependency graph of the workspace and applies the rules of the template to it. | test d'architecture | [Ford, Parsons, Kua and Sadalage, 2022][fitness-function], for fitness function |
| version | Number that identifies a release of a package or the format of a stored record. | version | Project |

## The development environment

| Term | Definition | French | Source |
| --- | --- | --- | --- |
| boundary | Layer that every machine shares: Nix, and devenv at the version that `devenv.yaml` requires. The repository declares everything above it. | frontière | Project |
| host configuration | NixOS configuration of one host: `hosts/<name>/configuration.nix`, declared as the machine `machines.<name>` of devenv in `nix/hosts.nix`. | configuration de l'hôte | [NixOS manual][nixos-manual]; [devenv, machines][devenv-machines] |

## Terms of tools and methods

| Written form | Meaning | Tool |
| --- | --- | --- |
| ECS entity | Identifier to which the entity component system attaches data | Entity component system |
| ECS component | Data that the entity component system attaches to an ECS entity | Entity component system |
| ECS system | Function that the entity component system runs over the ECS components it declares | Entity component system |
| ECS world | Store of the ECS entities, ECS components and resources of an entity component system | [Bevy][bevy-world], for the term |
| C4 container | Application or data store that must run for a software system to work | [C4 model][c4-container] |
| C4 component | Grouping of related functionality behind a well-defined interface, inside a C4 container | [C4 model][c4-component] |
| architecture view, architecture viewpoint | Parts of an architecture description and the conventions that frame them | [ISO/IEC/IEEE 42010:2022][iso-42010] |
| Cargo target | Library, binary, test or benchmark that Cargo builds from a package | [Cargo][cargo-glossary] |
| compilation target | Platform that the compiler builds for, named by a target triple | [Cargo][cargo-glossary] |
| window event | Input or change that the windowing system reports | Windowing system |
| keyboard focus | Element of the interface that receives the input of the keyboard | Windowing system |
| Rust toolchain | Compiler of Rust and its tools, at the version that the repository pins | rustup |

## References

- [Cargo glossary][cargo-glossary]
- [Nix manual, glossary][nix-glossary]
- [nix.dev, glossary][nix-dev-glossary]
- [NixOS manual][nixos-manual]
- [devenv, machines][devenv-machines]
- [Architectural decision records][adr]
- [Diátaxis][diataxis]
- [Cargo, the manifest format][cargo-metadata]
- [Cockburn, 2005, Hexagonal architecture][cockburn-2005]
- [Cockburn, 2025,
  Hexagonal Architecture (Ports & Adapters)][cockburn-2025]
- [Bevy, World][bevy-world]
- [C4 model, component][c4-component]
- [C4 model, container][c4-container]
- [Code Maat][code-maat]
- [Davis and Bigelow, 1998,
  Experiments in Multiresolution Modeling][davis-bigelow]
- [DoD Instruction 5000.61, 2024, modeling and simulation
  verification, validation and accreditation][dodi-5000-61]
- [Evans, 2015, Domain-Driven Design Reference][evans-2015]
- [Ford, Parsons, Kua and Sadalage, 2022,
  Building Evolutionary Architectures,
  fitness functions][fitness-function]
- [Fowler, 2006, Test Double][fowler-test-double]
- [ISO/IEC/IEEE 42010:2022,
  architecture description][iso-42010]
- [Hunt and Thomas, 2003,
  Orthogonality and the DRY principle][hunt-thomas]
- [Jensen and others, 1998,
  Consensus glossary of temporal database concepts][temporal-glossary]
- [Martin, 1996, Granularity][martin-1996]
- [Merriam-Webster, scale][mw-scale]
- [NIST, role-based access control,
  frequently asked questions][rbac-faq]
- [Parnas, 1972, On the criteria to be used
  in decomposing systems into modules][parnas]
- [Rivest, 1987, Learning decision lists][rivest]
- [Schwaber and Sutherland, 2020, The Scrum Guide][scrum-guide]
- [Schnell, 2015, ten simple rules
  for a computational biologist's laboratory notebook][schnell]
- [SEBoK, milestone][sebok-milestone]
- [Merriam-Webster, experiment][mw-experiment]
- [Seemann, 2011, Composition Root][seemann]
- [Bédorf, Gaburov and Portegies Zwart, 2012,
  A sparse octree gravitational N-body code
  that runs entirely on the GPU processor][bedorf-2012]
- [Croci and Giles, 2022, Effects of round-to-nearest
  and stochastic rounding in the numerical solution
  of the heat equation in low precision][croci-giles]
- [Salmon and others, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]
- [Makino and others, 2006, A time-symmetric
  block time-step algorithm for N-body simulations][makino-2006]
- [TPIC, 2026, energy-conserving space plasma simulations
  on GPU supercomputers][tpic]
- [Chen and others, 2018, Metamorphic testing:
  a review of challenges and opportunities][chen]
- [ETSI ES 201 873-1, the core language of the testing
  and test control notation, clause 24.1][etsi-verdicts]
- [Jia and Harman, 2011, An analysis and survey
  of the development of mutation testing][jia-harman]
- [Lakens, 2017, Equivalence tests: a practical primer][lakens]
- [Meszaros, 2007, xUnit Test Patterns][meszaros]
- [NASA systems engineering handbook, 5.3,
  product verification][nasa-verification]
- [IAU 2015 Resolution B3, nominal conversion constants][iau-b3]

[adr]: https://adr.github.io/
[agama-tori]: https://arxiv.org/abs/2512.06512
[bedorf-2012]: https://arxiv.org/abs/1106.1900
[bennett-1982]: https://doi.org/10.1017/S0373463300022037
[bevy-world]: https://docs.rs/bevy_ecs/latest/bevy_ecs/world/index.html
[c4-component]: https://c4model.com/abstractions/component
[c4-container]: https://c4model.com/abstractions/container
[cargo-glossary]: https://doc.rust-lang.org/cargo/appendix/glossary.html
[cargo-metadata]: https://doc.rust-lang.org/cargo/reference/manifest.html
[chen]: https://i.cs.hku.hk/~tse/Papers/2010s/hlmtCSUR.html
[cie-fits]: https://research.nvidia.com/labs/rtr/publication/wyman2013simple/
[cockburn-2005]: https://gist.github.com/timabell/4f6b6d222b7742f4784b3b306a0cfd43
[cockburn-2025]: https://alistaircockburn.com/Talk%202025-11%20Hexagonal.pdf
[code-maat]: https://github.com/adamtornhill/code-maat
[croci-giles]: https://arxiv.org/abs/2010.16225
[crumey-2014]: https://arxiv.org/abs/1405.4209
[davis-bigelow]: https://www.rand.org/pubs/monograph_reports/MR1004.html
[devenv-machines]: https://devenv.sh/machines/
[diataxis]: https://diataxis.fr/
[dodi-5000-61]: https://www.esd.whs.mil/Portals/54/Documents/DD/issuances/dodi/500061p.pdf
[etsi-verdicts]: https://www.etsi.org/deliver/etsi_ES/201800_201899/20187301/04.13.01_60/es_20187301v041301p.pdf
[evans-2015]: https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf
[fitness-function]: https://oreilly.com/library/view/building-evolutionary-architectures/9781492097532/ch02.html
[fowler-test-double]: https://martinfowler.com/bliki/TestDouble.html
[hero-wavelength]: https://cgg.mff.cuni.cz/~wilkie/Website/EGSR_14.html
[hunt-thomas]: https://www.artima.com/articles/orthogonality-and-the-dry-principle
[iau-b3]: https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf
[iso-42010]: https://www.iso.org/standard/74393.html
[jia-harman]: https://web.eecs.umich.edu/~weimerw/2020-481F/readings/mutation-testing.pdf
[lakens]: https://pmc.ncbi.nlm.nih.gov/articles/PMC5502906
[makino-2006]: https://arxiv.org/abs/astro-ph/0604371
[martin-1996]: https://staff.cs.utu.fi/~jounsmed/doos_06/material/Granularity.pdf
[meszaros]: https://www.martinfowler.com/books/meszaros.html
[mw-experiment]: https://www.merriam-webster.com/dictionary/experiment
[mw-scale]: https://www.merriam-webster.com/dictionary/scale
[nasa-verification]: https://www.nasa.gov/seh/5-3-product-verification
[nix-dev-glossary]: https://nix.dev/reference/glossary
[nix-glossary]: https://nix.dev/manual/nix/stable/glossary
[nixos-manual]: https://nixos.org/manual/nixos/stable/
[parnas]: https://www.cse.sc.edu/~mgv/csce590f20/ParnasCriteria.pdf
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[rbac-faq]: https://csrc.nist.gov/projects/role-based-access-control/faqs
[rivest]: https://people.csail.mit.edu/rivest/pubs/Riv87b.pdf
[scrum-guide]: https://www.scrumguides.org/scrum-guide.html
[schnell]: https://pmc.ncbi.nlm.nih.gov/articles/PMC4565690
[sebok-milestone]: https://www.sebokwiki.org/wiki/Milestone_(glossary)
[seemann]: https://blog.ploeh.dk/2011/07/28/CompositionRoot/
[spectral-tracking]: https://disneyanimation.com/publications/spectral-and-decomposition-tracking-for-rendering-heterogeneous-volumes
[temporal-glossary]: https://infolab.usc.edu/csci599/Fall2001/paper/glossary.pdf
[tpic]: https://arxiv.org/abs/2611.09624
[granvik-2012]: https://arxiv.org/abs/1112.3781
[renaud-2011]: https://arxiv.org/abs/1107.5820
