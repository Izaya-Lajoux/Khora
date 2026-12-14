---
status: accepted
date: 2026-12-14
---

# Carry the mass parameter and keep G in the presentation

## Context and Problem Statement

The simulation needs the pull of each body,
and that pull depends on the mass of the body
only through the product GM, its mass parameter
([gravity](../reference/specification/gravity.md)).
Astronomy measures the mass parameter better than the mass:
the IAU 2015 Resolution B3 fixes exact nominal values
of (GM)☉ and (GM)⊕ ([IAU 2015 Resolution B3][iau-b3]),
while G carries a relative standard uncertainty of 2.2 × 10⁻⁵
([CODATA 2022][codata-g]).
A mass in kilograms inside the dynamics
would carry that uncertainty into every orbit.
In which quantity do the simulation and the role carry a mass,
and which package holds G?

## Decision Drivers

- Orbits as exact as the astronomical values that set them.
- One owner for each constant, with no copy in another package.
- The dependency rules of the
  [template](../reference/architecture/template.md),
  which the architecture test checks.
- A mass that a player reads and enters in kilograms.
- The binary32 column of masses of
  [ADR 0030](0030-represent-positions-as-cell-keys-and-single-precision-offsets.md),
  over the range of masses that Khôra holds.

## Considered Options

1. Masses in kilograms, with G in the simulation:
   the domain of the simulation multiplies each mass by G
2. The mass parameter, with G in the connectors:
   the connectors between the role and the simulation convert
3. The mass parameter, with G in an adapter of its own:
   a driven port converts, behind an adapter that holds G
4. The mass parameter, with G in the domain of the presentation:
   the simulation and the role carry μ,
   and the presentation holds G and both conversions
5. Natural units with G = 1

## Decision Outcome

Chosen option: "The mass parameter,
with G in the domain of the presentation",
because the dynamics then uses the exact values that astronomy gives,
G lives in one package,
and that package already turns what the simulation computes
into what a player reads.

The modules `simulation` and `role` carry the mass of each body
as its mass parameter μ, in m³ s⁻², and no other mass.
G appears in no formula of the simulation.
The domain of the presentation owns G and both conversions.
It writes a mass in kilograms, μ / G, with the uncertainty of G,
as it writes the dates and the paces of a view.
Its drafts of orders ([modules](../reference/architecture/modules.md))
turn a mass entered in kilograms into μ,
so an order leaves in mass parameters.
One package converts in both directions:
no adapter and no connector holds a copy of G.
Bodies that astronomy measures, such as the Sun and the Earth,
enter by their nominal mass parameter and their nominal radius
([IAU 2015 Resolution B3][iau-b3]), without G.
The simulation and the role cannot reach
the domain of the presentation
(DEPENDENCY-2, DEPENDENCY-3, DEPENDENCY-4 and DEPENDENCY-9
of the [template](../reference/architecture/template.md)),
and the architecture test checks it.

A body takes its radius at its creation:
the presentation computes it from the mass in kilograms
and the density in kg m⁻³, with G,
or the body takes its nominal radius.
In a merger, the domain of the simulation
adds the two mass parameters and the two volumes
([collision](../reference/specification/collision.md),
COLLISION-2 and COLLISION-5).
G never enters the domain of the simulation.

A mass parameter is either zero, for a body that pulls nothing,
or a normal binary32 number greater than zero.
The binary32 column of ADR 0030 spans the masses of Khôra
from the hydrogen atom, 1.673 5 × 10⁻²⁷ kg
([NIST, hydrogen][nist-hydrogen]),
whose μ of about 1.117 × 10⁻³⁷ m³ s⁻²
is about 9.5 times the smallest normal binary32 number,
1.175 × 10⁻³⁸ ([Rust, `f32`][rust-f32]),
up to about 5.1 × 10⁴⁸ kg,
the largest binary32 number, 3.403 × 10³⁸, divided by G.
The electron, 9.109 × 10⁻³¹ kg ([CODATA 2022][codata-wall]),
would have a subnormal μ of about 6.08 × 10⁻⁴¹ m³ s⁻².

The energy, the momentum and the angular momentum
weighted by mass parameters are G times their counterparts
in the International System
([notation](../reference/specification/notation.md)).
The criteria compare them relatively, so G cancels.
COLLISION-7 and INTERVENTION-5 record them in these units,
and a value in joules is a matter for the presentation.

### Consequences

- Good, because the period of `sun-earth` follows
  from the exact (GM)☉ + (GM)⊕,
  where the uncertainty of G would move it by 1.1 × 10⁻⁵,
  beyond TOLERANCE-PERIOD
  ([gravity](../reference/specification/gravity.md)).
- Good, because the pull of each pair takes μ_j directly,
  with no product by G.
- Good, because a new value of G changes one constant
  and what the player reads, never an orbit.
- Good, because the conversion joins the package
  that already writes the dates and the paces of a view,
  with the same reason to change.
- Bad, because a mass in kilograms, a density
  or an energy in joules passes through the presentation:
  a test or a tool that reads the simulation
  reads mass parameters.
- Bad, because the normal binary32 numbers reach down
  to about a tenth of the mass of the hydrogen atom only:
  an electron would have a subnormal mass parameter.
- Bad, because a sum of binary32 mass parameters rounds,
  so the exact sum of COLLISION-5 still depends
  on how the simulation holds μ
  ([backlog](../backlog.md), BACKLOG-51).

### Confirmation

CRITERION-GRAVITY-8
([test strategy](../reference/test-strategy/gravity-and-collision.md))
inspects the graph of the workspace:
no package of `simulation` or `role` depends
on the domain of the presentation,
and a seeded dependency of the simulation on the presentation
makes the architecture test, and so `check`, fail.
A unit test of the domain of the presentation
shows the period that a mass in kilograms inside the simulation
would move beyond TOLERANCE-PERIOD.

## Pros and Cons of the Options

### Masses in kilograms, with G in the simulation

- Good, because every module reads a mass
  in the unit of the International System.
- Bad, because the uncertainty of G, 2.2 × 10⁻⁵,
  enters every orbit: the period of `sun-earth` moves
  by 1.1 × 10⁻⁵, beyond TOLERANCE-PERIOD.
- Bad, because an exact nominal mass parameter
  enters only divided by G, which adds a rounding.

### The mass parameter, with G in the connectors

- Good, because the dynamics uses the exact mass parameters.
- Good, because a connector is the anticorruption layer
  that translates between two models
  ([Evans, 2015][evans-2015]).
- Bad, because the connector that carries orders
  and the connector that carries observations
  each hold a copy of G, which can drift apart.
- Bad, because the role then keeps its orders and its saves
  in kilograms, and each passage through G
  rounds the mass parameter again.

### The mass parameter, with G in an adapter of its own

- Good, because one adapter holds G.
- Bad, because a constant and two divisions
  take a port, an adapter and a test double,
  while an adapter answers a technology,
  the first question of the
  [template](../reference/architecture/template.md),
  and G is no technology.
- Bad, because the simulation or the role then calls that port,
  so a mass in kilograms can still enter them.

### Natural units with G = 1

- Good, because G and its uncertainty disappear from every formula.
- Neutral, because with the metre and the second kept,
  G = 1 makes the unit of mass 1/G kg,
  and the mass in that unit is the mass parameter:
  the chosen option.
- Bad, because a unit of mass such as the solar mass
  then sets a unit of length or of time
  that is no power of two of the metre or the second,
  so each conversion to the cells of ADR 0030
  or to the dates of the shared kernel adds a rounding.

## More Information

Revisit if the molecular scale enters a work package,
where the mass parameter of an electron is subnormal,
or if an aggregate of cosmological mass
beyond about 5 × 10⁴⁸ kg enters one.

- [CODATA 2022, Newtonian constant of gravitation][codata-g]
- [CODATA 2022, values of the fundamental constants][codata-wall]
- [Evans, 2015, Domain-Driven Design Reference,
  anticorruption layer][evans-2015]
- [IAU 2015 Resolution B3, nominal conversion constants][iau-b3]
- [NIST, atomic weights and isotopic compositions,
  hydrogen][nist-hydrogen]
- [Rust, the primitive type `f32`][rust-f32]

[codata-g]: https://physics.nist.gov/cgi-bin/cuu/Value?bg
[codata-wall]: https://physics.nist.gov/cuu/pdf/wall_2022.pdf
[evans-2015]: https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf
[iau-b3]: https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf
[nist-hydrogen]: https://physics.nist.gov/cgi-bin/Compositions/stand_alone.pl?ele=H
[rust-f32]: https://doc.rust-lang.org/std/primitive.f32.html
