//! Dispersion of glass and of air: the model of the repository `light` against the references.
//!
//! 1. Glass: the model of the repository `light`, n(λ) = n₀ + D(−x + 0.2 x²), x = (λ − 550)/170,
//!    with n₀ = 1.52 (scripts/materials/glass.lua) and D = 0.12 (its shaders), against the
//!    Sellmeier equation of the N-BK7 of SCHOTT. Control: n_F, n_d, n_C and the Abbe number
//!    V_d = (n_d − 1)/(n_F − n_C) of the datasheet (1.52238; 1.51680; 1.51432; 64.17).
//! 2. Air: refractivity of dry standard air (15 °C, 101 325 Pa, 450 ppm of CO₂),
//!    equation 1 of Ciddor (1996); refraction by the formula of Bennett at the wavelength where
//!    it is calibrated, scaled by n(λ) − 1; spread between 400 and 700 nm, the length of the
//!    small spectrum of a star.
//! 3. Index of a neutral gas by its density: n − 1 in proportion to the density.

/// Sellmeier coefficients (B, C in µm²) of SCHOTT N-BK7, from its datasheet.
const SCHOTT_N_BK7: [(f64, f64); 3] = [
    (1.039_612_12, 0.006_000_698_67),
    (0.231_792_344, 0.020_017_914_4),
    (1.010_469_45, 103.560_653),
];

fn sellmeier(wavelength_nanometres: f64) -> f64 {
    let squared = (wavelength_nanometres / 1000.0).powi(2);
    let sum: f64 = SCHOTT_N_BK7
        .iter()
        .map(|(b, c)| b * squared / (squared - c))
        .sum();
    (1.0 + sum).sqrt()
}

fn repository_light(wavelength_nanometres: f64) -> f64 {
    let (base, dispersion) = (1.52, 0.12);
    let x = (wavelength_nanometres - 550.0) / 170.0;
    base + dispersion * (-x + 0.2 * x * x)
}

/// n_F, n_d, n_C at the Fraunhofer lines F, d and C, and the Abbe number.
fn abbe(index: fn(f64) -> f64) -> (f64, f64, f64, f64) {
    let (f, d, c) = (index(486.1), index(587.6), index(656.3));
    (f, d, c, (d - 1.0) / (f - c))
}

/// Ciddor (1996), equation 1: dry standard air, with the wavenumber in µm⁻¹.
fn air_minus_one(wavelength_nanometres: f64) -> f64 {
    let wavenumber_squared = (1000.0 / wavelength_nanometres).powi(2);
    (5_792_105.0 / (238.0185 - wavenumber_squared) + 167_917.0 / (57.362 - wavenumber_squared))
        * 1e-8
}

/// Refraction by the formula of Bennett (1982), in arcminutes, at the apparent altitude in degrees.
fn bennett_arcminutes(altitude_degrees: f64) -> f64 {
    1.0 / (altitude_degrees + 7.31 / (altitude_degrees + 4.4))
        .to_radians()
        .tan()
}

fn main() {
    println!("# Glass");
    for (name, index) in [
        ("SCHOTT N-BK7, Sellmeier", sellmeier as fn(f64) -> f64),
        ("repository light, n₀ = 1.52, D = 0.12", repository_light),
    ] {
        let (f, d, c, number) = abbe(index);
        println!(
            "{name}: n_F = {f:.5}, n_d = {d:.5}, n_C = {c:.5}, V_d = {number:.2}, \
             n(400) − n(700) = {:.5}",
            index(400.0) - index(700.0)
        );
    }
    println!("datasheet SCHOTT N-BK7: n_F = 1.52238, n_d = 1.51680, n_C = 1.51432, V_d = 64.17");
    let ratio =
        (repository_light(400.0) - repository_light(700.0)) / (sellmeier(400.0) - sellmeier(700.0));
    println!(
        "dispersion of the repository / dispersion of N-BK7 between 400 and 700 nm: {ratio:.1}"
    );

    println!();
    println!("# Dry standard air, Ciddor (1996), equation 1");
    for wavelength in [400.0, 550.0, 700.0] {
        println!(
            "n({wavelength:.0} nm) − 1 = {:.4e}",
            air_minus_one(wavelength)
        );
    }
    let reference = 550.0;
    for altitude in [5.0, 10.0, 20.0, 45.0] {
        let refraction = bennett_arcminutes(altitude);
        let spread = refraction * (air_minus_one(400.0) - air_minus_one(700.0))
            / air_minus_one(reference)
            * 60.0;
        println!(
            "altitude {altitude:>4.0}°: refraction {refraction:.2}′; spread 400–700 nm {spread:.1}″"
        );
    }

    println!();
    println!("# Index of a neutral gas by its density: n − 1 in proportion to the density,");
    println!("# order of magnitude with the polarisability of air; a plasma follows another law");
    // Molecules per cm³ at 15 °C, from the ideal gas law and the Boltzmann constant of the SI.
    let density_of_air = 101_325.0 / (1.380_649e-23 * 288.15) * 1e-6;
    println!("density of dry standard air: {density_of_air:.3e} cm⁻³");
    for (label, density) in [
        ("dry standard air", density_of_air),
        ("dense molecular cloud, 10⁶ cm⁻³", 1e6),
        ("interstellar medium, 1 cm⁻³", 1.0),
    ] {
        println!(
            "{label}: n(550 nm) − 1 ≈ {:.1e}",
            air_minus_one(550.0) * density / density_of_air
        );
    }
}
