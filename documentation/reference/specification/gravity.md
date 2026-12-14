# Gravity

This page states the reference model of gravity,
its levels of resolution and its tolerances.
The [notation](notation.md) page lists the symbols and constants.

## Reference model

The reference model of gravity is Newton's law of universal gravitation
between point masses.
The acceleration of body i is the sum of the pulls
of every other body j,
where μ_j is the mass parameter of body j
([notation](notation.md)):

```text
d²r_i/dt² = Σ (j ≠ i)  μ_j · (r_j − r_i) / |r_j − r_i|³
```

| Identifier | Rule | Example |
| --- | --- | --- |
| GRAVITY-1 | The reference model of gravity MUST sum the formula above over every pair of distinct bodies, with no smoothing of the force. | Two stars that pass close to each other feel the full pull of each other. |
| GRAVITY-2 | Every computation of gravity MUST evaluate each source at the date of the force, including when different regions advance with different steps. | A planet pulls a moon from where the planet is at that date, not from where it was when its light left. |
| GRAVITY-3 | The simulation MUST carry the mass of each body as its mass parameter; a mass in kilograms MUST appear only in the presentation, as the mass parameter divided by the value of G that the presentation states. | The Sun enters with (GM)☉, exact, so its orbit around the barycentre does not depend on the uncertainty of G; a view writes its mass in kilograms with the uncertainty of G. |
| GRAVITY-4 | A smoothed force MAY apply to a weighted sample of an unresolved population, under a documented law, and MUST NOT apply to a body. | A sample of the dark halo can pass through a star without a singular pull, and a star cannot. |
| GRAVITY-5 | The computation of a group of bodies inside an external field MUST account for the difference of the external acceleration across the group, not only for the acceleration of its centre. | A distant star pulls a planet and its moon almost equally, and the small difference decides whether the moon escapes. |

GRAVITY-2 follows from the way the propagation of gravity works.
In general relativity, terms that depend on velocity
almost exactly cancel the aberration that a delay would produce
([Carlip, 1999][carlip]).
A Newtonian force computed from delayed positions
adds a tangential pull that reality does not have.

GRAVITY-3 follows the recommendation of the
[IAU 2015 Resolution B3][iau-b3]:
a publication that needs an SI mass expresses it as (GM) / G
and states the value of G.
The mass parameter of the Sun is exact by definition,
while G carries a relative standard uncertainty of 2.2 × 10⁻⁵
([notation](notation.md)),
so G appears in no formula of the simulation.
[ADR 0038](../../decisions/0038-carry-the-mass-parameter-and-keep-g-in-the-presentation.md)
places G and both conversions in the domain of the presentation.

## Departures from reality

| Departure | What it leaves out | Source |
| --- | --- | --- |
| Bodies are points | The tidal deformation of a body, the pull of an uneven body, spin | — |
| No relativity | The advance of the perihelion of Mercury beyond Newton's law, 43 arcseconds per century; the bending of light; the dilation of time | [Will, 2014][will] |
| Forces at the date of the force | The propagation of the field and gravitational radiation | [Carlip, 1999][carlip] |

| Identifier | Rule | Example |
| --- | --- | --- |
| GRAVITY-6 | A relativistic model of gravity MUST declare its terms and the observable that it serves, and its first check MUST compare the advance of the periapsis of a weak-field orbit with the Newtonian baseline. | A tight binary that the player inspects shows its orbit turning, by the amount that the model declares. |

## Known cases

| Case | Known result | Tolerance |
| --- | --- | --- |
| Two bodies | A closed ellipse, of period T = 2π √(a³ / (μ₁ + μ₂)) ([Miller, University of Maryland, lecture 6][kepler]) | TOLERANCE-PERIOD |
| The Sun and the Earth alone, 1 au apart | T = 365.256 35 days, from the formula above with (GM)☉ + (GM)⊕ | TOLERANCE-PERIOD |
| Any isolated group of bodies | Total energy, total momentum and total angular momentum stay constant | TOLERANCE-ENERGY, TOLERANCE-MOMENTUM, TOLERANCE-ANGULAR-MOMENTUM |
| Three equal masses on the figure-eight | The three bodies chase each other around one eight-shaped curve, each back at its start after one period ([Chenciner and Montgomery, 2000][figure-eight]) | TOLERANCE-CHOREOGRAPHY |

## Levels of resolution of gravity

| Level | Name | For gravity |
| --- | --- | --- |
| 0 | exact | Every body pulls every other, step by step. |
| 1 | reduced | A body follows the ellipse that its dominant attractor sets. |
| 2 | aggregate | A group of bodies pulls as one mass at its barycentre, or as its multipole moments. |
| 3 | dormant | The simulation stores an orbit as its shape, its orientation and a date, and evaluates it at the date asked. |

| Identifier | Rule | Example |
| --- | --- | --- |
| GRAVITY-7 | For each recipient, unless a test or a conservative bound keeps the error on the pull of a group of bodies below TOLERANCE-AGGREGATE, the simulation MUST NOT replace that group by one mass. | The Earth and the Moon pull a distant comet as one mass, but not a passing spacecraft. |
| GRAVITY-9 | A change in the mass of a body MUST change the orbit of everything that it attracts. | A star that loses mass releases its outer planets into wider orbits. |
| GRAVITY-10 | The reference model of gravity MUST reproduce each known case within the tolerance that the table of known cases assigns to it: TOLERANCE-PERIOD, TOLERANCE-ENERGY, TOLERANCE-MOMENTUM, TOLERANCE-ANGULAR-MOMENTUM or TOLERANCE-CHOREOGRAPHY. | The Earth alone around the Sun comes back after 365.256 35 days, to within about 5 minutes. |
| GRAVITY-11 | Over the same interval, a coarser level or a faster pace MUST agree with the exact level within TOLERANCE-PERIOD, TOLERANCE-ENERGY and TOLERANCE-PHASE. | A century skipped in one second puts the Earth where a century computed hour by hour puts it, to within one degree. |

## Tolerances

| Tolerance | Limit | Applies to |
| --- | --- | --- |
| TOLERANCE-PERIOD | 1 × 10⁻⁵, relative | The period of an orbit, against the period of the two-body formula |
| TOLERANCE-ENERGY | 1 × 10⁻⁵, relative | The total energy of an isolated group of bodies over 100 orbits |
| TOLERANCE-MOMENTUM | 1 × 10⁻¹², relative | The total momentum of an isolated group of bodies |
| TOLERANCE-ANGULAR-MOMENTUM | 1 × 10⁻⁶, relative | The total angular momentum of an isolated group of bodies over 100 orbits |
| TOLERANCE-PHASE | 1 degree after 100 orbits | The position of a body along its orbit, between two computations of the same interval |
| TOLERANCE-CHOREOGRAPHY | 1 × 10⁻⁶ of the size of the group | The return of the figure-eight after one period |
| TOLERANCE-AGGREGATE | 1 × 10⁻⁶, relative | The pull of a group replaced by one mass, for one recipient |

The stored state evaluates the pulls of the exact level in binary64
([numerics](../architecture/numerics.md)),
so the two pulls of a pair round apart, by about 2⁻⁵³.
The simulation removes from every acceleration
their mean weighted by mass parameters,
so the pulls of the group sum to zero within the rounding of binary64,
and its momentum stays within TOLERANCE-MOMENTUM.
The stochastic rounding of the offsets
still moves each position without its velocity,
and that walk moves the angular momentum
by about 3.0 × 10⁻¹⁰ over 100 orbits of `two-body-eccentric`
in the test of CRITERION-GRAVITY-2:
TOLERANCE-ANGULAR-MOMENTUM leaves a margin of about 3 000 over it,
where 1 × 10⁻¹² would fail.

The count of bodies and the total mass parameter have no tolerance:
they stay equal, exactly.
TOLERANCE-POSITION, on the [universe](universe.md) page,
limits the error on any position.

## References

- [Carlip, 1999, Aberration and the speed of gravity][carlip]
- [Chenciner and Montgomery, 2000, A remarkable periodic solution
  of the three-body problem in the case of equal masses][figure-eight]
- [IAU 2015 Resolution B3, nominal conversion constants][iau-b3]
- [Miller, University of Maryland, ASTR 320, lecture 6, the two-body problem][kepler]
- [Will, 2014, The confrontation between general relativity
  and experiment][will]

[carlip]: https://arxiv.org/abs/gr-qc/9909087
[figure-eight]: https://arxiv.org/abs/math.DS/0011268
[iau-b3]: https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf
[kepler]: https://www.astro.umd.edu/~miller/teaching/astr320/lecture06.pdf
[will]: https://arxiv.org/abs/1403.7377
