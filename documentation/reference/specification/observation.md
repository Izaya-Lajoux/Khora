# Observation

This page states what a player perceives, from where,
at which date, and how a player learns why something happened.
The [roles](roles.md) page states what a player may do.

## Viewpoint

| Identifier | Rule | Example |
| --- | --- | --- |
| VIEWPOINT-1 | A change of focus, of viewpoint, of scale or of the time spent on a task MUST NOT by itself change the active role or grant a power. | Following a river to a village gives no authority over its inhabitants. |
| VIEWPOINT-2 | The focus, the viewpoint, the target of an intervention and the living subject under control MUST be independent of each other. | The comet stays the focus while the god aims an impulse at another body. |
| VIEWPOINT-3 | The view MUST move between scales without a cut. | The view slides from the surface of a moon to a neighbouring star. |

## Tracking

| Identifier | Rule | Example |
| --- | --- | --- |
| TRACKING-1 | A player MUST be able to follow any observed body from its moving reference frame and to return to a free view, with or without a role. | The player rides beside a comet and sees the planet approach. |
| TRACKING-2 | Tracking MUST use existing observations and changes of reference frame, and MUST NOT add a force or a controller. | The comet falls the same way whether or not the player follows it. |
| TRACKING-3 | When a tracked body ceases to exist, the view MUST show the event, release the focus into a free view at the place of the event, and keep the active role or the absence of role. | The comet merges into the planet, and the view stays at the impact. |

## Views and dates

| Identifier | Rule | Example |
| --- | --- | --- |
| OBSERVATION-1 | Every view MUST state the date of the data that it shows. | A view that lags behind the simulation says how old it is. |
| OBSERVATION-2 | Every observation MUST state where, when and how its receiver obtained it. | The flare of a star reads as seen from an observatory, during an exposure, through a telescope. |
| OBSERVATION-3 | The map view MUST show the universe at one stated date, and MUST state how it places each entity at that date. | The map shows where a star is at its date, not where its light comes from. |
| OBSERVATION-4 | A role MUST perceive only what its observations deliver, and MUST record the date at which it acquired each piece of knowledge. | A colony learns of a flare five years after it happened, and a god with the map sees it at its date. |

An exposure, a message and an authorisation
can each have a different date.

| Identifier | Rule | Example |
| --- | --- | --- |
| OBSERVATION-7 | For any selected body, the view MUST be able to show its trail and its predicted path. | The player compares where a comet went and where it is going before nudging it. |
| OBSERVATION-8 | The view MUST NOT interpolate the motion of a body across an event that changes that body. | A comet does not glide on through the planet that it merged into. |

## Instrument view

Khôra MAY offer an instrument view.
In flat space, in vacuum and for direct light,
light emitted by a source E at date t_e
reaches an observer O at date t_r when

```text
|x_O(t_r) − x_E(t_e)| = c · (t_r − t_e),   t_e ≤ t_r
```

The emission date solves this equation,
as in the reception case of the light-time correction
of [SPICE][spice].

| Identifier | Rule | Example |
| --- | --- | --- |
| OBSERVATION-5 | If Khôra offers an instrument view, that view MUST state its receiver, its interval of reception, its reference frame and its band, and MUST show for each source the light emitted at the date that solves the equation above. | A distant spiral arm appears at an earlier stage than on the map. |
| OBSERVATION-6 | In an instrument view, a change of the field of view MUST NOT change the light received. | Zooming at a fixed site keeps the same pulse of light, and flying through the disc can show another. |

## Legibility

| Identifier | Rule | Example |
| --- | --- | --- |
| LEGIBILITY-1 | For any event that the player observes, the player MUST be able to obtain its causes. | The player asks why the town is empty and follows the chain back to the asteroid. |
| LEGIBILITY-2 | The cause shown MUST be the cause that the simulation computed. | The chronicle never makes up a plausible reason after the fact. |
| LEGIBILITY-3 | For any body, the player MUST be able to see what pulls it, ranked by strength. | A moon shows the pull of its planet first, then that of its star. |
| LEGIBILITY-4 | The universe SHOULD keep a chronicle of what existed and what happened, readable by the player. | The player reads the life of any person, town or war after the fact. |
| LEGIBILITY-5 | The chronicle MUST include what happened while the player was elsewhere, at the level of resolution at which the simulation computed it. | A capture that happened out of view appears, with its date and its bodies. |
| LEGIBILITY-6 | The chronicle MUST distinguish a computed event, a prediction and an accepted order. | A preview of a collision never reads as a collision. |
| LEGIBILITY-7 | If the outcome of a marginal passage stays uncertain, the simulation MUST refine it before the commit, or show the uncertainty to the player who inspects it. | A grazing encounter reads as uncertain until the computation settles it. |
| LEGIBILITY-8 | An inspection of a region MUST show its level of resolution, how it contributes to its surroundings and the deadline at which its representation expires. | A dormant stellar system shows that it wakes in forty years. |
| LEGIBILITY-9 | Whatever else the chronicle holds, it MUST record every capture, escape, collision and close encounter, each with its date and its bodies, and an entry that waits for its confirmation MUST read as provisional. | The player finds the night when a planet captured a comet. |

## Capture, escape and close encounter

The chronicle classifies the passage of a body B
near a body P of at least its mass, the reference body of the pair,
for every pair that the simulation computes body by body.
The tidal radius r_t of the pair bounds the region
where the gravity of the pair outweighs the tide of everything else.
It follows from λ, the largest eigenvalue
of the effective tidal tensor of everything else at P
([Renaud, Gieles and Boily, 2011][renaud-2011]);
on a circular orbit of radius a around a point mass M
of mass parameter μ_M, it is the Hill radius.
The specific energy ε of B relative to P
tells whether the pair is bound.
μ_P and μ_B are the mass parameters of P and B
([notation](notation.md)).

```text
r_t = ((μ_P + μ_B) / λ)^(1/3)
r_t = a ((μ_P + μ_B) / (3 μ_M))^(1/3)    circular orbit around a point mass
ε   = |v_B − v_P|² / 2 − (μ_P + μ_B) / |r_B − r_P|
```

Where λ is zero or negative, no tide pulls the pair apart:
r_t has no finite value, and ε alone decides.

| Entry | Provisional from | Confirmed when | Lapses when | Source |
| --- | --- | --- | --- | --- |
| Close encounter | B enters the sphere of radius 3 r_t around P | B leaves the sphere; the entry keeps the least separation and its date | B touches P: the entry becomes a collision (COLLISION-3) | Project, on the sphere of capture |
| Capture | ε turns negative while B lies within 3 r_t of P | B completes one revolution around P, in the frame that turns with the line from P to the body that P orbits, with ε negative throughout | ε turns positive, or B leaves the sphere, first | [Granvik, Vaubaillon and Jedicke, 2012][granvik-2012] |
| Escape | ε turns positive while B, bound to P, lies within 3 r_t of P | B leaves the sphere with ε still positive | ε turns negative first | Project, as the mirror of a capture |

The date of each crossing, of the sphere, of ε = 0
or of the end of the revolution,
lies between the two steps that enclose it,
bracketed as a contact is (COLLISION-3).
A crossing is marginal when the bracket of its quantity,
widened by the error bound of the computation of the pair,
contains the threshold, and LEGIBILITY-7 then applies.
An entry that lapses stays in the chronicle, marked as lapsed.

| Pair | r_t | 3 r_t |
| --- | --- | --- |
| A comet near the Earth, on its orbit around the Sun | 0.0100 au, 1.50 × 10⁶ km | 0.0300 au |
| A comet near a star of one solar mass on a circular orbit at 8.2 kpc, at the circular speed of [Eilers and others, 2019][eilers-2019] | 1.4 pc | 4.1 pc |

## References

- [Eilers and others, 2019, circular velocity curve][eilers-2019]
- [Granvik, Vaubaillon and Jedicke, 2012, natural Earth satellites][granvik-2012]
- [NAIF, SPICE, `spkezp_c`, light-time correction][spice]
- [Renaud, Gieles and Boily, 2011, arbitrary tidal fields][renaud-2011]

[eilers-2019]: https://arxiv.org/abs/1810.09466
[granvik-2012]: https://arxiv.org/abs/1112.3781
[renaud-2011]: https://arxiv.org/abs/1107.5820
[spice]: https://soho.nascom.nasa.gov/solarsoft/packages/sunspice/icy/doc/html/cspice/spkezp_c.html
