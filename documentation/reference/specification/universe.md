# Universe

This page states what the universe holds,
where its entities are, how its timeline runs
and how its phenomena reach each other.

## Scales

Khôra distinguishes eight scales.
The sizes and paces below are orders of magnitude.

| Scale | Size | Characteristic duration | What lives there |
| --- | --- | --- | --- |
| Molecule | 10⁻⁹ m | Nanoseconds to seconds | Chemistry, proteins, genes, materials |
| Cell | 10⁻⁶ m to 10⁻⁴ m | Seconds to days | Metabolism, microbes, infection, tissue |
| Organism | 10⁻³ m to 10¹ m | Seconds to days | Anatomy, senses, needs, skills, relationships |
| Settlement | 10² m to 10⁴ m | Hours to years | Buildings, economy, community |
| Region | 10⁵ m to 10⁶ m | Days to centuries | Biomes, rivers, roads, factions |
| Planet | 10⁷ m | Days to millennia | Climate, geology, biosphere, nations |
| Stellar system | 10¹³ m | Years to centuries | Orbits, planets, moons, fleets, trade routes |
| Galaxy | 10²¹ m | 10⁸ years per rotation | Stars, nebulae, the reach of empires |

From the molecule to the galaxy,
the table spans 30 orders of magnitude in size
and about 24 in time.

| Identifier | Rule | Example |
| --- | --- | --- |
| SCALE-1 | The simulation MUST represent every scale of the table in one continuous universe, in which every entity lies inside an entity of the scale above. | From a cell, the player climbs to its organism, its town, its planet, its star and its galaxy without a loading screen. |
| SCALE-2 | The simulation MUST NOT privilege a scale. | No scale is the real play, with the others as scenery. |
| SCALE-3 | A fact MUST have one truth, whatever the scale at which it is read: the small is the inside of the large. | The microbes counted in an organism match the illness that the organism shows. |
| SCALE-4 | Every body MUST belong to a chain of containers that ends at the universe. | A moon belongs to its planetary system, which belongs to its stellar system, which belongs to the universe. |
| SCALE-5 | A container read from the scale above MUST carry a mass and a momentum equal to the sums over its contents. | Seen from the next star, a planetary system weighs what its bodies weigh. |
| SCALE-6 | Every container MUST be usable as the reference of a view, and the simulation MUST NOT treat one container as the fixed reference of all the others. | The view rests on a moon, on a star or on the galaxy, as the player chooses. |

## Positions

A single binary64 number holds 53 significant binary digits
([Rust, `f64`][rust-f64]).
Two consecutive values of one coordinate lie 2 mm apart at 10¹³ m
and 16 m apart at 10 light-years.
One coordinate per axis therefore cannot place a second stellar system
to the metre.

| Identifier | Rule | Example |
| --- | --- | --- |
| POSITION-1 | The simulation MUST store the position and the velocity of a body relative to the reference frame of its container, and the reference frame of a container relative to that of its own container. | The simulation places a moon relative to its planet, the planet relative to its star, the star relative to its galaxy. |
| POSITION-2 | A body that changes container MUST change its position and its velocity at one date, including the motion of both reference frames. | A comet captured by a planet keeps its trajectory across the change. |
| POSITION-3 | A position rounded for display MUST NOT enter a physical computation. | The image of a remote star never serves to rebuild a local orbit. |
| POSITION-4 | A stellar system MUST have the same history wherever it lies in the universe, within the tolerances of its phenomena. | The same stellar system at the origin and 10 light-years away goes through the same events. |
| POSITION-5 | The simulation MUST keep the position of every body within TOLERANCE-POSITION. | A moon of a stellar system 10 light-years away stays placed to the metre. |

| Tolerance | Limit | Applies to |
| --- | --- | --- |
| TOLERANCE-POSITION | 1 m | The position of any body in the reference frame of its container |

## Timeline and dates

| Identifier | Rule | Example |
| --- | --- | --- |
| TIMELINE-1 | The universe MUST have a single timeline, shared by every scale and every role. | The hour of a cell and the century of an empire share one calendar. |
| TIMELINE-2 | Every fact MUST carry a date on that timeline, in the unit that the universe declares. | A collision, an impulse and a death each have one date. |
| TIMELINE-3 | Unless the player pauses the universe, the date MUST advance with no input from the player. | A player who does nothing still sees the date move. |

## Pace

| Identifier | Rule | Example |
| --- | --- | --- |
| PACE-1 | The simulation MUST let the date advance at a pace that suits the characteristic duration of any scale, from the life of a cell to the ages of a galaxy. | The player watches a cell divide, then a galaxy turn, in the same universe. |
| PACE-2 | A faster pace MUST NOT change what happens beyond the tolerances of the phenomena involved. | A century lived day by day and the same century skipped lead to the same universe. |
| PACE-3 | A player MUST be able to pause, to resume and to change the pace at any moment, with or without a role. | The player slows down an encounter, then skips a century. |
| PACE-4 | After any change of pace, every body MUST be at the same date. | No body runs ahead of the others when the pace drops. |
| PACE-5 | If the simulation falls behind the requested pace, the player MUST see the pace achieved and the date of the last committed revision. | A crowded encounter slows the pace, and the view says so. |
| PACE-6 | While the universe is paused, the simulation MUST NOT advance its date, and it MAY compute what an explicit inspection requests. | A paused universe computes the forces on a body that the player inspects, and nothing else. |

The [performance](performance.md) page states the paces
that the qualification machine reaches.

## Interaction

| Identifier | Rule | Example |
| --- | --- | --- |
| INTERACTION-1 | Every phenomenon MUST be able to affect, and to be affected by, any other phenomenon, through the shared state of the universe. | The flare of a star reaches the field of a farmer. |
| INTERACTION-2 | Interactions MUST cross scales upward: many small acts add up to a large fact. | Single purchases move a price. One mutation in one cell becomes an epidemic. |
| INTERACTION-3 | Interactions MUST cross scales downward: a large fact constrains everything under it. | A change of climate or of law changes what every individual under it does. |
| INTERACTION-4 | Interactions MUST follow from general rules about what things are and do, not from a list of pairs. | Fire burns wood because of heat and material, not because of a fire-meets-wood rule. |
| INTERACTION-5 | The same laws MUST govern a process, whoever started it, and living subjects MUST obey the same rules under the control of a player and on their own. | A diverted comet still follows gravity. A guided character still bleeds, tires and eats. |

Two chains of causes show INTERACTION-2 and INTERACTION-3,
one coming down from the large and one coming up from the small:

```text
a passing giant planet bends the orbit of an asteroid   stellar system
  -> impact, dust veil, years without summer            planet
  -> failed harvests, famine                            region
  -> migration, border war                              region
  -> a town emptied of its people                       settlement
  -> a wanderer walks in and wonders what happened      organism
```

```text
one gene changes in one microbe                         molecule
  -> the microbe survives the defences of its host      cell
  -> a dock worker falls ill                            organism
  -> the port is quarantined                            settlement
  -> the trade route closes, prices climb               stellar system
  -> an empire short of grain goes to war               galaxy
```

## Emergence

| Identifier | Rule | Example |
| --- | --- | --- |
| EMERGENCE-1 | Life, societies and histories SHOULD arise from the rules of the universe, not from a hand that places them. | A universe started without life grows its own. |
| EMERGENCE-2 | The universe MUST have a history that runs without the player. | A universe that nobody plays still has births, wars and extinctions. |

## Starting universes

| Identifier | Rule | Example |
| --- | --- | --- |
| START-1 | A player MUST be able to start in an empty universe, in the Solar System, in a cloud of a thousand bodies thrown at random, and in the galaxy of GALAXY-1. | The player builds a stellar system from nothing, or watches the cloud settle into orbits. |

ENTRY-1, on the [roles](roles.md) page,
states the roles in which a player can start.

## References

- [Rust, primitive type `f64`][rust-f64]

[rust-f64]: https://doc.rust-lang.org/core/primitive.f64.html
