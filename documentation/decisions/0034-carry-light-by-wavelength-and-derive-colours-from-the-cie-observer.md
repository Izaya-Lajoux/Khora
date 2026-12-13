---
status: accepted
date: 2026-12-13
---

# Carry light by wavelength and derive colours from the CIE observer

## Context and Problem Statement

A star near the horizon reddens and spreads into a short spectrum,
because extinction and refraction depend on the wavelength
([LIGHT-6 and LIGHT-7](../reference/specification/galaxy.md)).
Between 400 nm and 700 nm, the refractivity of dry air
falls from 2.83 × 10⁻⁴ to 2.76 × 10⁻⁴,
([Ciddor, 1996][ciddor]),
which, scaled from the refraction of LIGHT-7,
spreads a star at 10° of altitude over about 8″.
Integrated light is already counted per photometric band
([LIGHT-1](../reference/specification/galaxy.md)).
How does the simulation carry light,
and how does it turn light into the colours of the display?

## Decision Drivers

- Dispersion, reddening and colour that follow from physics,
  not from a palette.
- Few bytes per star and per ray
  ([PERFORMANCE-16](../reference/specification/performance.md)).
- One definition of colour, the same for stars, planets and materials.
- Samples drawn where the light comes from:
  the stars of the system first, and their emitted spectra.

## Considered Options

1. Three colour channels on every ray
2. A few photometric bands on every ray
3. A hero wavelength drawn from the emitted light, and its companions
4. A full spectrum in many bins on every ray

## Decision Outcome

Chosen option: "A hero wavelength drawn from the emitted light,
and its companions",
because each ray then carries a few exact wavelengths
for the cost of a few channels,
dispersion and extinction follow from n(λ) and k(λ),
every colour comes from one observer, CIE 1931,
and the samples follow the physics instead of a uniform draw.
A path picks its source with a probability
that follows the estimated contribution of each source at the point,
so the stars of the system weigh first;
it draws its hero wavelength from the spectrum of that source
seen by the observer, B(λ, T) (x̄ + ȳ + z̄)(λ) for a black body;
its companions take the same random number shifted by 1/4, 2/4
and 3/4 through the same distribution.
Sources include the media that emit light,
and in a medium whose coefficients depend on the wavelength,
free paths are drawn by spectral tracking
([ADR 0035](0035-model-every-medium-with-one-transfer-solved-by-optical-depth.md)).
Each sample is divided by its probability, so no estimate is biased,
and each draw comes from a key, so a frame is reproducible
([ADR 0028](0028-make-results-independent-of-scheduling.md)).
A star stores its effective temperature and its luminosity,
and its spectrum follows at each wavelength;
material colours authored as RGB become spectra
through a smooth function of three coefficients;
integrated light stays per photometric band, a sum over wavelengths.
The [galaxy](../reference/specification/galaxy.md) page
states LIGHT-6 to LIGHT-8.

### Consequences

- Good, because all directional sampling follows the hero,
  and its companions cover the visible range evenly
  ([Wilkie and others, 2014][hero-wavelength]).
- Good, because shifting one random number by i/N
  and mapping it through a sampling distribution
  gives stratified wavelengths that follow that distribution
  ([Pharr, Jakob and Humphreys, pbrt][pbrt-spectra]).
- Good, because emitted spectra can guide the sampling
  of the spectral domain
  ([van de Ruit and Eisemann, 2021][spectral-sampling]),
  and drawing wavelengths from the light of a star of 3 000 K
  lowered the error of its chromaticity 1.8 times
  against a uniform draw, both without bias,
  in a measurement on the CIE 1931 tables.
- Good, because spectral tracking keeps free paths unbiased
  for all the wavelengths of a path in a chromatic medium
  and lowers the variance of their throughputs
  ([Kutz and others, 2017][spectral-tracking]).
- Good, because a hierarchy of lights that aggregates
  their energy, position and orientation
  predicts the effect of a cluster of lights on a point
  ([Conty Estevez and Kulla, 2018][many-lights]),
  which suits the stars beyond the system.
- Good, because analytic fits of the CIE XYZ colour-matching functions
  take about ten lines of code,
  and coarse spectral binning introduces more error than they do
  ([Wyman, Sloan and Shirley, 2013][cie-fits]).
- Good, because two spectra that give the same CIE XYZ values
  give the same colour, so XYZ is the one step before the display
  ([W3C, CSS Color Module Level 4][css-color-4]).
- Good, because an RGB colour becomes a smooth spectrum
  stored in the same space as the RGB value
  and evaluated at any wavelength in about six operations
  ([Jakob and Hanika, 2019][upsampling]).
- Good, because a star then carries a temperature
  instead of a colour,
  which the card turns into light where it draws it
  ([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)).
- Bad, because the refractive index of air follows a recipe
  that its own users call rather complicated,
  valid from 0.3 µm to 1.7 µm and from 100 hPa to 1 400 hPa
  ([Hełminiak, 2008][refraction-ao]),
  so an atmosphere of another composition needs its own model.
- Bad, because spectra of the emitters alone are not the best guide
  once filters, media and many emitters mix the light,
  where estimates of the incident spectrum do better
  ([van de Ruit and Eisemann, 2021][spectral-sampling]).
- Bad, because each ray carries four wavelengths
  instead of three channels.
  Unverified: its cost on the card waits for CRITERION-GALAXY-24
  ([test strategy](../reference/test-strategy/galaxy.md)).

### Confirmation

The chromaticity of black bodies from 2 000 K to 20 000 K,
the reddening of a star from the zenith to 10° of altitude
and its spread between 400 nm and 700 nm
agree with references computed from the CIE 1931 tables
and from the refractivity of air
(CRITERION-GALAXY-22, CRITERION-GALAXY-23 and CRITERION-GALAXY-24).

## Pros and Cons of the Options

### Three colour channels on every ray

- Good, because three numbers per ray are the cheapest carrier
  ([PERFORMANCE-16](../reference/specification/performance.md)).
- Bad, because a colour channel is not a wavelength,
  so a refractive index n(λ) has no wavelength to apply to
  ([Yazici, 2021, spectral ray tracing][spectral-course]).

### A few photometric bands on every ray

- Good, because integrated light is already counted per band
  ([LIGHT-1](../reference/specification/galaxy.md)).
- Bad, because a band averages the refraction of its wavelengths,
  and coarse spectral binning adds colour error
  ([Wyman, Sloan and Shirley, 2013][cie-fits]).

### A full spectrum in many bins on every ray

- Good, because every wavelength is carried at once
  ([Yazici, 2021, spectral ray tracing][spectral-course]).
- Bad, because a ray then carries dozens of numbers,
  while a few wavelengths per path already cover the visible range
  ([Wilkie and others, 2014][hero-wavelength]).

## More Information

Revisit if the cost of four wavelengths per ray
breaks PERFORMANCE-8 on the qualification machine,
if an atmosphere of Khôra leaves the range of the model of air,
or if sampling from emitted spectra leaves more colour noise
than estimates of the incident spectrum
([West and others, 2020][continuous-multiple-importance-sampling]).

- [Ciddor, 1996, Refractive index of air:
  new equations for the visible and near infrared][ciddor]
- [Conty Estevez and Kulla, 2018, Importance sampling of many lights
  with adaptive tree splitting][many-lights]
- [Hełminiak, 2008, Impact of the atmospheric refraction
  on the precise astrometry with adaptive optics in infrared][refraction-ao]
- [Jakob and Hanika, 2019, A low-dimensional function space
  for efficient spectral upsampling][upsampling]
- [Kutz and others, 2017, Spectral and decomposition tracking,
  SIGGRAPH][spectral-tracking]
- [Pharr, Jakob and Humphreys, pbrt, fourth edition,
  representing spectral distributions][pbrt-spectra]
- [van de Ruit and Eisemann, 2021, A multi-pass method
  for accelerated spectral sampling][spectral-sampling]
- [W3C, CSS Color Module Level 4][css-color-4]
- [West and others, 2020,
  Continuous multiple importance sampling][continuous-multiple-importance-sampling]
- [Wilkie and others, 2014, Hero wavelength spectral sampling][hero-wavelength]
- [Wyman, Sloan and Shirley, 2013, Simple analytic approximations
  to the CIE XYZ colour-matching functions][cie-fits]
- [Yazici, 2021, Spectral ray tracing, course slides][spectral-course]

[ciddor]: https://doi.org/10.1364/AO.35.001566
[cie-fits]: https://research.nvidia.com/labs/rtr/publication/wyman2013simple/
[continuous-multiple-importance-sampling]: https://cs.uwaterloo.ca/~thachisu/cmis.pdf
[css-color-4]: https://www.w3.org/TR/css-color-4/
[hero-wavelength]: https://cgg.mff.cuni.cz/~wilkie/Website/EGSR_14.html
[many-lights]: https://fpsunflower.github.io/ckulla/data/many-lights-hpg2018.pdf
[pbrt-spectra]: https://www.pbr-book.org/4ed/Radiometry,_Spectra,_and_Color/Representing_Spectral_Distributions
[refraction-ao]: https://arxiv.org/abs/0805.3369
[spectral-course]: https://graphics.cg.uni-saarland.de/courses/ris-2021/slides/Spectral%20Raytracing.pdf
[spectral-sampling]: https://doi.org/10.1111/cgf.14408
[spectral-tracking]: https://disneyanimation.com/publications/spectral-and-decomposition-tracking-for-rendering-heterogeneous-volumes
[upsampling]: https://rgl.epfl.ch/publications/Jakob2019Spectral
