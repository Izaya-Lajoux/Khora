//! The distribution functions of the components of the first galaxy: f(J) of the actions,
//! documentation/reference/specification/galaxy.md, "The first galaxy".
//!
//! The model of Binney and Vasiliev, 2023, Self-consistent models of our Galaxy, MNRAS 520, 1832,
//! <https://arxiv.org/abs/2206.03523>, gives each of its four stellar discs an exponential
//! distribution function of the actions, its equations 1 to 4 in the version 1 of the preprint,
//! with the parameters that its table 3 fits to the data of Gaia. The thin disc of the model is
//! its young, middle-aged and old discs; the thick disc waits for tori that hold its orbits, which
//! rise beyond the 0.4 kpc that the tori of ADR 0037 hold
//! (documentation/logbook/2026-12-14-the-tori-in-three-dimensions.md).
//!
//! Actions are in kpc km/s and masses in solar masses, so that f is in M☉ (kpc km/s)⁻³, in the
//! units of the module `potential`.

use crate::torus::meridional::Actions;
use std::f64::consts::TAU;

/// How a model of a population declares its equilibrium (GALAXY-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Equilibrium {
    /// A function of the actions alone in a fixed potential. The actions are integrals of the
    /// motion, so the function is constant along every orbit, and the population that it describes
    /// is stationary: the theorem of Jeans, Binney and Tremaine, Galactic Dynamics, second
    /// edition, section 4.2.
    JeansTheorem,
}

/// A distribution function of the actions.
pub trait DistributionFunction {
    /// The equilibrium that the model declares.
    const EQUILIBRIUM: Equilibrium;

    /// f(J), in mass per cubed action: the mass in d³J d³θ is f(J) d³J d³θ.
    fn value(&self, actions: Actions) -> f64;

    /// The mass of the whole component, (2π)³ ∫ f(J) d³J.
    fn mass(&self) -> f64;
}

/// The exponential distribution function of a disc of Binney and Vasiliev, 2023, equations 1
/// to 4: with `J_v = |J_φ| + J_v0` and `J_d = |J_φ| + J_d0`,
///
/// - `f(J) = f_φ(J_φ) f_r(J_φ, J_r) f_z(J_φ, J_z)`, equation 2;
/// - `f_i = (J_v/J_φ0)^p_i / J_i0 × exp(−(J_v/J_φ0)^p_i J_i/J_i0)` for i = r, z, equation 3;
/// - `f_φ = M/(2π)³ × J_φ/J_φ0² × exp(−J_d/J_φ0)` for `J_φ > 0`, and zero otherwise, equation 4.
///
/// Each `f_i` integrates to one over `J_i` from zero, so the mass of the disc is
/// `M exp(−J_d0/J_φ0)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExponentialDisc {
    /// M, in solar masses: the normalisation of table 3.
    pub mass: f64,
    /// `J_φ0`, which sets the scale length.
    pub azimuthal_scale: f64,
    /// `J_r0`, which sets the radial dispersion.
    pub radial_scale: f64,
    /// `J_z0`, which sets the vertical dispersion.
    pub vertical_scale: f64,
    /// `p_r`, the gradient of the radial dispersion.
    pub radial_power: f64,
    /// `p_z`, the gradient of the vertical dispersion.
    pub vertical_power: f64,
    /// `J_d0`, in `J_d`.
    pub density_action: f64,
    /// `J_v0`, in `J_v`.
    pub dispersion_action: f64,
}

impl ExponentialDisc {
    /// The young disc, of age below 2 Gyr: table 3 of Binney and Vasiliev, 2023.
    pub const YOUNG: Self = Self {
        mass: 0.175e10,
        azimuthal_scale: 650.0,
        radial_scale: 10.0,
        vertical_scale: 0.65,
        radial_power: -0.7,
        vertical_power: -0.3,
        density_action: 10.0,
        dispersion_action: 100.0,
    };

    /// The middle-aged disc, from 2 to 6 Gyr: table 3 of Binney and Vasiliev, 2023.
    pub const MIDDLE: Self = Self {
        mass: 0.75e10,
        azimuthal_scale: 600.0,
        radial_scale: 17.0,
        vertical_scale: 2.8,
        radial_power: -0.35,
        vertical_power: -0.1,
        density_action: 10.0,
        dispersion_action: 700.0,
    };

    /// The old disc, beyond 6 Gyr: table 3 of Binney and Vasiliev, 2023.
    pub const OLD: Self = Self {
        mass: 1.0e10,
        azimuthal_scale: 550.0,
        radial_scale: 22.0,
        vertical_scale: 5.0,
        radial_power: -0.25,
        vertical_power: -0.1,
        density_action: 10.0,
        dispersion_action: 700.0,
    };

    /// `f_i` of equation 3.
    fn factor(&self, action: f64, scale: f64, power: f64, azimuthal: f64) -> f64 {
        let gradient =
            ((azimuthal.abs() + self.dispersion_action) / self.azimuthal_scale).powf(power);
        gradient / scale * (-gradient * action / scale).exp()
    }
}

impl DistributionFunction for ExponentialDisc {
    const EQUILIBRIUM: Equilibrium = Equilibrium::JeansTheorem;

    fn value(&self, actions: Actions) -> f64 {
        let azimuthal = actions.azimuthal;
        if azimuthal <= 0.0 {
            return 0.0;
        }
        let along_axis = self.mass / TAU.powi(3) * azimuthal / self.azimuthal_scale.powi(2)
            * (-(azimuthal + self.density_action) / self.azimuthal_scale).exp();
        along_axis
            * self.factor(
                actions.radial,
                self.radial_scale,
                self.radial_power,
                azimuthal,
            )
            * self.factor(
                actions.vertical,
                self.vertical_scale,
                self.vertical_power,
                azimuthal,
            )
    }

    fn mass(&self) -> f64 {
        self.mass * (-self.density_action / self.azimuthal_scale).exp()
    }
}

/// The thin disc of the first galaxy: the young, middle-aged and old discs of Binney and Vasiliev,
/// 2023, table 3.
pub const THIN_DISC: [ExponentialDisc; 3] = [
    ExponentialDisc::YOUNG,
    ExponentialDisc::MIDDLE,
    ExponentialDisc::OLD,
];

/// A population made of several components: the sum of their distribution functions, each in
/// equilibrium in the same potential.
impl<const N: usize> DistributionFunction for [ExponentialDisc; N] {
    const EQUILIBRIUM: Equilibrium = ExponentialDisc::EQUILIBRIUM;

    fn value(&self, actions: Actions) -> f64 {
        self.iter().map(|disc| disc.value(actions)).sum()
    }

    fn mass(&self) -> f64 {
        self.iter().map(DistributionFunction::mass).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The intervals of the rule of Simpson on each axis, and the reach of each axis in units of
    /// its scale, beyond which the exponentials leave less than 10⁻¹⁵.
    const INTERVALS: usize = 100;
    const REACH: f64 = 40.0;

    /// The nodes and the weights of the composite rule of Simpson over `0..=top`.
    fn simpson(top: f64) -> impl Iterator<Item = (f64, f64)> {
        let step = top / INTERVALS as f64;
        (0..=INTERVALS).map(move |j| {
            let weight = match j {
                0 | INTERVALS => 1.0,
                _ if j % 2 == 1 => 4.0,
                _ => 2.0,
            };
            (step * j as f64, weight * step / 3.0)
        })
    }

    /// (2π)³ ∫ f d³J, each action up to `REACH` times its scale, the scales of `J_r` and `J_z`
    /// divided by the factor `(J_v/J_φ0)^p_i` of their exponentials.
    fn integral(disc: &ExponentialDisc) -> f64 {
        let mut sum = 0.0;
        for (azimuthal, azimuthal_weight) in simpson(REACH * disc.azimuthal_scale) {
            let reach = |scale: f64, power: f64| {
                REACH * scale
                    / ((azimuthal + disc.dispersion_action) / disc.azimuthal_scale).powf(power)
            };
            for (radial, radial_weight) in simpson(reach(disc.radial_scale, disc.radial_power)) {
                let vertical_top = reach(disc.vertical_scale, disc.vertical_power);
                for (vertical, vertical_weight) in simpson(vertical_top) {
                    let actions = Actions {
                        radial,
                        vertical,
                        azimuthal,
                    };
                    sum += disc.value(actions) * azimuthal_weight * radial_weight * vertical_weight;
                }
            }
        }
        sum * TAU.powi(3)
    }

    /// The prefactors make each `f_i` integrate to one, so the mass of a disc is
    /// `M exp(−J_d0/J_φ0)`: the integral of f over the actions gives it, to the error of the
    /// rule of Simpson, h⁴/180 times the fourth derivative, about 10⁻⁴ at a step of 0.4 scale.
    #[test]
    fn each_disc_holds_the_mass_of_its_normalisation() {
        for disc in THIN_DISC {
            let (integral, mass) = (integral(&disc), disc.mass());
            println!("integral {integral:.6e} M☉ against {mass:.6e} M☉");
            assert!(
                (integral / mass - 1.0).abs() < 1e-3,
                "{integral} against {mass}"
            );
        }
        let total: f64 = THIN_DISC.iter().map(DistributionFunction::mass).sum();
        assert!((THIN_DISC.mass() - total).abs() <= 1e-12 * total);
    }

    /// The disc holds no counter-rotating star, and f falls with each action.
    #[test]
    fn the_function_vanishes_against_the_rotation_and_falls_with_each_action() {
        let at = |radial: f64, vertical: f64, azimuthal: f64| {
            THIN_DISC.value(Actions {
                radial,
                vertical,
                azimuthal,
            })
        };
        assert!(at(10.0, 1.0, -500.0) == 0.0 && at(10.0, 1.0, 0.0) == 0.0);
        assert!(at(10.0, 1.0, 1000.0) > at(20.0, 1.0, 1000.0));
        assert!(at(10.0, 1.0, 1000.0) > at(10.0, 2.0, 1000.0));
        assert!(at(10.0, 1.0, 3000.0) < at(10.0, 1.0, 1000.0));
    }
}
