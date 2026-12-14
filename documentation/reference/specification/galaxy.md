# Galaxy

This page states what a galaxy of Khôra is made of,
how a star in it stays the same star,
and how exact its gravity and its light are.

## The galaxy

| Identifier | Rule | Example |
| --- | --- | --- |
| GALAXY-1 | A universe MUST be able to hold a galaxy made of a rotating stellar disc, a dark halo that responds to it, a satellite galaxy that perturbs it and stellar systems that a player can visit, whose motion follows from the seed of the galaxy, the version of its generator and the date. | The player watches the satellite deform a spiral arm, then reaches a stellar system in that arm, and finds the arm in the same place after a load. |
| GALAXY-2 | The initial galaxy MUST draw positions and velocities together, from a declared model of disc and halo in equilibrium. | A disc whose stars receive circular speeds alone does not meet this rule. |
| GALAXY-3 | Unless its profiles of density, thickness, rotation and colour–magnitude match a stated observation of an observed galaxy, a galaxy of Khôra MUST NOT carry the name of that galaxy. | A disc takes the name of the Milky Way only once it matches a published profile of the Milky Way. |
| GALAXY-4 | Spiral arms MUST result from the distribution of the stars, and a star that crosses an arm MUST keep its identity. | A star that the player followed has left the arm a rotation later, and is still the same star. |
| GALAXY-5 | The generated motion of the dark halo MUST exchange momentum and angular momentum with the disc and respond to the satellite galaxy, as a live halo would. A halo that does not respond MUST NOT appear other than as a baseline, labelled as such. | The satellite leaves a wake in the halo, and the wake pulls back on the disc. |
| GALAXY-6 | For every encounter that is not marginal, the galactic computation MUST give the same outcome and the same sequence of outcomes as the resolved reference computation: collision, capture or escape. | A star that escapes in the exact computation also escapes in the galactic one. |

| Departure | What it leaves out |
| --- | --- |
| No hydrodynamics | The motion of gas and dust and the formation of new stars; gas and dust still act on light as media (MEDIUM-1 to MEDIUM-4), and the gas of the model of a galaxy acts on gravity as a fixed field |
| No stellar evolution | Changes in a star beyond the age and the luminosity that its population declares |
| No relativity | The terms that the [gravity](gravity.md) page lists |
| No expansion | The expansion of the universe at cosmological scales |

## The first galaxy

The production galaxy of the [performance](performance.md) page
follows the self-consistent model of the Milky Way
of Binney and Vasiliev
([Binney and Vasiliev, 2023][binney-vasiliev-2023]).
The model gives a distribution function of the actions J
to each of its four stellar discs, its bulge,
its stellar halo and its dark halo,
in equilibrium in the potential that they and its gas generate.
Its authors fitted it to the velocities of stars that Gaia measured
and to the stellar density in the vertical column over the Sun.
Each member draws its torus with the weight
that the distribution function of its component gives its actions,
and its angles from a uniform law;
the tori that
[ADR 0032](../../decisions/0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)
adopts and
[ADR 0037](../../decisions/0037-build-the-tori-by-integrating-orbits-in-the-potential-of-the-model.md)
builds then give its position and its velocity at any date,
as GALAXY-2 and POPULATION-6 require.

The production galaxy takes the name of the Milky Way
once its four profiles match the observations below (GALAXY-3).
A profile matches an observation
when it lies within the uncertainty that the observation states.

| Profile | Observation | Source |
| --- | --- | --- |
| Density | Radial scale length of the thin disc 2.6 ± 0.5 kpc and of the thick disc 2.0 ± 0.2 kpc; density of the thick disc 4 ± 2 % of that of the thin disc at R₀ = 8.2 ± 0.1 kpc | [Bland-Hawthorn and Gerhard, 2016][bland-hawthorn-gerhard] |
| Thickness | Scale height at R₀ of the thin disc 300 ± 50 pc and of the thick disc 900 ± 180 pc | [Bland-Hawthorn and Gerhard, 2016][bland-hawthorn-gerhard] |
| Rotation | Circular speed of 229.0 ± 0.2 km s⁻¹ at the Sun, with a systematic uncertainty of 2 to 5 %, falling by 1.7 ± 0.1 km s⁻¹ per kpc, with a systematic uncertainty of 0.46 km s⁻¹ per kpc, from 5 to 25 kpc | [Eilers and others, 2019][eilers-2019] |
| Colour–magnitude | Absolute magnitude against colour, and the luminosity functions, of the stars within 100 pc of the Sun | [Gaia Collaboration, Smart and others, 2021][gaia-nearby-stars] |

## Populations and members

| Identifier | Rule | Example |
| --- | --- | --- |
| POPULATION-1 | At each revision, the represented bodies of a population MUST equal its unresolved members plus its explicit members, after every birth, death and merger. | A star that becomes explicit leaves the unresolved count and joins the explicit count. |
| POPULATION-2 | A member that becomes explicit MUST leave the unresolved members in the same commit. | No revision counts the same star twice. |
| POPULATION-3 | A barycentre, a multipole moment, a weighted sample, a displayed point or a massless tracer MUST NOT count as a represented body. | A sample that carries the mass of a thousand stars counts as zero stars. |
| POPULATION-4 | The simulation MUST publish, separately, the number of represented bodies, of numerical sources, of active targets and of displayed points, and the represented stellar mass. | A report of three hundred million stars also says how many sources the gravity used. |
| POPULATION-5 | Every member MUST have a stable key, made of the key of its population and an ordinal, and its initial attributes MUST depend only on that key, on the recipe of the population and on the version of its generator. | The same star appears whatever the order in which regions load, the number of workers or the direction of the camera. |
| POPULATION-6 | The position and the velocity of an unresolved member at any date MUST follow from its key, the recipe of its population, the version of its generator and the date alone, without a stored state and without a new draw from the current density. | The neighbours of a star are the same neighbours after the arm has wound, and after a load. |
| POPULATION-7 | A member that a cause outside the generated motion moves beyond the tolerance of that motion MUST become explicit, with its dated state. | A star that a passing ship deflects keeps its own orbit. |
| POPULATION-8 | Members made explicit from a population MUST carry the mass and the momentum that the population loses, keep the field outside the region continuous, and leave the population with a remainder that is not negative. | Resolving a cluster changes neither the total mass nor the pull felt by a distant star. |
| POPULATION-9 | A step or a rendered frame MUST NOT go through every member of the represented population: it MUST reach only the visible populations, the bright landmarks and the regions that a physical cause affects. | Three hundred million stars cost nothing for the stars that nothing reaches. |
| POPULATION-10 | An explicit member that the player does not know MUST return to the generated motion of its population once no known cause reaches it, and at the latest when a save is written. Its return MUST keep every fact that the player knows, and the simulation MUST publish the mass, momentum and energy that the return discards. | A star that collided out of sight returns to its orbit at the save, and the report says how much momentum the return discarded. |

## Light

| Identifier | Rule | Example |
| --- | --- | --- |
| LIGHT-1 | The simulation MUST integrate the light of the unresolved members per photometric band in linear units, and MUST remove from that integrated light the light of a member that appears on its own, at the same date, exposure and extinction. | No star shines twice, and none vanishes, as the view closes in. |
| LIGHT-2 | Diffuse light and individual stars MUST come from the same evolved populations. | A spiral arm in the diffuse light holds the stars that the player finds on arrival. |
| LIGHT-3 | A star that the view offers for selection on its own MUST already have its persistent identity, and a diffuse glow MUST designate a region, never a single star. | A selected point leads to that very star. |
| LIGHT-4 | When the level of detail of the image changes, in either direction and while data load, a landmark star MUST keep its position within TOLERANCE-CENTROID, its colour and its parallax, and the light around it MUST stay within TOLERANCE-FLUX. | Flying back and forth through the edge of a region leaves the landmark still. |
| LIGHT-5 | While data load, the view MUST keep showing a valid coarse image. | A fast flight across the disc never shows an empty tile. |
| LIGHT-6 | The stars that a view shows from a place MUST follow from the generated galaxy at the date, the position of the observer, and the extinction, the scattering and the emission of every medium along each line of sight, at each wavelength. The limiting magnitude MUST vary continuously with them, and a star MUST cross it without a jump in its displayed flux. | Climbing out of an atmosphere, more and more stars appear, and the constellations stay in place. |
| LIGHT-7 | The apparent direction of a star seen through a medium whose refractive index MEDIUM-1 retains MUST include the refraction that this index gives at each wavelength along the line of sight, and the refraction MUST vanish continuously as the observer leaves the atmosphere. | A star near the horizon appears higher than its true place and spreads into a short vertical spectrum, and both effects fade during the climb. |
| LIGHT-8 | The simulation MUST carry light by wavelength and MUST derive every displayed colour from the CIE 1931 colour-matching functions, through CIE XYZ, into the colour space of the display. Where no stated spectral model replaces it, the emission of a star MUST follow the spectrum of a black body at its effective temperature. | A hot star looks blue-white and a cool one orange, and both redden near the horizon. |
| LIGHT-9 | When the simulation samples light, it MUST choose each source, star or emitting medium, with a probability that follows the estimated contribution of that source at the point, MUST draw each wavelength from the spectrum that the chosen source emits as the observer sees it, MUST draw free paths in a medium whose coefficients depend on the wavelength by spectral tracking, and MUST divide each sample by its probability. | On a planet of a red dwarf, most samples fall in the red, and the colour of the ground converges without a bias. |

The limiting magnitude at a place follows from the contrast
of a star against the luminance of the sky
([Crumey, 2014][crumey-2014]),
and the extinction along a line of sight grows with the air mass,
in magnitudes per unit of air mass
([Starlink, atmospheric extinction][starlink-extinction]).

For an atmosphere made of concentric layers,
the refraction R follows from the refractive index n(r)
by an integral over the zenith angle Z of the ray
([PEXO, 2019][pexo]):

```text
R = − ∫₀^Z₀  r (dn/dr) / (n + r dn/dr)  dZ
```

For the Earth at 10 °C and 1 010 hPa,
the formula of Bennett gives the refraction in arcminutes
from the apparent altitude h in degrees,
R = cot(h + 7.31 / (h + 4.4)),
within 0.07′ of the standard of the nautical almanacs
from the horizon to the zenith ([Bennett, 1982][bennett-1982]).
The refractive index of air at each wavelength,
temperature, pressure and humidity
follows the equations of Ciddor ([Ciddor, 1996][ciddor]).
Two spectra with the same CIE XYZ values give the same colour
([W3C, CSS Color Module Level 4][css-color-4]),
and analytic fits of the CIE 1931 colour-matching functions
replace their tables ([Wyman, Sloan and Shirley, 2013][cie-fits]).

| Tolerance | Limit | Applies to |
| --- | --- | --- |
| TOLERANCE-CENTROID | 0.5 pixel | The shift of the centroid of a landmark between two levels of detail of the image, at one date and with one camera |
| TOLERANCE-FLUX | 1 %, relative | The change of integrated linear flux, in a fixed aperture that contains a change of level of detail of the image |

## Media

A medium is any matter that light crosses:
an atmosphere, the gas and dust between the planets of a system,
a nebula, a disc of gas and dust around a young star.

| Identifier | Rule | Example |
| --- | --- | --- |
| MEDIUM-1 | Every medium MUST follow one model: at each point, its density and its composition, and at each wavelength, its absorption, its scattering, the angular distribution of its scattering and its emission. Where its refractive index departs from one by less than a threshold that the model states, the simulation MUST NOT use that index. | An atmosphere, an interplanetary cloud of dust and an emission nebula differ only in their fields. |
| MEDIUM-2 | The fields of a medium MUST follow from keys, recipes and versions of generators, as POPULATION-5 states for members, and no save MUST hold them. | A nebula is the same nebula after a load and after a change of the order in which regions load. |
| MEDIUM-3 | The simulation MUST compute the light along a line of sight from the radiative transfer equation, MUST choose its method for each segment from the optical depth and the single-scattering albedo of that segment, and the methods MUST agree within TOLERANCE-FLUX where their domains overlap. | Flying from empty space into a nebula, the image darkens and glows without a step. |
| MEDIUM-4 | An unbiased Monte Carlo solution of the radiative transfer equation, with spectral tracking in media whose coefficients depend on the wavelength, MUST serve as the reference model of every medium. | Every faster method of a nebula is checked against that solution. |

Along a ray of direction ω, the radiance L at wavelength λ
follows the radiative transfer equation,
with σ_a and σ_s the coefficients of absorption and scattering,
σ_t their sum, p the angular distribution of the scattering
and ε the emission;
the optical depth τ of a segment of length s
is the integral of σ_t along it
([Kutz and others, 2017][spectral-tracking]):

```text
dL(x, ω, λ)/ds = − σ_t L + σ_s ∫ p(ω′ → ω) L(x, ω′, λ) dω′ + ε
τ(λ) = ∫₀ˢ σ_t(x(s′), λ) ds′
```

Dust in the Milky Way follows one law of extinction
that depends on R(V) from 912 Å to 32 µm
([Gordon and others, 2023][dust-extinction]).
The atmosphere of a planet can be drawn from the ground to space
with tables that keep its cost low
([Hillaire, 2020][atmosphere-rendering]),
and a Monte Carlo code of dust radiative transfer
serves astrophysics as its reference
([Camps and Baes, 2020][skirt]).

## Accuracy of the galactic field

The limits below apply to the computation of gravity in a galaxy,
against direct summation.
g₀ and T₀ belong to the spherical baseline
of the [performance](performance.md) page.

| Tolerance | Limit | Applies to |
| --- | --- | --- |
| TOLERANCE-FIELD | p99 ≤ 1 × 10⁻⁴ and sampled maximum ≤ 1 × 10⁻³, relative | The acceleration of well-conditioned targets |
| TOLERANCE-CANCELLATION | 1 × 10⁻⁷ g₀, absolute | The acceleration where the reference acceleration is below 1 × 10⁻³ g₀ |
| TOLERANCE-GALACTIC-ENERGY | 1 × 10⁻⁴, relative | The total energy of an isolated galaxy over one T₀, dark halo included |
| TOLERANCE-GALACTIC-MOMENTUM | 1 × 10⁻⁸ each | The linear momentum, normalised by the initial sum of μ\|v\|, and the angular momentum, normalised by the initial sum of μ\|r × v\|, in the barycentric reference frame, over one T₀ |
| TOLERANCE-EQUILIBRIUM | 1 %, in units of each initial radius | The change of the radii that enclose 10 %, 50 % and 90 % of the stellar mass, against the change of a converged baseline |

| Identifier | Rule | Example |
| --- | --- | --- |
| GALAXY-7 | The galactic computation of gravity MUST stay within TOLERANCE-FIELD, TOLERANCE-CANCELLATION, TOLERANCE-GALACTIC-ENERGY, TOLERANCE-GALACTIC-MOMENTUM and TOLERANCE-EQUILIBRIUM. | A faster solver that heats the disc beyond TOLERANCE-EQUILIBRIUM does not qualify. |

TOLERANCE-AGGREGATE, on the [gravity](gravity.md) page,
still applies to every group that one mass replaces.

[atmosphere-rendering]: https://diglib.eg.org/handle/10.1111/cgf14050
[bennett-1982]: https://doi.org/10.1017/S0373463300022037
[binney-vasiliev-2023]: https://arxiv.org/abs/2206.03523
[bland-hawthorn-gerhard]: https://arxiv.org/abs/1602.07702
[ciddor]: https://doi.org/10.1364/AO.35.001566
[cie-fits]: https://research.nvidia.com/labs/rtr/publication/wyman2013simple/
[crumey-2014]: https://arxiv.org/abs/1405.4209
[css-color-4]: https://www.w3.org/TR/css-color-4/
[dust-extinction]: https://arxiv.org/abs/2304.01991
[eilers-2019]: https://arxiv.org/abs/1810.09466
[gaia-nearby-stars]: https://doi.org/10.1051/0004-6361/202039498
[pexo]: https://arxiv.org/abs/1910.01750
[skirt]: https://arxiv.org/abs/2003.00721
[spectral-tracking]: https://disneyanimation.com/publications/spectral-and-decomposition-tracking-for-rendering-heterogeneous-volumes
[starlink-extinction]: https://starlink.eao.hawaii.edu/docs/sc6.htx/sc6se8.html
