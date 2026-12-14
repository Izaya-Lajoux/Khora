# Gravity and collision

This page states the criteria for the rules of the
[gravity](../specification/gravity.md)
and [collision](../specification/collision.md) pages.
The [fixtures](fixtures.md) page defines every fixture that they name.
Every criterion of gravity runs at the exact level,
on the state as ROUNDING-1 stores it,
with its pulls evaluated and summed in binary64,
and against the reference in binary64 where ROUNDING-4 asks for one
([numerics](../architecture/numerics.md)),
unless its conditions say otherwise.

## Known cases

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-GRAVITY-1 | GRAVITY-10 | Test | `sun-earth` | Period, measured between successive passages at the same angle | Relative to the period of the two-body formula | 365.256 35 days, from the two-body formula | Within TOLERANCE-PERIOD |
| CRITERION-GRAVITY-2 | GRAVITY-10 | Test | `two-body-eccentric` | Period between successive passages at periapsis; largest deviation of the total energy; largest total momentum and largest change of total angular momentum | Period relative to the formula; energy relative to the initial energy; momentum relative to the initial sum of μ\|v\|; angular momentum relative to the initial sum of μ\|r × v\| | The two-body formula; the initial values | Period within TOLERANCE-PERIOD; energy within TOLERANCE-ENERGY; momentum within TOLERANCE-MOMENTUM; angular momentum within TOLERANCE-ANGULAR-MOMENTUM |
| CRITERION-GRAVITY-3 | GRAVITY-10 | Test | `figure-eight`, one period | Largest distance between the position of a body after one period and its starting position | Relative to the size of the group | The starting positions | Within TOLERANCE-CHOREOGRAPHY |
| CRITERION-GRAVITY-4 | GRAVITY-10 | Test | `solar-system`, a century | Largest deviation of the total energy and of both momenta; planets still bound to the Sun at the end | Relative, as in CRITERION-GRAVITY-2; count of planets | The initial values; eight planets | Energy within TOLERANCE-ENERGY; momentum within TOLERANCE-MOMENTUM; angular momentum within TOLERANCE-ANGULAR-MOMENTUM; eight planets |
| CRITERION-GRAVITY-5 | GRAVITY-10 | Test | `pair-by-hand`, at 1 024 steps per orbit; for the order, also at 512, and a seeded fault of first order | Position of B after a quarter period; largest relative deviation of the energy; angle swept after 100 orbits; ratio of the errors of the position of B after a quarter period at 512 and at 1 024 steps per orbit | Distance relative to the radius; energy relative to ⅛; degrees; ratio | The analytic values of the fixture: (0, ½), −⅛ and 100 turns; 4 for a scheme of second order | Energy within TOLERANCE-ENERGY; angle within TOLERANCE-PHASE of 100 turns; ratio between 3.6 and 4.4, and between 1.8 and 2.2 for the seeded fault |

## The reference model

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-GRAVITY-6 | GRAVITY-1, GRAVITY-4, COLLISION-11 | Inspection and test | The code of the reference model; two weighted samples of `spherical-baseline` sent through each other | Smoothing applied to a pair of bodies; laws of smoothing without a document; collisions recorded between samples | Count of pairs, laws and collisions | GRAVITY-1 and GRAVITY-4 | Zero for each |
| CRITERION-GRAVITY-7 | GRAVITY-2 | Test | A planet and its moon on different step levels, the dates of the sources instrumented | Difference between the date of each source used in a force and the date of that force | Date unit | The date of the force | Zero for every force |
| CRITERION-GRAVITY-8 | GRAVITY-3, ADR 0038 | Inspection and test | (a) The graph of the workspace, and a copy seeded with a dependency of a package of `simulation` on the domain of the presentation; (b) a unit test of the domain of the presentation: the masses of the Sun and of the Earth in kilograms turned into mass parameters with the value of G of the notation page, then with G raised by its relative standard uncertainty, 2.2 × 10⁻⁵ | (a) Dependencies of a package of `simulation` or `role` on the domain of the presentation, the package that holds G; (b) difference between the two sums of mass parameters, and between the two periods of `sun-earth` that the two-body formula gives from them | (a) Count of dependencies; (b) relative to the first conversion | (a) The dependency rules of the template; (b) the first conversion | (a) Zero on the repository, and the seeded fault makes the architecture test fail; (b) 2.2 × 10⁻⁵ between the mass parameters and 1.1 × 10⁻⁵ between the periods, beyond TOLERANCE-PERIOD, which a mass in kilograms inside the simulation would break |
| CRITERION-GRAVITY-9 | GRAVITY-5 | Test | `earth-moon` inside the field of the Sun over one year; as a seeded fault, the same group given only the acceleration of its barycentre | Position of the Moon relative to the Earth | Degrees along the orbit of the Moon | The three bodies at the exact level | Within TOLERANCE-PHASE; the seeded fault fails |
| CRITERION-GRAVITY-10 | GRAVITY-6 | Test | A relativistic model, once it exists, on a test mass orbiting a fixed mass in a weak field | Advance of the periapsis per orbit | Radians per orbit | The advance that the model declares, and zero for the Newtonian baseline | Within the tolerance that the model declares; the baseline within its own numerical error |

## Levels and changes

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-GRAVITY-11 | GRAVITY-7 | Test | `earth-moon`, recipients at 1 au and at 100 and 200 separations, every orientation | Largest error of the pull of the pair replaced by one mass at its barycentre; whether the simulation replaces the pair | Relative to the exact pull of the two bodies | The sum of the two pulls | Replaced only where the error is within TOLERANCE-AGGREGATE; never at 100 separations |
| CRITERION-GRAVITY-12 | GRAVITY-9 | Test | `sun-earth`, the mass of the Sun changed by a dated event; the planet of a merger of `capture` | Period of the planet after the change | Relative to the formula | The two-body formula with the new mass parameters | Within TOLERANCE-PERIOD |
| CRITERION-GRAVITY-13 | GRAVITY-11, PACE-2 | Test | `solar-system`, a century at the slowest pace and at the fastest pace; the same century at the exact level and with reduced or dormant levels allowed | Periods, total energy and position of each body along its orbit at the end | Periods and energy relative; degrees | The exact level at the slowest pace | Periods within TOLERANCE-PERIOD; energy within TOLERANCE-ENERGY; positions within TOLERANCE-PHASE |

## Collision

| Criterion | Verifies | Method | Conditions | Observable | Unit | Reference | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CRITERION-GRAVITY-14 | COLLISION-1, COLLISION-4, COLLISION-5, COLLISION-6, COLLISION-7, COLLISION-9 | Test | Two bodies that touch, of unequal and then of equal masses | Mass parameter, position and momentum of the merged body; recorded energy lost and angular momentum of the relative motion; surviving identity | m³ s⁻²; m; momentum relative to the sum of μ\|v\|; m⁵ s⁻⁴ and m⁵ s⁻³; count of wrong identities | The two bodies at the date of contact | Mass parameter equal to the sum exactly; position at the barycentre within TOLERANCE-POSITION; momentum within TOLERANCE-MOMENTUM; both quantities recorded; the more massive identity kept, or the identity that the model declares |
| CRITERION-GRAVITY-15 | COLLISION-2 | Test | Bodies of the same mass and of different densities, created through the presentation; a body created with its nominal radius; two bodies that merge | Radius | m | The radius of a sphere of that mass and density; the nominal radius; the radius of a sphere of the two volumes | Equal within the rounding of its computation |
| CRITERION-GRAVITY-16 | COLLISION-3 | Test | `capture`: a crossing between two steps, a tangent approach, and a passage at both ends of a step outside the zone of contact | Participants, sequence, outcome and bracket of the date of contact | Count of cases that differ; date unit | The same cases with the step refined until the outcome no longer changes | Zero cases that differ, apart from marginal cases, which LEGIBILITY-7 marks as uncertain |
| CRITERION-GRAVITY-17 | COLLISION-8 | Test | Two comets heading for one planet within one interval | Mergers that happen out of the sequence of the reference | Count of mergers | The refined reference of CRITERION-GRAVITY-16 | Zero |
| CRITERION-GRAVITY-18 | COLLISION-10 | Test | The retired identity of a comet after its merger | Event and successor that a search for the retired identity returns | Count of failed searches | The recorded merger | Zero |
| CRITERION-GRAVITY-19 | INTERACTION-1, COLLISION-1 | Inspection and test | The change that adds collision to the repository; then every criterion from CRITERION-GRAVITY-1 to CRITERION-GRAVITY-13 with collision present and absent | Files of gravity that the change modifies; criteria that fail | Count of files and criteria | The metamorphic relation of the phenomenon | Zero files of gravity; zero criteria that fail |
| CRITERION-GRAVITY-20 | COLLISION-1 | Demonstration | `cloud` with collision, a declared duration | Number of bodies and largest mass parameter at the end | Count; m³ s⁻² | The start of the run | Fewer bodies, and a larger largest mass parameter |
