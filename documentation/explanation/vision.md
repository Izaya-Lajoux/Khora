# Vision

Khôra is one universe that a player lives in through several roles.
Each role is complete on its own,
with its own decisions, constraints and consequences.
Roles can borrow mechanics from each other and still stay distinct.
Whichever role reads it, the universe keeps one history.

## The promise

A river runs dry.
In the god role, the player watches the fields turn brown,
works out where rain would help and changes the weather.
The villagers decide what to plant and who eats first.

The player stays with them,
learns their seasons and follows the grain stores.
Much of this resembles a colony simulation,
yet the next decision is still where to bring rain.
The villagers can surprise the player.

In the colony role, the same fields are wet.
The player now decides who repairs the canal
and how much grain to hold back.
Over the years, the villagers may reshape the whole valley,
and every diversion of the river costs work, materials and time.
Both roles can change the course of the river,
through different decisions.

| What changes | What it means in the valley |
| --- | --- |
| Focus | The player spends more time on one village. |
| Viewpoint | The view moves from the watershed to a single field. |
| Mechanic | The harvest forecast tells the player when to intervene. |
| Active role | The player takes over the decisions of the colony. |
| Universe | Nothing: the rain that fell, the grain that grew and the work already done stay part of one history. |

The simulation computes phenomena from the molecule to the galaxy.
It spends detail where it matters and summarises elsewhere.
Causes travel in both directions across scales.

The active role decides what the player perceives,
which decisions the player makes
and how their consequences reach the player.
A mechanic takes its meaning from the active role.
The simulation decides what follows.

Khôra brings together scales that coexist,
consequences that cross them and roles that are complete on their own.
An orbit settles, a cell keeps another cell alive inside it,
a town grows where nobody planned one,
a harvest fails and a war begins.
The history emerges from play.

From across a galaxy, a spiral arm looks like a band of light.
The player flies towards a bright star on its edge,
and the band resolves into the neighbours of that star.
A stellar system that the player changes there
is the same system after the galaxy turns.
The collective motion of the stars gives the galaxy its shape,
while encounters can bring any stellar system into detail.

## The universe goes on without the player

What the player did stays true,
even when the player comes back to it from another role.
One loop runs through every role:

```text
perceive -> understand -> act -> the universe answers -> perceive again
```

| Span | The loop is about | Examples |
| --- | --- | --- |
| Minutes | One act and its direct answer | Eat a smaller cell, win a fight, place a wall. |
| Hours | A project | An anatomy, a journey, a harvest, a war. |
| The life of a universe | A role change, and meeting one's own consequences at another scale | Walk as a stranger through the empire the player once ran. |

Two things carry over in a role change:

- **Facts.** What was done stays done.
  A player who brought the rain can later walk through the flooded fields.
- **Understanding.** The player keeps what they learned about the universe.
  The living subject that the player now controls
  still has their own senses, knowledge and means to act.

A player can guide living subjects, one at a time or together.
A player can influence a process by changing its conditions.
A player can also follow anything they can observe.
Beside a comet, the player sees a planet approach,
while the comet keeps falling under gravity.

## Ambitions

The rules of the [specification](../reference/specification/README.md)
serve these ambitions.

| Identifier | Ambition | What it means |
| --- | --- | --- |
| AMBITION-1 | One universe | Every role shares one evolving universe, one timeline and one save. |
| AMBITION-2 | A faithful universe | The simulation reproduces reality (matter, life, societies) by exact computation or by heuristics. Nothing is scenery. |
| AMBITION-3 | Exactness where it matters | Exactness is a resource. The simulation spends it where it counts and summarises elsewhere, without changing the facts. |
| AMBITION-4 | Everything interacts with everything | No phenomenon is isolated. A cause at one end of the universe can reach the other end. |
| AMBITION-5 | Every scale, none privileged | From the infinitely small to the infinitely large: molecule, cell, organism, settlement, region, planet, stellar system, galaxy. Each scale exists only in relation to the others. |
| AMBITION-6 | Distinct roles | Evolution, role-playing, colony management, grand strategy and god games borrow from each other. Each role keeps its own decisions, constraints and consequences. |
| AMBITION-7 | Possibilities nobody planned | Unusual and enjoyable situations come from interactions, not from authored content. |
| AMBITION-8 | A relationship the player chooses | The player sets the goal, chooses how to pursue it and can change that choice while the universe continues. |

## Five roles, five genres

Each of the first five roles takes a genre as its point of departure.

| Role | Relationship to the universe | Genre | Point of departure | What Khôra adds |
| --- | --- | --- | --- | --- |
| Lineage | A line of living things, from one cell upward | Evolution game | [Spore][spore]: a species evolves from a single cell to space, through five stages | Scales that coexist instead of following each other, a complete role at each scale, and both directions |
| Wanderer | One person or a small band | Open-world sandbox role-playing | [Kenshi][kenshi]: a squad-based role-playing sandbox without a linear story | The same freedom, from a continent up to a galaxy |
| Colony | A community and the people who sustain it | Colony simulation | [RimWorld][rimworld]: a colony simulation driven by a storyteller | Events that come from the universe around the colony |
| Civilisation | A people acting through its institutions | Grand strategy | [Stellaris][stellaris]: grand strategy across a galaxy | Planets and populations that are the very ones a wanderer walks among |
| God | Influence over phenomena across the universe | God game | [Populous][populous]: a god reshapes the land and the fates of its inhabitants | A universe that keeps its own laws under the hand of the god |

More roles can join them.
A new role earns its place through decisions that no other role offers.

## What Khôra does not do

- **No imposed goal.**
  Khôra imposes no main quest and no victory condition.
  A player may also take no role and watch.
- **No scenery.**
  Nothing exists only for the player to look at.
- **No privileged scale.**
  No scale is the real play with the others as backdrop.
- **No scripted outcome.**
  Things interact through general rules about what they are and do,
  not through a list of pairs or authored events.
- **No power from position.**
  Following a body, changing scale or spending time on a task
  grants no authority.
- **No control of the nonliving.**
  A player controls living subjects only.
  A player observes, uses or affects a comet or a ship,
  but never controls it.
- **No end of the universe.**
  The loss of a living subject or of a role
  ends neither the universe nor the session.

The [specification](../reference/specification/README.md)
states each of these as a rule.

## Where Khôra starts

Khôra starts with gravity, for four reasons:

- **It spans the scales.**
  One law holds from a moon to a galaxy,
  so scale and time come under test from the start.
- **Its law and some exact solutions are known.**
  Kepler's laws and known orbits check the reference model.
- **Each level of resolution has a known form.**
  Step-by-step integration, the Kepler ellipse,
  one mass at the barycentre and stored orbital elements.
- **It writes histories that nobody authors.**
  Captures, slingshots, collisions, escapes,
  and an orbit that settles by itself.

The first journey goes from the whole galaxy to one stellar system.
From the whole disc, the player picks out a star
at the edge of a spiral arm.
On the way to it, its neighbours appear,
then the planets of its stellar system.
A satellite galaxy deforms the arm,
while a passing star disturbs a local orbit.
The player observes both, intervenes where the active role allows,
saves, and finds the consequences at a later date.

## The name

In Greek, χώρα names the space in which a thing is,
in the [dictionary of Liddell and Scott][lsj].
In the [*Timaeus* of Plato, 48e–53c][timaeus], *khôra* is the receptacle
of everything that comes to be.

## References

- [Liddell and Scott, Middle Liddell, χώρα][lsj]
- [Plato, *Timaeus*, 48e–53c][timaeus]
- [Kenshi, store page][kenshi]
- [Populous, store page][populous]
- [RimWorld, store page][rimworld]
- [Spore, store page][spore]
- [Stellaris, store page][stellaris]

[kenshi]: https://store.steampowered.com/app/233860/Kenshi
[lsj]: https://atlas.perseus.tufts.edu/dictionaries/entry/urn:cite2:scaife-viewer:dictionary-entries.atlas_v1:middle-liddell.perseus-eng2-n36128
[populous]: https://www.gog.com/en/game/populous
[rimworld]: https://store.steampowered.com/app/294100/RimWorld/
[spore]: https://store.steampowered.com/app/17390/SPORE/
[stellaris]: https://store.steampowered.com/app/281990/stellaris
[timaeus]: https://www.ellopos.net/elpenor/physis/plato-timaeus/space.asp
