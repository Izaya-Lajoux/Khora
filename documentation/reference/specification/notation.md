# Notation

This page lists the symbols, constants and units
that the formulas of the specification use.
Quantities use the units of the International System,
unless a row below states another unit.

## Constants

| Symbol | Name | Value | Source |
| --- | --- | --- | --- |
| G | Newtonian constant of gravitation | 6.674 30 × 10⁻¹¹ m³ kg⁻¹ s⁻² in CODATA 2022, with a relative standard uncertainty of 2.2 × 10⁻⁵ | [CODATA 2022][codata-g] |
| c | Speed of light in vacuum | 299 792 458 m s⁻¹, exact | [CODATA 2022][codata-wall] |
| (GM)☉ | Nominal solar mass parameter | 1.327 124 4 × 10²⁰ m³ s⁻², exact | [IAU 2015 Resolution B3][iau-b3] |
| (GM)⊕ | Nominal terrestrial mass parameter | 3.986 004 × 10¹⁴ m³ s⁻², exact | [IAU 2015 Resolution B3][iau-b3] |

## Units outside the International System

| Symbol | Name | Value | Source |
| --- | --- | --- | --- |
| au | Astronomical unit | 149 597 870 700 m, exact | [IAU 2012 Resolution B2][iau-2012-b2] |
| pc | Parsec | (648 000 / π) au, about 3.085 677 581 × 10¹⁶ m | [IAU 2015 Resolution B2][iau-2015-b2] |
| year | Year | 365.25 days of 86 400 s | Khôra |
| century | Century | 100 years | Khôra |
| light-year | Light-year | Distance that light travels in vacuum in one year, about 9.460 73 × 10¹⁵ m | Khôra, from c |

## Symbols

| Symbol | Quantity | Unit |
| --- | --- | --- |
| m, M | Mass of a body | kg |
| r | Position of a body | m |
| d²r/dt² | Acceleration of a body | m s⁻² |
| a | Semi-major axis of an orbit | m |
| e | Eccentricity of an orbit | 1 |
| T | Period of an orbit | s |
| E | Total energy of a group of bodies | J |
| P | Total linear momentum of a group of bodies | kg m s⁻¹ |
| L | Total angular momentum of a group of bodies | kg m² s⁻¹ |
| b | Scale length of a Plummer model | m |
| v_c(r) | Circular speed at radius r | m s⁻¹ |
| T₀ | Period of a circular orbit at radius b of the spherical baseline | s |
| g₀ | Acceleration scale G M / b² of the spherical baseline | m s⁻² |
| t_e, t_r | Dates of emission and of reception of light | s |
| x_E(t), x_O(t) | Positions of an emitter and of an observer at date t | m |
| N | Number of numerical sources in a global computation | 1 |
| p95, p99 | 95th and 99th percentiles of a distribution | Unit of the distribution |

A subscript names the body or the object
that a quantity belongs to: m_i is the mass of body i.

## References

- [CODATA 2022, Newtonian constant of gravitation][codata-g]
- [CODATA 2022, values of the fundamental constants][codata-wall]
- [IAU 2012 Resolution B2, astronomical unit][iau-2012-b2]
- [IAU 2015 Resolution B2, bolometric magnitudes and the parsec][iau-2015-b2]
- [IAU 2015 Resolution B3, nominal conversion constants][iau-b3]

[codata-g]: https://physics.nist.gov/cgi-bin/cuu/Value?bg
[codata-wall]: https://physics.nist.gov/cuu/pdf/wall_2022.pdf
[iau-2012-b2]: https://syrte.obspm.fr/IAU_resolutions/IAUResol_2012_0.html
[iau-2015-b2]: https://arxiv.org/abs/1510.06262
[iau-b3]: https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf
