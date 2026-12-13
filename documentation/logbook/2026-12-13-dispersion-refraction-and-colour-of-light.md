---
date: 2026-12-13
kind: measurement
---

# Dispersion, refraction and colour of light

The Sellmeier coefficients of N-BK7 give back its datasheet,
while a dispersion drawn by hand, with an Abbe number of 4.33,
spreads light 11.9 times as much.
Through dry standard air, a star 10° above the horizon
spreads over 8.1″ between 400 and 700 nm.
Drawing the wavelengths from the light that a star emits
divides the error of colour by 1.8 against a uniform draw,
with no bias in either.

## Question

How large are dispersion and refraction for the light of a star,
and how does a path best choose its wavelengths?

## Conditions

| Field | Value |
| --- | --- |
| Commit | None: programs written for the measurement, outside the repository |
| Configuration | Programs in Python; the CIE 1931 tables at 1 nm of the package colour-science |
| Fixture | N-BK7 against a dispersion n₀ + D(−x + 0.2x²), x = (λ − 550)/170, n₀ = 1.52, D = 0.12; dry standard air at 15 °C, 101 325 Pa and 450 ppm of CO₂; a white surface lit by a star of 3 000 K |
| Seeds | 137 for the draws of wavelengths |
| Units | Refractive index; arcminutes and arcseconds; chromaticity x, y |
| Numerical settings | Equation 1 of Ciddor (1996) for air; the refraction of Bennett scaled by n − 1, with no tracing of rays; four wavelengths per path, one hero and three companions shifted by 1/4 in the random number; 64 paths per pixel over 20 000 pixels |
| Repetitions | One per case |
| Date | 2026-12-13 |
| Machine | Intel Xeon, 2 cores, Linux; Python 3.13.18 |

## Result

| Case | Value |
| --- | --- |
| N-BK7 by its Sellmeier coefficients | n_F = 1.52238, n_d = 1.51680, n_C = 1.51432; Abbe number 64.14, against 64.17 on the datasheet; n(400 nm) − n(700 nm) = 0.01778 |
| The dispersion drawn by hand | n_F = 1.56850, n_d = 1.49463, n_C = 1.45435; Abbe number 4.33; n(400 nm) − n(700 nm) = 0.21176, 11.9 times that of N-BK7 |
| Dry standard air, n − 1 | 2.8276 × 10⁻⁴ at 400 nm; 2.7784 × 10⁻⁴ at 550 nm; 2.7580 × 10⁻⁴ at 700 nm |
| Refraction, and spread of a star from 400 to 700 nm | At 5°: 9.88′ and 14.8″; at 10°: 5.39′ and 8.1″; at 20°: 2.70′ and 4.1″; at 45°: 0.99′ and 1.5″ |
| A neutral gas, n − 1 at 550 nm in proportion to its density | Air: 2.8 × 10⁻⁴; a dense cloud of 10⁶ cm⁻³: 1.1 × 10⁻¹⁷; an interstellar medium of 1 cm⁻³: 1.1 × 10⁻²³ |
| Chromaticity of the surface, root mean square error | Uniform draw: 0.01393; draw from the emitted light: 0.00772; a ratio of 1.8 |
| Relative bias of XYZ | Uniform draw: 1.7 × 10⁻³; draw from the emitted light: 3.9 × 10⁻⁴ |

## Consequences

- The simulation carries light by wavelength,
  each path drawing its wavelengths from the spectrum
  that its source emits, and colours come from the CIE 1931 observer
  ([ADR 0034](../decisions/0034-carry-light-by-wavelength-and-derive-colours-from-the-cie-observer.md),
  LIGHT-8, LIGHT-9).
- Refraction follows the index of each medium at each wavelength,
  and outside atmospheres it is negligible
  ([galaxy](../reference/specification/galaxy.md), LIGHT-7, MEDIUM-1).
- CRITERION-GALAXY-23 and CRITERION-GALAXY-24
  check both on the product.

## Evidence

The programs, ported to Rust, and their raw outputs are in
[`evidence/2026-12-13-dispersion-refraction-and-colour-of-light/`](evidence/2026-12-13-dispersion-refraction-and-colour-of-light).
The entry
[The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md)
compares them with the first runs, and the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
runs them.

| Program | Raw output |
| --- | --- |
| [`dispersion.rs`](evidence/2026-12-13-dispersion-refraction-and-colour-of-light/src/bin/dispersion.rs) | [`dispersion.txt`](evidence/2026-12-13-dispersion-refraction-and-colour-of-light/dispersion.txt) |
| [`sampling.rs`](evidence/2026-12-13-dispersion-refraction-and-colour-of-light/src/bin/sampling.rs) | [`sampling.txt`](evidence/2026-12-13-dispersion-refraction-and-colour-of-light/sampling.txt) |
