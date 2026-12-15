//! Axisymmetric potentials in which the tori are built: ADR 0037.
//!
//! A potential is a function of the cylindrical radius R and the height z above the plane of the
//! disc. Lengths are in kiloparsecs, speeds in kilometres per second, so that the unit of time
//! is a kiloparsec per kilometre per second, about 0.978 Gyr, and the potential is in square
//! kilometres per square second; the potential of flat rotation is free of scale and takes any
//! unit. The analytic model of this module stands in for the self-consistent potential of the
//! model of Binney and Vasiliev of the first galaxy
//! (documentation/reference/specification/galaxy.md), which Khôra computes from the
//! distribution functions of its components (BACKLOG-56).

/// The gravitational parameter of the Sun, G M☉, in m³ s⁻²: the nominal value of IAU 2015
/// Resolution B3, <https://arxiv.org/abs/1510.07674>.
const SOLAR_MASS_PARAMETER: f64 = 1.327_124_4e20;
/// The kiloparsec in metres: a parsec is 648 000/π astronomical units (IAU 2015 Resolution B2),
/// and the astronomical unit is 149 597 870 700 m (IAU 2012 Resolution B2):
/// <https://www.iau.org/Iau/Publications/List-of-Resolutions>.
const KILOPARSEC: f64 = 149_597_870_700.0 * 648_000.0 / std::f64::consts::PI * 1e3;
/// G M☉ in kpc km² s⁻².
const SOLAR_MASS: f64 = SOLAR_MASS_PARAMETER / (KILOPARSEC * 1e6);

/// An axisymmetric potential, even in the height.
pub trait Potential {
    /// Φ(R, z).
    fn value(&self, radius: f64, height: f64) -> f64;

    /// ∂Φ/∂R and ∂Φ/∂z.
    fn gradient(&self, radius: f64, height: f64) -> [f64; 2];

    /// ∂²Φ/∂R² and ∂²Φ/∂z² in the plane.
    fn curvatures(&self, radius: f64) -> [f64; 2];

    /// The speed of the circular orbit in the plane: v² = R ∂Φ/∂R.
    fn circular_speed(&self, radius: f64) -> f64 {
        (radius * self.gradient(radius, 0.0)[0]).sqrt()
    }

    /// The epicyclic frequency κ, with κ² = ∂²Φ/∂R² + 3/R ∂Φ/∂R: Binney and Tremaine, Galactic
    /// Dynamics, second edition, equation 3.80.
    fn epicyclic_frequency(&self, radius: f64) -> f64 {
        let [radial, _] = self.curvatures(radius);
        (radial + 3.0 * self.gradient(radius, 0.0)[0] / radius).sqrt()
    }

    /// The vertical frequency ν, with ν² = ∂²Φ/∂z² in the plane: Binney and Tremaine, Galactic
    /// Dynamics, second edition, equation 3.81.
    fn vertical_frequency(&self, radius: f64) -> f64 {
        self.curvatures(radius)[1].sqrt()
    }

    /// The radius of the circular orbit of `angular_momentum` in the plane, by bisection on
    /// R v(R), which increases where the circular orbits are stable.
    fn guiding_radius(&self, angular_momentum: f64) -> f64 {
        let gap = |radius: f64| radius * self.circular_speed(radius) - angular_momentum;
        let (mut low, mut high) = (1e-6, 1.0);
        while gap(high) < 0.0 {
            (low, high) = (high, 2.0 * high);
        }
        for _ in 0..128 {
            let middle = f64::midpoint(low, high);
            if gap(middle) < 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        f64::midpoint(low, high)
    }
}

/// The disc of Miyamoto and Nagai, Φ = −G M / √(R² + (a + √(z² + b²))²):
/// <https://ui.adsabs.harvard.edu/abs/1975PASJ...27..533M>.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiyamotoNagai {
    /// G M.
    pub mass: f64,
    /// a, the scale length.
    pub scale_length: f64,
    /// b, the scale height.
    pub scale_height: f64,
}

impl Potential for MiyamotoNagai {
    fn value(&self, radius: f64, height: f64) -> f64 {
        let thickness = self.scale_length + height.hypot(self.scale_height);
        -self.mass / radius.hypot(thickness)
    }

    fn gradient(&self, radius: f64, height: f64) -> [f64; 2] {
        let vertical = height.hypot(self.scale_height);
        let thickness = self.scale_length + vertical;
        let cube = radius.hypot(thickness).powi(3);
        [
            self.mass * radius / cube,
            self.mass * height * thickness / (vertical * cube),
        ]
    }

    fn curvatures(&self, radius: f64) -> [f64; 2] {
        let thickness = self.scale_length + self.scale_height;
        let squared = radius * radius + thickness * thickness;
        let cube = squared * squared.sqrt();
        [
            self.mass * (1.0 - 3.0 * radius * radius / squared) / cube,
            self.mass * thickness / (self.scale_height * cube),
        ]
    }
}

/// The sphere of Hernquist, Φ = −G M / (r + c), with r² = R² + z²:
/// <https://ui.adsabs.harvard.edu/abs/1990ApJ...356..359H>.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hernquist {
    /// G M.
    pub mass: f64,
    /// c, the scale radius.
    pub scale_radius: f64,
}

impl Potential for Hernquist {
    fn value(&self, radius: f64, height: f64) -> f64 {
        -self.mass / (radius.hypot(height) + self.scale_radius)
    }

    fn gradient(&self, radius: f64, height: f64) -> [f64; 2] {
        let spherical = radius.hypot(height);
        let scale = self.mass / (spherical * (spherical + self.scale_radius).powi(2));
        [scale * radius, scale * height]
    }

    fn curvatures(&self, radius: f64) -> [f64; 2] {
        let outer = radius + self.scale_radius;
        [
            -2.0 * self.mass / outer.powi(3),
            self.mass / (radius * outer * outer),
        ]
    }
}

/// The logarithmic potential, Φ = ½ v₀² ln(`R_c`² + R² + z²/q²): Binney and Tremaine, Galactic
/// Dynamics, second edition, equation 2.71a. With no core and q = 1 it is the potential of flat
/// rotation of the planar tori, ln R in the plane for v₀ = 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Logarithmic {
    /// v₀, the circular speed far from the core.
    pub speed: f64,
    /// `R_c`, the radius of the core.
    pub core_radius: f64,
    /// q, the ratio of the axes of the equipotentials.
    pub flattening: f64,
}

impl Logarithmic {
    fn squared_distance(&self, radius: f64, height: f64) -> f64 {
        let flattened = height / self.flattening;
        self.core_radius * self.core_radius + radius * radius + flattened * flattened
    }
}

impl Potential for Logarithmic {
    fn value(&self, radius: f64, height: f64) -> f64 {
        0.5 * self.speed * self.speed * self.squared_distance(radius, height).ln()
    }

    fn gradient(&self, radius: f64, height: f64) -> [f64; 2] {
        let scale = self.speed * self.speed / self.squared_distance(radius, height);
        [
            scale * radius,
            scale * height / (self.flattening * self.flattening),
        ]
    }

    fn curvatures(&self, radius: f64) -> [f64; 2] {
        let squared = self.squared_distance(radius, 0.0);
        let scale = self.speed * self.speed / squared;
        [
            scale * (1.0 - 2.0 * radius * radius / squared),
            scale / (self.flattening * self.flattening),
        ]
    }
}

/// A disc, a spheroid and a dark halo: the sum of their potentials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscSpheroidHalo {
    pub disc: MiyamotoNagai,
    pub spheroid: Hernquist,
    pub halo: Logarithmic,
}

impl DiscSpheroidHalo {
    /// The model of the Galaxy of Law and Majewski, 2010, section 2.1, after Johnston et al.,
    /// 1999: a disc of 10¹¹ M☉ with a = 6.5 kpc and b = 0.26 kpc, a spheroid of 3.4 × 10¹⁰ M☉
    /// with c = 0.7 kpc, and a logarithmic halo with a core of 12 kpc, whose speed gives a
    /// circular speed of 220 km/s at the radius of the Sun, 8 kpc:
    /// <https://arxiv.org/abs/1003.1132>. Their halo is triaxial; this one is spherical, q = 1,
    /// so that the potential is axisymmetric. Their `v_halo`² ln(…) is ½ v₀² ln(…) with
    /// v₀ = √2 `v_halo`; the circular speed at the Sun gives v₀ = 170.9 km/s, so
    /// `v_halo` = 120.8 km/s, against the 121.9 km/s of their triaxial fit. Their halo, on the
    /// axis of the Sun, holds `C₁ x²` for x², with `C₁ = cos²97°/1.38² + sin²97°`, which gives
    /// `v_halo` = 121.1 km/s: 0.3 km/s of the gap. The other 0.7 km/s is not explained.
    pub fn law_and_majewski_2010() -> Self {
        const SUN: f64 = 8.0;
        const LOCAL_SPEED: f64 = 220.0;
        let disc = MiyamotoNagai {
            mass: 1.0e11 * SOLAR_MASS,
            scale_length: 6.5,
            scale_height: 0.26,
        };
        let spheroid = Hernquist {
            mass: 3.4e10 * SOLAR_MASS,
            scale_radius: 0.7,
        };
        let core_radius = 12.0;
        let squared_halo_speed = LOCAL_SPEED * LOCAL_SPEED
            - disc.circular_speed(SUN).powi(2)
            - spheroid.circular_speed(SUN).powi(2);
        let speed =
            (squared_halo_speed * (core_radius * core_radius + SUN * SUN) / (SUN * SUN)).sqrt();
        Self {
            disc,
            spheroid,
            halo: Logarithmic {
                speed,
                core_radius,
                flattening: 1.0,
            },
        }
    }
}

impl Potential for DiscSpheroidHalo {
    fn value(&self, radius: f64, height: f64) -> f64 {
        self.disc.value(radius, height)
            + self.spheroid.value(radius, height)
            + self.halo.value(radius, height)
    }

    fn gradient(&self, radius: f64, height: f64) -> [f64; 2] {
        let [disc, spheroid, halo] = [
            self.disc.gradient(radius, height),
            self.spheroid.gradient(radius, height),
            self.halo.gradient(radius, height),
        ];
        [
            disc[0] + spheroid[0] + halo[0],
            disc[1] + spheroid[1] + halo[1],
        ]
    }

    fn curvatures(&self, radius: f64) -> [f64; 2] {
        let [disc, spheroid, halo] = [
            self.disc.curvatures(radius),
            self.spheroid.curvatures(radius),
            self.halo.curvatures(radius),
        ];
        [
            disc[0] + spheroid[0] + halo[0],
            disc[1] + spheroid[1] + halo[1],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The central differences of the value give the gradient, and those of the gradient the
    /// curvatures, to their truncation error, h² times a third derivative.
    #[test]
    fn the_derivatives_match_the_differences_of_the_potential() {
        const STEP: f64 = 1e-4;
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        for (radius, height) in [(0.8, 0.0), (3.0, 0.4), (8.0, 0.0), (8.0, 1.5), (15.0, 2.0)] {
            let [radial, vertical] = galaxy.gradient(radius, height);
            let difference = |dr: f64, dz: f64| {
                (galaxy.value(radius + dr, height + dz) - galaxy.value(radius - dr, height - dz))
                    / (2.0 * STEP)
            };
            for (exact, approximate) in [
                (radial, difference(STEP, 0.0)),
                (vertical, difference(0.0, STEP)),
            ] {
                assert!(
                    (exact - approximate).abs() <= 1e-6 * radial.abs().max(1.0),
                    "{exact} against {approximate} at ({radius}, {height})"
                );
            }
            let [radial_curvature, vertical_curvature] = galaxy.curvatures(radius);
            let radial_difference = (galaxy.gradient(radius + STEP, 0.0)[0]
                - galaxy.gradient(radius - STEP, 0.0)[0])
                / (2.0 * STEP);
            let vertical_difference = galaxy.gradient(radius, STEP)[1] / STEP;
            for (exact, approximate) in [
                (radial_curvature, radial_difference),
                (vertical_curvature, vertical_difference),
            ] {
                assert!(
                    (exact - approximate).abs() <= 1e-5 * exact.abs(),
                    "{exact} against {approximate} at {radius}"
                );
            }
        }
    }

    /// The circular speed at the Sun is the one that sets the halo, and the speed of the halo
    /// is near that of the fit of Law and Majewski.
    #[test]
    fn the_model_turns_at_220_km_per_second_at_the_sun() {
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        assert!((galaxy.circular_speed(8.0) - 220.0).abs() < 1e-9);
        assert!((galaxy.halo.speed / 2.0_f64.sqrt() - 121.9).abs() < 2.0);
    }
}
