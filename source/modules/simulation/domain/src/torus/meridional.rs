//! Tori of orbits in three dimensions, in an axisymmetric potential: ADR 0037, BACKLOG-44.
//!
//! A torus is built from launch conditions in the plane of the disc, as the grid of ADR 0037
//! gives them: a radius, an angular momentum `L_z` about the axis and a vertical speed, with no
//! radial speed. DOP853 integrates the motion in the meridional plane, R, z, `v_R`, `v_z`, with
//! the azimuth φ and the time t, in the time of Sundman `s`, `dt = R ds`, the time of the planar
//! tori; the effective potential holds `L_z²/2R²`.
//!
//! A regular orbit fills a torus, on which the time of Sundman advances two angles uniformly:
//! the radial anomaly `u = ω_R s` and the vertical anomaly `w = ω_z s`, both zero at the launch.
//! In the plane, `u` is the radial anomaly of the planar tori. The rates `ω` are the means of the
//! rates of two angles read from the state, and the series are fitted to the samples of the
//! orbit, both by weighted Birkhoff averages: such averages converge faster than any power of the
//! length of a quasi-periodic orbit, where plain averages converge as its inverse (Das et al.,
//! Quantitative quasiperiodicity, Nonlinearity 30, 2017, <https://arxiv.org/abs/1508.00062>).
//! Over a run of finite length, two harmonics whose gap of frequency is near a resonance share
//! their averages, so the coefficients, the means included, are those of the least squares under
//! the same weights, which `fit` solves from the averages. Four series in `(u, w)` then hold the
//! orbit:
//!
//! - `R(u, w) = Σ a cos(k u + m w)`, m even;
//! - `z(u, w) = Σ b sin(k u + m w)`, m odd;
//! - `θ_R(u, w) − u = Σ c sin(k u + m w)`, m even;
//! - `φ(u, w) − θ_φ = Σ d sin(k u + m w)`, m even;
//!
//! with the angles `θ_i = Ω_i t`, zero at the launch, and `θ_z − w = (Ω_z/Ω_R)(θ_R − u)`: the
//! two anomalies lag the angles by one shift along the orbit. The orbit is symmetric under the
//! reversal of time about its launch, which mirrors z, so R is even in `(u, w)` and the three
//! others are odd: cosines and sines suffice. The mirror `z → −z` shifts `w` by π, so z holds the
//! odd vertical harmonics only and the three others the even ones.
//!
//! At a vertical speed of zero the orbit stays in the plane: the vertical anomaly then follows
//! the vertical oscillation of vanishing amplitude about the planar orbit, and the torus is the
//! planar torus of the module `planar`, in any potential.
//!
//! A torus also carries its actions, the integrals of the momenta along the cycles of its angles,
//! which the distribution functions of the populations take (ADR 0037).

use super::{
    BinaryAngle, MOST_ITERATIONS, RELATIVE_TOLERANCE, increasing_root, integrate, state_at,
};
use crate::potential::Potential;
use ode_solvers::dop_shared::IntegrationError;
use ode_solvers::{System, Vector6};
use std::f64::consts::TAU;

/// The samples per radial period of the planar orbit of the same `L_z`, uniform in the time of
/// Sundman: eight times the size of the largest box of harmonics, which `thinned` divides for the
/// smaller boxes.
const SAMPLES_PER_PERIOD: usize = 768;
/// The radial periods of the planar orbit over which the averages run.
const PERIODS: usize = 128;
/// The samples at which the series are cut and the torus is compared with the orbit, spread
/// evenly over the integration.
const CHECKS: usize = 4096;
/// The sizes of the boxes of harmonics tried in turn: the largest frequency of a harmonic, in
/// units of `ω_R`.
const BOXES: [usize; 4] = [16, 32, 64, 96];
/// The largest |k| and |m| of a harmonic: the size of the tables of the evaluation.
const LARGEST_RADIAL: usize = 96;
const LARGEST_VERTICAL: usize = 48;
/// The radial periods of the epicycle within which the planar orbit must turn.
const TURN_HORIZON: f64 = 64.0;
/// The largest order |`n_R`| + |`n_z`| of the resonances that `resonance` searches: 8 holds
/// 5:2, `5 Ω_R − 2 Ω_z`, of order 7, near which the planar orbits of large eccentricity of the
/// model turn.
const RESONANCE_ORDER: i32 = 8;
/// The largest drift of the frequencies between the two halves of the integration, relative: a
/// drift δ moves the angles of the two halves apart by about `2π PERIODS δ` radians over the
/// run, so at one radian no torus holds the orbit within any tolerance below one, in units of
/// the mean radius or radians. ADR 0037 finds the orbits without a torus by this drift.
const DRIFT_LIMIT: f64 = 1.0 / (TAU * PERIODS as f64);
/// The halvings of the tolerance of the series over which the residual must halve. The terms of
/// a series come in groups as the tolerance falls, so the residual of a torus can stand still
/// over a few halvings: on the planar orbit of e = 0.9, it falls from 3.5 × 10⁻⁷ to 2.0 × 10⁻⁷
/// over two, and to 4.7 × 10⁻⁸ over four.
const STALL_HALVINGS: usize = 4;
/// The most steps of the conjugate gradients of a fit, and the share of the norm of the averages
/// below which the residual of the normal equations stops them.
const GRADIENT_STEPS: usize = 64;
const GRADIENT_TOLERANCE: f64 = 1e-13;
/// The refinements of the frequencies, and the largest box that they take.
const REFINEMENTS: usize = 2;
const REFINEMENT_BOX: usize = 32;

/// The state of the orbit in the time of Sundman: R, z, `v_R`, `v_z`, φ, t.
type State = Vector6<f64>;

/// A launch in the plane of the disc, at a turning point of the radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub radius: f64,
    pub angular_momentum: f64,
    pub vertical_speed: f64,
}

/// The frequencies of a torus, in radians per unit of time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frequencies {
    pub radial: f64,
    pub vertical: f64,
    pub azimuthal: f64,
}

/// The actions of a torus, in the unit of the angular momentum: kpc km/s in the potentials of the
/// model of the first galaxy.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Actions {
    /// `J_r`.
    pub radial: f64,
    /// `J_z`.
    pub vertical: f64,
    /// `J_φ`, the angular momentum `L_z`.
    pub azimuthal: f64,
}

/// The three angles of a torus, all zero at its launch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Angles {
    pub radial: BinaryAngle,
    pub vertical: BinaryAngle,
    pub azimuthal: BinaryAngle,
}

impl Angles {
    /// The angles after `ticks` ticks at `rates` per tick.
    #[must_use]
    pub const fn advanced(self, rates: Self, ticks: u64) -> Self {
        Self {
            radial: self.radial.advanced(rates.radial, ticks),
            vertical: self.vertical.advanced(rates.vertical, ticks),
            azimuthal: self.azimuthal.advanced(rates.azimuthal, ticks),
        }
    }
}

/// A position and a velocity in Cartesian coordinates, z along the axis of symmetry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSpacePoint {
    pub position: [f64; 3],
    pub velocity: [f64; 3],
}

/// The largest gaps between a torus and the integration that built it, over its checks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Residual {
    /// In units of the mean radius, the mean of the extreme radii of the orbit.
    pub position: f64,
    /// In units of the circular speed at the mean radius.
    pub velocity: f64,
}

/// The terms that a series keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    pub terms: usize,
    /// The terms in both anomalies, k ≠ 0 and m ≠ 0.
    pub cross_terms: usize,
    /// The largest |k|.
    pub radial: usize,
    /// The largest |m|.
    pub vertical: usize,
}

/// The terms of each series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harmonics {
    pub radius: Shape,
    pub height: Shape,
    pub radial_angle: Shape,
    pub azimuth: Shape,
}

/// The nearest resonance `n·Ω = 0` to a pair of frequencies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resonance {
    /// |`n_R` `Ω_R` + `n_z` `Ω_z`| / `Ω_R`.
    pub distance: f64,
    /// (`n_R`, `n_z`).
    pub harmonic: [i32; 2],
}

/// Why a torus cannot be built.
#[derive(Debug)]
pub enum BuildError {
    /// The orbit in the plane is circular, so its radius has no anomaly.
    NoTurningPoint,
    /// DOP853 failed.
    Integration(IntegrationError),
    /// The series need more harmonics than the largest box holds to keep the residual within
    /// the tolerance.
    TooManyHarmonics,
    /// The frequencies of the two halves of the integration drift apart by more than
    /// `DRIFT_LIMIT`: the orbit fills no torus over the run.
    Irregular,
    /// More harmonics stop bringing the torus nearer its orbit: the residual does not halve
    /// over `STALL_HALVINGS` halvings of the tolerance of the series, or the gap of the series
    /// of a box does not halve over two enlargements of the box.
    Stalled,
}

impl From<IntegrationError> for BuildError {
    fn from(error: IntegrationError) -> Self {
        Self::Integration(error)
    }
}

/// The frequencies of the orbit of `launch`.
pub fn frequencies(potential: &impl Potential, launch: Launch) -> Result<Frequencies, BuildError> {
    let mut orbit = Orbit::integrate(potential, launch)?;
    orbit.refine(BOXES[0]);
    Ok(orbit.frequencies)
}

/// The nearest resonance of order 1 to `RESONANCE_ORDER`, |`n_R`| + |`n_z`|, to the radial and
/// vertical frequencies, `n_z` even. In a potential even in z, the mirror `z → −z` shifts the
/// vertical angle by π and leaves the Hamiltonian unchanged, so its expansion in the angles holds
/// the even vertical harmonics alone: only they can resonate (the series of R, `θ_R − u` and
/// `φ − θ_φ` hold the even m alone for the same reason). A harmonic and its opposite give the same
/// distance; the one returned has `n_R` > 0, or `n_R` = 0 and `n_z` > 0.
pub fn resonance(frequencies: Frequencies) -> Resonance {
    let mut nearest = Resonance {
        distance: f64::INFINITY,
        harmonic: [0, 0],
    };
    for radial in 0..=RESONANCE_ORDER {
        let reach = RESONANCE_ORDER - radial;
        for vertical in -reach..=reach {
            if (radial == 0 && vertical <= 0) || vertical % 2 != 0 {
                continue;
            }
            let distance = f64::from(radial)
                .mul_add(
                    frequencies.radial,
                    f64::from(vertical) * frequencies.vertical,
                )
                .abs()
                / frequencies.radial;
            if distance < nearest.distance {
                nearest = Resonance {
                    distance,
                    harmonic: [radial, vertical],
                };
            }
        }
    }
    nearest
}

/// A torus in three dimensions: its frequencies and its four series in the two anomalies.
#[derive(Clone, Debug, PartialEq)]
pub struct Torus {
    angular_momentum: f64,
    energy: f64,
    mean_radius: f64,
    frequencies: Frequencies,
    radius: Series,
    height: Series,
    radial_angle: Series,
    azimuth: Series,
    residual: Residual,
    actions: Actions,
    /// The size of the box of harmonics from which the series come.
    size: usize,
    /// The largest |k| and |m| of the four series, up to which an evaluation turns its tables.
    largest: (usize, usize),
}

impl Torus {
    /// The torus of the orbit of `launch`, whose residual stays within `tolerance`: in units of
    /// the mean radius for the position, of the circular speed at the mean radius for the
    /// velocity. Each series keeps the fewest terms that hold it, in its value and in its
    /// derivative along the orbit, within a tolerance of its own at every check: in units of
    /// the mean radius for R and z, in radians for the angles.
    pub fn build(
        potential: &impl Potential,
        launch: Launch,
        tolerance: f64,
    ) -> Result<Self, BuildError> {
        Orbit::integrate(potential, launch)?.torus(tolerance)
    }

    /// The torus of the orbit of `launch` at the first of the `tolerances` that it reaches, from
    /// one integration of the orbit, as the ladder of the logbook of 2026-12-14 tries them; the
    /// error of the last tolerance if it reaches none.
    pub fn build_at_first_reached(
        potential: &impl Potential,
        launch: Launch,
        tolerances: &[f64],
    ) -> Result<Self, BuildError> {
        let mut orbit = Orbit::integrate(potential, launch)?;
        let mut refused = BuildError::TooManyHarmonics;
        for &tolerance in tolerances {
            match orbit.torus(tolerance) {
                Ok(torus) => return Ok(torus),
                Err(error) => refused = error,
            }
        }
        Err(refused)
    }

    pub const fn angular_momentum(&self) -> f64 {
        self.angular_momentum
    }

    /// The energy per unit mass of the launch.
    pub const fn energy(&self) -> f64 {
        self.energy
    }

    /// The mean of the extreme radii of the orbit.
    pub const fn mean_radius(&self) -> f64 {
        self.mean_radius
    }

    pub const fn frequencies(&self) -> Frequencies {
        self.frequencies
    }

    pub const fn residual(&self) -> Residual {
        self.residual
    }

    pub const fn actions(&self) -> Actions {
        self.actions
    }

    pub fn harmonics(&self) -> Harmonics {
        Harmonics {
            radius: self.radius.shape(),
            height: self.height.shape(),
            radial_angle: self.radial_angle.shape(),
            azimuth: self.azimuth.shape(),
        }
    }

    /// The angles that the torus advances in one tick of `tick` units of time.
    pub fn rates(&self, tick: f64) -> Angles {
        Angles {
            radial: BinaryAngle::from_radians(self.frequencies.radial * tick),
            vertical: BinaryAngle::from_radians(self.frequencies.vertical * tick),
            azimuthal: BinaryAngle::from_radians(self.frequencies.azimuthal * tick),
        }
    }

    /// The position and the velocity at `angles`.
    pub fn evaluate(&self, angles: Angles) -> PhaseSpacePoint {
        self.evaluate_radians(
            angles.radial.radians(),
            angles.vertical.radians(),
            angles.azimuthal.radians(),
        )
    }

    /// The anomalies lag the angles by one shift x along the orbit, `u = θ_R + x` and
    /// `w = θ_z + x Ω_z/Ω_R`, with `x + (θ_R − u)(u, w) = 0`: one equation, which increases in x
    /// with the slope `dθ_R/du` along the orbit, `σ = 1 + ∂_u c + (Ω_z/Ω_R) ∂_w c`. The series
    /// of `θ_R − u` stays within the sum of its |c|, which brackets the root, as in Kepler's
    /// equation. The velocity comes from the series, v = Σᵢ Ωᵢ ∂x/∂θᵢ (ADR 0037): the derivative
    /// of each series along the orbit, `Ω_R (∂_u + (Ω_z/Ω_R) ∂_w)`, over σ.
    fn evaluate_radians(&self, radial: f64, vertical: f64, azimuthal: f64) -> PhaseSpacePoint {
        let ratio = self.frequencies.vertical / self.frequencies.radial;
        let reach = self.radial_angle.reach();
        let shift = increasing_root(
            |x| {
                let phases = Phases::up_to(radial + x, vertical + ratio * x, self.largest);
                let [value, along_u, along_w] = self.radial_angle.evaluate(&phases);
                (x + value, 1.0 + along_u + ratio * along_w)
            },
            0.0,
            (-reach, reach),
        );
        let phases = Phases::up_to(radial + shift, vertical + ratio * shift, self.largest);
        let along = |[value, along_u, along_w]: [f64; 3]| (value, along_u + ratio * along_w);
        let (_, delay_slope) = along(self.radial_angle.evaluate(&phases));
        let (radius, radius_slope) = along(self.radius.evaluate(&phases));
        let (height, height_slope) = along(self.height.evaluate(&phases));
        let (twist, twist_slope) = along(self.azimuth.evaluate(&phases));
        let scale = self.frequencies.radial / (1.0 + delay_slope);
        let radial_velocity = scale * radius_slope;
        let tangential_velocity = radius * (self.frequencies.azimuthal + scale * twist_slope);
        let (sin, cos) = (azimuthal + twist).sin_cos();
        PhaseSpacePoint {
            position: [radius * cos, radius * sin, height],
            velocity: [
                radial_velocity * cos - tangential_velocity * sin,
                radial_velocity * sin + tangential_velocity * cos,
                scale * height_slope,
            ],
        }
    }

    /// The actions, `J_i = (1/2π) ∮ p·dx` along the cycle of `θ_i` with the other angles fixed:
    /// Binney and Tremaine, Galactic Dynamics, second edition, section 3.5. The form `p·dx` is
    /// closed on the torus, so the integral depends only on the class of the cycle, and the cycle
    /// of u at fixed w and `θ_φ` is that of `θ_R`: along it `θ_R` gains 2π, while `θ_z` and the
    /// shift x along the orbit come back. On it, φ − `θ_φ` comes back too, so `L_z dφ` adds
    /// nothing, and `J_r = (1/2π) ∮ (p_R ∂R/∂u + p_z ∂z/∂u) du`; likewise `J_z` along w at fixed
    /// u. Every cycle of a class gives the same integral, so each is averaged over the other
    /// anomaly as well. The integrand is smooth and periodic, so the rule of the trapezoids
    /// converges on it spectrally, faster than any power of the number of nodes; its products
    /// of two series carry twice their largest harmonic, and its quotient by the series of the
    /// delay, which stays near one, a tail that falls geometrically beyond, so the nodes number
    /// four times that harmonic, plus sixteen. In the plane, z and its momentum vanish, and so
    /// does `J_z`. `J_φ = L_z`.
    fn loop_actions(&self) -> Actions {
        const MARGIN: usize = 16;
        let ratio = self.frequencies.vertical / self.frequencies.radial;
        let (largest_radial, largest_vertical) = self.largest;
        let radial_nodes = 4 * largest_radial + MARGIN;
        let vertical_nodes = if self.height.terms.is_empty() {
            1
        } else {
            4 * largest_vertical + MARGIN
        };
        let (mut radial, mut vertical) = (0.0, 0.0);
        for i in 0..radial_nodes {
            let u = TAU * i as f64 / radial_nodes as f64;
            for j in 0..vertical_nodes {
                let w = TAU * j as f64 / vertical_nodes as f64;
                let phases = Phases::up_to(u, w, self.largest);
                let [_, delay_u, delay_w] = self.radial_angle.evaluate(&phases);
                let [_, radius_u, radius_w] = self.radius.evaluate(&phases);
                let [_, height_u, height_w] = self.height.evaluate(&phases);
                let scale = self.frequencies.radial / (1.0 + delay_u + ratio * delay_w);
                let radial_momentum = scale * (radius_u + ratio * radius_w);
                let vertical_momentum = scale * (height_u + ratio * height_w);
                radial += radial_momentum * radius_u + vertical_momentum * height_u;
                vertical += radial_momentum * radius_w + vertical_momentum * height_w;
            }
        }
        let nodes = (radial_nodes * vertical_nodes) as f64;
        Actions {
            radial: radial / nodes,
            vertical: vertical / nodes,
            azimuthal: self.angular_momentum,
        }
    }
}

/// A Fourier series in the two anomalies, in cosines or in sines.
#[derive(Clone, Debug, PartialEq)]
struct Series {
    kind: Kind,
    terms: Vec<Term>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Cosine,
    Sine,
}

/// The harmonics m that a series holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Parity {
    Even,
    Odd,
}

/// The coefficient of `cos(k u + m w)` or `sin(k u + m w)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Term {
    radial: i32,
    vertical: i32,
    coefficient: f64,
}

/// The cosine and the sine of `k u + m w`, from the tables of the cosines and sines of the
/// multiples of u and of w.
fn phase((k, m): (i32, i32), radial: &[(f64, f64)], vertical: &[(f64, f64)]) -> (f64, f64) {
    let (cos_k, sin_k) = radial[k.unsigned_abs() as usize];
    let (cos_m, sin_m) = vertical[m.unsigned_abs() as usize];
    let sin_m = if m < 0 { -sin_m } else { sin_m };
    (cos_k * cos_m - sin_k * sin_m, sin_k * cos_m + cos_k * sin_m)
}

impl Term {
    fn phase(self, radial: &[(f64, f64)], vertical: &[(f64, f64)]) -> (f64, f64) {
        phase((self.radial, self.vertical), radial, vertical)
    }

    /// The value and the derivative in the phase of the term.
    fn value(self, kind: Kind, (cos, sin): (f64, f64)) -> (f64, f64) {
        match kind {
            Kind::Cosine => (self.coefficient * cos, -self.coefficient * sin),
            Kind::Sine => (self.coefficient * sin, self.coefficient * cos),
        }
    }
}

/// The cosines and the sines of the multiples of the two anomalies, each from the last by a
/// rotation, as `harmonics` gives them.
struct Phases {
    radial: [(f64, f64); LARGEST_RADIAL + 1],
    vertical: [(f64, f64); LARGEST_VERTICAL + 1],
}

impl Phases {
    fn new(u: f64, w: f64) -> Self {
        Self::up_to(u, w, (LARGEST_RADIAL, LARGEST_VERTICAL))
    }

    /// The tables up to the largest |k| and |m| that a torus holds, the rest left at zero turn.
    fn up_to(u: f64, w: f64, (radial, vertical): (usize, usize)) -> Self {
        let mut phases = Self {
            radial: [(1.0, 0.0); LARGEST_RADIAL + 1],
            vertical: [(1.0, 0.0); LARGEST_VERTICAL + 1],
        };
        multiples(u, &mut phases.radial[..=radial]);
        multiples(w, &mut phases.vertical[..=vertical]);
        phases
    }
}

/// cos and sin of 0, x, 2x, … into `table`, each from the last by a rotation through x.
fn multiples(x: f64, table: &mut [(f64, f64)]) {
    let (sin, cos) = x.sin_cos();
    for k in 1..table.len() {
        let (cos_k, sin_k) = table[k - 1];
        table[k] = (cos_k * cos - sin_k * sin, sin_k * cos + cos_k * sin);
    }
}

impl Series {
    /// The value and its derivatives in u and in w.
    fn evaluate(&self, phases: &Phases) -> [f64; 3] {
        self.terms
            .iter()
            .fold([0.0; 3], |[value, along_u, along_w], term| {
                let (term_value, slope) =
                    term.value(self.kind, term.phase(&phases.radial, &phases.vertical));
                [
                    value + term_value,
                    along_u + f64::from(term.radial) * slope,
                    along_w + f64::from(term.vertical) * slope,
                ]
            })
    }

    /// The largest value of the series: the sum of its |coefficients|.
    fn reach(&self) -> f64 {
        self.terms.iter().map(|term| term.coefficient.abs()).sum()
    }

    fn shape(&self) -> Shape {
        self.terms
            .iter()
            .fold(Shape::default(), |shape, term| Shape {
                terms: shape.terms + 1,
                cross_terms: shape.cross_terms
                    + usize::from(term.radial != 0 && term.vertical != 0),
                radial: shape.radial.max(term.radial.unsigned_abs() as usize),
                vertical: shape.vertical.max(term.vertical.unsigned_abs() as usize),
            })
    }

    fn scaled(mut self, scale: f64) -> Self {
        for term in &mut self.terms {
            term.coefficient *= scale;
        }
        self
    }
}

/// The equations of the meridional motion in the time of Sundman, `dt = R ds`, for the state R,
/// z, `v_R`, `v_z`, φ, t: `dR/ds = R v_R`, `dz/ds = R v_z`, `dv_R/ds = R (L²/R³ − ∂Φ/∂R)`,
/// `dv_z/ds = −R ∂Φ/∂z`, `dφ/ds = L/R`, `dt/ds = R`.
struct Meridional<'a, P> {
    potential: &'a P,
    angular_momentum: f64,
    /// Whether z is the vertical oscillation of vanishing amplitude about the planar orbit,
    /// `d²z/dt² = −∂²Φ/∂z²(R, 0) z`, which leaves R in the plane.
    linear: bool,
    /// Whether the integration stops at the first step past the next turning point.
    stop_at_turn: bool,
    /// The radial acceleration at the launch, whose sign `v_R` keeps until the turn.
    launch_acceleration: f64,
}

// By hand, since a derive would ask `P: Copy`, and the system holds a reference to P.
impl<P> Clone for Meridional<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for Meridional<'_, P> {}

impl<P: Potential> Meridional<'_, P> {
    /// The radial and vertical accelerations.
    fn accelerations(&self, state: &State) -> [f64; 2] {
        let (radius, height) = (state[0], state[1]);
        let centrifugal = self.angular_momentum * self.angular_momentum / radius.powi(3);
        if self.linear {
            let [radial, _] = self.potential.gradient(radius, 0.0);
            let [_, vertical] = self.potential.curvatures(radius);
            [centrifugal - radial, -vertical * height]
        } else {
            let [radial, vertical] = self.potential.gradient(radius, height);
            [centrifugal - radial, -vertical]
        }
    }
}

impl<P: Potential> System<f64, State> for Meridional<'_, P> {
    fn system(&self, _s: f64, y: &State, dy: &mut State) {
        let radius = y[0];
        let [radial, vertical] = self.accelerations(y);
        dy[0] = radius * y[2];
        dy[1] = radius * y[3];
        dy[2] = radius * radial;
        dy[3] = radius * vertical;
        dy[4] = self.angular_momentum / radius;
        dy[5] = radius;
    }

    fn solout(&mut self, _s: f64, y: &State, _dy: &State) -> bool {
        self.stop_at_turn && y[2] * self.launch_acceleration < 0.0
    }
}

/// Every n-th of `values`, n the size of the largest box over `size`: the fits of the box of
/// `size` read at least `8 size` samples per radial period, at least twice the largest frequency
/// of the product of a value and a harmonic of the box, so that their averages do not alias.
fn thinned(values: &[f64], size: usize) -> Vec<f64> {
    values
        .iter()
        .step_by((BOXES[BOXES.len() - 1] / size).max(1))
        .copied()
        .collect()
}

/// The weight of the weighted Birkhoff average at the fraction x of the run,
/// `exp(−1/(x (1 − x)))`, which vanishes with all its derivatives at both ends: Das et al.,
/// equation 1.7.
fn bump(x: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        0.0
    } else {
        (-1.0 / (x * (1.0 - x))).exp()
    }
}

/// The weights of the weighted Birkhoff average over `count` samples, their sum one.
fn birkhoff_weights(count: usize) -> Vec<f64> {
    let last = (count - 1) as f64;
    let weights: Vec<f64> = (0..count).map(|j| bump(j as f64 / last)).collect();
    let sum: f64 = weights.iter().sum();
    weights.into_iter().map(|weight| weight / sum).collect()
}

fn birkhoff_average(values: &[f64]) -> f64 {
    birkhoff_weights(values.len())
        .iter()
        .zip(values)
        .map(|(weight, value)| weight * value)
        .sum()
}

/// The harmonics (k, m) of the box of size K, with the vertical harmonics of `parity`: those
/// whose frequency `|k| ω_R + |m| ω_z` is at most `K ω_R`, `ratio` being `ω_z/ω_R`. A harmonic
/// and its opposite are one term: k > 0, or k = 0 and m ≥ 0. Bounding the frequency rather than
/// k and m apart keeps out of the box the pairs of harmonics whose gap of frequency is near a
/// resonance, `k ω_R + m ω_z ≈ 0` with large k and m, which an integration of finite length
/// cannot tell apart.
fn diamond(size: usize, ratio: f64, parity: Parity) -> Vec<(i32, i32)> {
    let largest_radial = size.min(LARGEST_RADIAL) as i32;
    let largest_vertical = LARGEST_VERTICAL as i32;
    let mut box_harmonics = Vec::new();
    for k in 0..=largest_radial {
        for m in -largest_vertical..=largest_vertical {
            let within = f64::from(k) + ratio * f64::from(m.abs()) <= size as f64;
            let even = m % 2 == 0;
            if within && (k > 0 || m >= 0) && even == (parity == Parity::Even) {
                box_harmonics.push((k, m));
            }
        }
    }
    box_harmonics
}

/// The weighted sums `Σ weight × value × φ` over the samples of each function φ of the
/// `harmonics`, `cos(k first + m second)` or `sin(k first + m second)` as `kind` says.
fn analysis(
    (first, second): (&[f64], &[f64]),
    weights: &[f64],
    values: &[f64],
    kind: Kind,
    harmonics: &[(i32, i32)],
) -> Vec<f64> {
    let mut sums = vec![0.0; harmonics.len()];
    let mut radial = [(1.0, 0.0); LARGEST_RADIAL + 1];
    let mut vertical = [(1.0, 0.0); LARGEST_VERTICAL + 1];
    for (((u, w), weight), value) in first.iter().zip(second).zip(weights).zip(values) {
        multiples(*u, &mut radial);
        multiples(*w, &mut vertical);
        let scale = weight * value;
        for (&(k, m), sum) in harmonics.iter().zip(&mut sums) {
            let (cos, sin) = phase((k, m), &radial, &vertical);
            *sum += scale * if kind == Kind::Cosine { cos } else { sin };
        }
    }
    sums
}

/// The values at the samples of the series of the `harmonics` with the `coefficients`.
fn synthesis(
    (first, second): (&[f64], &[f64]),
    coefficients: &[f64],
    kind: Kind,
    harmonics: &[(i32, i32)],
) -> Vec<f64> {
    let mut radial = [(1.0, 0.0); LARGEST_RADIAL + 1];
    let mut vertical = [(1.0, 0.0); LARGEST_VERTICAL + 1];
    first
        .iter()
        .zip(second)
        .map(|(u, w)| {
            multiples(*u, &mut radial);
            multiples(*w, &mut vertical);
            harmonics
                .iter()
                .zip(coefficients)
                .map(|(&(k, m), coefficient)| {
                    let (cos, sin) = phase((k, m), &radial, &vertical);
                    coefficient * if kind == Kind::Cosine { cos } else { sin }
                })
                .sum()
        })
        .collect()
}

/// The coefficients of a function on the torus in two angular coordinates for the `harmonics`,
/// from its `values` at samples where the coordinates are `first` and `second`, `weights` holding
/// the weights of the weighted Birkhoff average times the Jacobian of the coordinates against
/// the uniform anomalies.
///
/// The weighted Birkhoff average of the value times a harmonic is its coefficient, up to a leak:
/// over a finite run, the average also takes a share of each other harmonic, the transform of
/// the weights at the gap of their frequencies. That share falls faster than any power of the
/// gap, but two harmonics whose gap is near a resonance, `k ω_R + m ω_z` small, share much. The
/// coefficients are therefore those of the weighted least squares, whose normal equations
/// `G c = b` hold the Gram matrix of the harmonics under the weights and their averages; G is
/// symmetric and positive, and the method of conjugate gradients solves them from the averages,
/// with one analysis and one synthesis per step: Golub and Van Loan, Matrix Computations, fourth
/// edition, section 11.3.
fn fit(
    coordinates: (&[f64], &[f64]),
    weights: &[f64],
    values: &[f64],
    kind: Kind,
    harmonics: &[(i32, i32)],
) -> Vec<Term> {
    let harmonics: Vec<(i32, i32)> = harmonics
        .iter()
        .copied()
        .filter(|&harmonic| kind == Kind::Cosine || harmonic != (0, 0))
        .collect();
    let gram = |direction: &[f64]| {
        let model = synthesis(coordinates, direction, kind, &harmonics);
        analysis(coordinates, weights, &model, kind, &harmonics)
    };
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let averages = analysis(coordinates, weights, values, kind, &harmonics);
    // The weighted Birkhoff averages, which hold the harmonics alone, start the iteration.
    let mut coefficients: Vec<f64> = averages
        .iter()
        .zip(&harmonics)
        .map(|(sum, &harmonic)| if harmonic == (0, 0) { *sum } else { 2.0 * sum })
        .collect();
    let applied = gram(&coefficients);
    let mut residual: Vec<f64> = averages.iter().zip(&applied).map(|(b, a)| b - a).collect();
    let mut direction = residual.clone();
    let mut squared = dot(&residual, &residual);
    let floor = GRADIENT_TOLERANCE * GRADIENT_TOLERANCE * dot(&averages, &averages);
    for _ in 0..GRADIENT_STEPS {
        if squared <= floor {
            break;
        }
        let applied = gram(&direction);
        let step = squared / dot(&direction, &applied);
        for ((coefficient, residue), (along, applied)) in coefficients
            .iter_mut()
            .zip(&mut residual)
            .zip(direction.iter().zip(&applied))
        {
            *coefficient += step * along;
            *residue -= step * applied;
        }
        let next = dot(&residual, &residual);
        for (along, residue) in direction.iter_mut().zip(&residual) {
            *along = residue + next / squared * *along;
        }
        squared = next;
    }
    harmonics
        .iter()
        .zip(coefficients)
        .map(|(&(radial, vertical), coefficient)| Term {
            radial,
            vertical,
            coefficient,
        })
        .collect()
}

/// The samples at which a series is cut and compared: the two coordinates, the ratio of the rate
/// of the second to that of the first along the orbit, and the tables of the cosines and the
/// sines of their multiples.
struct Checks {
    ratios: Vec<f64>,
    radial: Vec<[(f64, f64); LARGEST_RADIAL + 1]>,
    vertical: Vec<[(f64, f64); LARGEST_VERTICAL + 1]>,
}

impl Checks {
    fn new(first: &[f64], second: &[f64], ratios: Vec<f64>) -> Self {
        let phases: Vec<Phases> = first
            .iter()
            .zip(second)
            .map(|(u, w)| Phases::new(*u, *w))
            .collect();
        Self {
            ratios,
            radial: phases.iter().map(|phases| phases.radial).collect(),
            vertical: phases.iter().map(|phases| phases.vertical).collect(),
        }
    }

    /// The largest gaps of the value and of the derivative along the orbit, over the rate of the
    /// first coordinate, between the `target` and the series of `terms`.
    fn gaps(&self, kind: Kind, terms: &[Term], target: &Target) -> (f64, f64) {
        let mut gaps = target.clone();
        for term in terms {
            self.subtract(kind, *term, &mut gaps);
        }
        gaps.largest()
    }

    fn subtract(&self, kind: Kind, term: Term, gaps: &mut Target) {
        for (j, (value, slope)) in gaps.values.iter_mut().zip(&mut gaps.slopes).enumerate() {
            let (term_value, term_slope) =
                term.value(kind, term.phase(&self.radial[j], &self.vertical[j]));
            *value -= term_value;
            *slope -=
                (f64::from(term.radial) + f64::from(term.vertical) * self.ratios[j]) * term_slope;
        }
    }

    /// The fewest of the `candidates`, the largest first, whose series stays within
    /// `tolerance` of the `target` at every check, in its value and in its derivative along the
    /// orbit, from which the velocity comes. A term weighs its coefficient times its derivative
    /// along the orbit, or its coefficient alone where that is smaller.
    fn cut(
        &self,
        kind: Kind,
        candidates: &[Term],
        target: &Target,
        tolerance: f64,
    ) -> Option<Vec<Term>> {
        let ratio = self.ratios.iter().sum::<f64>() / self.ratios.len() as f64;
        let weight = |term: &Term| {
            let rate = f64::from(term.radial) + f64::from(term.vertical) * ratio;
            term.coefficient.abs() * rate.abs().max(1.0)
        };
        let mut sorted = candidates.to_vec();
        sorted.sort_by(|one, other| weight(other).total_cmp(&weight(one)));
        let mut gaps = target.clone();
        let within = |gaps: &Target| {
            let (value, slope) = gaps.largest();
            value <= tolerance && slope <= tolerance
        };
        if within(&gaps) {
            return Some(Vec::new());
        }
        for (count, term) in sorted.iter().enumerate() {
            self.subtract(kind, *term, &mut gaps);
            if within(&gaps) {
                sorted.truncate(count + 1);
                return Some(sorted);
            }
        }
        None
    }
}

/// The values of a function on the torus at the checks, and its derivatives along the orbit
/// over the rate of the first coordinate, which the equations of the orbit give.
#[derive(Clone)]
struct Target {
    values: Vec<f64>,
    slopes: Vec<f64>,
}

impl Target {
    fn largest(&self) -> (f64, f64) {
        let largest = |values: &[f64]| values.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        (largest(&self.values), largest(&self.slopes))
    }
}

/// An orbit integrated from its launch, sampled uniformly in the time of Sundman, with its
/// frequencies.
struct Orbit {
    launch: Launch,
    energy: f64,
    /// The extreme radii.
    radii: [f64; 2],
    /// The circular speed at the mean radius, the unit of the residual in velocity.
    circular_speed: f64,
    sundman: Vec<f64>,
    states: Vec<State>,
    /// `ω_R` and `ω_z`, the rates of the anomalies in the time of Sundman.
    rates: [f64; 2],
    /// The mean of `dt/ds` in the time of Sundman.
    time_per_sundman: f64,
    frequencies: Frequencies,
    /// The rates in the time of Sundman of the two angles that measure `ω`, at each sample.
    angle_rates: [Vec<f64>; 2],
}

impl Orbit {
    fn integrate(potential: &impl Potential, launch: Launch) -> Result<Self, BuildError> {
        let linear = launch.vertical_speed == 0.0;
        let start = State::new(
            launch.radius,
            0.0,
            0.0,
            if linear { 1.0 } else { launch.vertical_speed },
            0.0,
            0.0,
        );
        let period = sundman_period(potential, launch)?;
        let system = Meridional {
            potential,
            angular_momentum: launch.angular_momentum,
            linear,
            stop_at_turn: false,
            launch_acceleration: 0.0,
        };
        let (sundman, states) = integrate(
            system,
            start,
            0.0,
            PERIODS as f64 * period,
            Some(period / SAMPLES_PER_PERIOD as f64),
        )?;
        let radii = states.iter().fold([f64::INFINITY, 0.0], |[low, high], s| {
            [low.min(s[0]), high.max(s[0])]
        });
        let mean_radius = f64::midpoint(radii[0], radii[1]);
        // The two angles whose rates average to ω: that of R − R̄ against v_R/κ about the mean
        // radius, and that of z against v_z/ν, both scaled at the mean radius; the vertical one
        // advances at every step, since z ∂Φ/∂z ≥ 0 in a potential even in z.
        let radial_scale = potential.epicyclic_frequency(mean_radius);
        let vertical_scale = potential.vertical_frequency(mean_radius);
        let angle_rates: [Vec<f64>; 2] = [
            states
                .iter()
                .map(|state| {
                    let (x, y) = (mean_radius - state[0], state[2] / radial_scale);
                    let along_x = -state[0] * state[2];
                    let along_y = state[0] * system.accelerations(state)[0] / radial_scale;
                    (x * along_y - y * along_x) / x.mul_add(x, y * y)
                })
                .collect(),
            states
                .iter()
                .map(|state| {
                    let (height, speed) = (state[1], state[3]);
                    let vertical = system.accelerations(state)[1];
                    vertical_scale * state[0] * speed.mul_add(speed, -height * vertical)
                        / (vertical_scale * height).mul_add(vertical_scale * height, speed * speed)
                })
                .collect(),
        ];
        let radii_series: Vec<f64> = states.iter().map(|state| state[0]).collect();
        let [radial, vertical, time_per_sundman] = [
            birkhoff_average(&angle_rates[0]),
            birkhoff_average(&angle_rates[1]),
            birkhoff_average(&radii_series),
        ];
        let azimuthal_rates: Vec<f64> = states
            .iter()
            .map(|state| launch.angular_momentum / state[0])
            .collect();
        let frequencies = Frequencies {
            radial: radial / time_per_sundman,
            vertical: vertical / time_per_sundman,
            azimuthal: birkhoff_average(&azimuthal_rates) / time_per_sundman,
        };
        let energy =
            0.5 * (launch.angular_momentum / launch.radius).mul_add(
                launch.angular_momentum / launch.radius,
                launch.vertical_speed.powi(2),
            ) + potential.value(launch.radius, 0.0);
        Ok(Self {
            launch,
            energy,
            radii,
            circular_speed: potential.circular_speed(mean_radius),
            sundman,
            states,
            rates: [radial, vertical],
            time_per_sundman,
            frequencies,
            angle_rates,
        })
    }

    fn mean_radius(&self) -> f64 {
        f64::midpoint(self.radii[0], self.radii[1])
    }

    /// The largest |z| of the orbit.
    #[cfg(test)]
    fn largest_height(&self) -> f64 {
        if self.linear() {
            0.0
        } else {
            self.states.iter().fold(0.0, |m, s| s[1].abs().max(m))
        }
    }

    /// The largest relative gap of `Ω_R` and `Ω_z` between the two halves of the integration,
    /// from plain weighted Birkhoff averages: ADR 0037 finds the orbits without a torus by it.
    /// In the plane, the torus does not depend on `Ω_z`, so `Ω_R` alone counts.
    fn drift(&self) -> f64 {
        let radii: Vec<f64> = self.states.iter().map(|state| state[0]).collect();
        let half = self.states.len() / 2;
        let frequencies = |range: std::ops::Range<usize>| {
            let time = birkhoff_average(&radii[range.clone()]);
            self.angle_rates
                .each_ref()
                .map(|rates| birkhoff_average(&rates[range.clone()]) / time)
        };
        let (first, second) = (
            frequencies(0..half + 1),
            frequencies(half..self.states.len()),
        );
        let rates = if self.linear() { 1 } else { 2 };
        (0..rates)
            .map(|i| ((first[i] - second[i]) / first[i]).abs())
            .fold(0.0, f64::max)
    }

    /// Whether z is the linear oscillation of a planar orbit, which the torus scales to zero.
    fn linear(&self) -> bool {
        self.launch.vertical_speed == 0.0
    }

    /// The anomalies u and w at each sample.
    fn anomalies(&self) -> [Vec<f64>; 2] {
        self.rates
            .map(|rate| self.sundman.iter().map(|s| rate * s).collect())
    }

    /// The indices of the checks, spread evenly over the samples.
    fn check_indices(&self) -> Vec<usize> {
        let last = self.states.len() - 1;
        (0..CHECKS).map(|i| i * last / (CHECKS - 1)).collect()
    }

    /// The values of the four functions of the torus at a sample, R and z in units of the mean
    /// radius, and their derivatives along the orbit over `ω_R`.
    fn functions(&self, index: usize) -> [(f64, f64); 4] {
        let state = self.states[index];
        let (radius, time) = (state[0], state[5]);
        let [radial_rate, _] = self.rates;
        let mean_radius = self.mean_radius();
        let frequencies = self.frequencies;
        [
            (
                radius / mean_radius,
                radius * state[2] / (radial_rate * mean_radius),
            ),
            (
                state[1] / mean_radius,
                radius * state[3] / (radial_rate * mean_radius),
            ),
            (
                frequencies.radial * time - radial_rate * self.sundman[index],
                radius / self.time_per_sundman - 1.0,
            ),
            (
                state[4] - frequencies.azimuthal * time,
                (self.launch.angular_momentum / radius - frequencies.azimuthal * radius)
                    / radial_rate,
            ),
        ]
    }

    /// The four functions at the checks.
    fn targets(&self, indices: &[usize]) -> [Target; 4] {
        let functions: Vec<[(f64, f64); 4]> = indices.iter().map(|&i| self.functions(i)).collect();
        std::array::from_fn(|which| Target {
            values: functions.iter().map(|f| f[which].0).collect(),
            slopes: functions.iter().map(|f| f[which].1).collect(),
        })
    }

    /// The four functions at every sample.
    fn values(&self) -> [Vec<f64>; 4] {
        let functions: Vec<[(f64, f64); 4]> =
            (0..self.states.len()).map(|i| self.functions(i)).collect();
        std::array::from_fn(|which| functions.iter().map(|f| f[which].0).collect())
    }

    /// The coefficients of the four functions in the box, in the anomalies u and w.
    fn spectra(&self, size: usize) -> [Vec<Term>; 4] {
        let [u, w] = self.anomalies().map(|anomalies| thinned(&anomalies, size));
        let values = self.values().map(|values| thinned(&values, size));
        let weights = birkhoff_weights(u.len());
        std::array::from_fn(|which| {
            let (kind, parity) = SERIES[which];
            if which == HEIGHT && self.linear() {
                return Vec::new();
            }
            let harmonics = self.harmonics(size, parity);
            fit((&u, &w), &weights, &values[which], kind, &harmonics)
        })
    }

    /// The harmonics of the box of `size` with the vertical harmonics of `parity`. In the plane,
    /// R, φ and t do not depend on w, so their series hold m = 0 alone.
    fn harmonics(&self, size: usize, parity: Parity) -> Vec<(i32, i32)> {
        let mut harmonics = diamond(size, self.rates[1] / self.rates[0], parity);
        if self.linear() {
            harmonics.retain(|&(_, m)| m == 0);
        }
        harmonics
    }

    /// The frequencies again, from the averages of the rates freed of the leak in the box
    /// `size`: the mean of a function is its harmonic (0, 0), into which the harmonics near a
    /// resonance leak as into any other. The anomalies move with the rates, so the refinement
    /// runs `REFINEMENTS` times. In the plane, the series hold m = 0 alone, so the vertical rate
    /// keeps the leak of its other harmonics; the torus does not depend on it.
    fn refine(&mut self, size: usize) {
        let size = size.min(REFINEMENT_BOX);
        let radii: Vec<f64> = self.states.iter().map(|state| state[0]).collect();
        let azimuthal_rates: Vec<f64> = self
            .states
            .iter()
            .map(|state| self.launch.angular_momentum / state[0])
            .collect();
        let [radii, azimuthal_rates, radial_rates, vertical_rates] = [
            &radii,
            &azimuthal_rates,
            &self.angle_rates[0],
            &self.angle_rates[1],
        ]
        .map(|values| thinned(values, size));
        let weights = birkhoff_weights(radii.len());
        for _ in 0..REFINEMENTS {
            let [u, w] = self.anomalies().map(|anomalies| thinned(&anomalies, size));
            let harmonics = self.harmonics(size, Parity::Even);
            let mean = |values: &[f64]| {
                fit((&u, &w), &weights, values, Kind::Cosine, &harmonics)[0].coefficient
            };
            let [radial, vertical] = [mean(&radial_rates), mean(&vertical_rates)];
            let time_per_sundman = mean(&radii);
            self.rates = [radial, vertical];
            self.time_per_sundman = time_per_sundman;
            self.frequencies = Frequencies {
                radial: radial / time_per_sundman,
                vertical: vertical / time_per_sundman,
                azimuthal: mean(&azimuthal_rates) / time_per_sundman,
            };
        }
    }

    /// The checks in the anomalies u and w, whose rates keep the ratio `ω_z/ω_R`.
    fn checks(&self, indices: &[usize]) -> Checks {
        let [u, w] = self.anomalies();
        let pick = |values: &[f64]| indices.iter().map(|&i| values[i]).collect::<Vec<f64>>();
        Checks::new(
            &pick(&u),
            &pick(&w),
            vec![self.rates[1] / self.rates[0]; indices.len()],
        )
    }

    /// The torus whose residual stays within `tolerance`. The velocity divides the derivatives
    /// of the series by the slope of the radial angle, as in the planar tori, so the tolerance of
    /// the series halves until the torus holds the checks within `tolerance` in position and in
    /// velocity; a series that the box cannot hold moves to the next box.
    ///
    /// The build refuses early where more harmonics stop helping. An orbit whose frequencies
    /// drift is refused before any fit. Within a box, every series holds the checks within the
    /// tolerance of the series, so the residual at the checks falls with it, unless the
    /// frequencies or the shift along the orbit are wrong, which no box mends: once the
    /// frequencies are refined in their largest box, a residual that does not halve over
    /// `STALL_HALVINGS` halvings refuses the orbit, and in a smaller box it moves to the next.
    /// Across boxes, the gap of the series that keep every harmonic of the box falls faster than
    /// any power of the size on a torus, so a gap above the tolerance that does not halve over
    /// two enlargements refuses the orbit.
    fn torus(&mut self, tolerance: f64) -> Result<Torus, BuildError> {
        if self.drift() > DRIFT_LIMIT {
            return Err(BuildError::Irregular);
        }
        let indices = self.check_indices();
        let mut box_gaps: Vec<f64> = Vec::with_capacity(BOXES.len());
        for size in BOXES {
            self.refine(size);
            let checks = self.checks(&indices);
            let targets = self.targets(&indices);
            let spectra = self.spectra(size);
            let mut residuals: Vec<f64> = Vec::new();
            let mut series_tolerance = tolerance;
            for _ in 0..MOST_ITERATIONS {
                let Some(torus) = self.cut(&checks, &spectra, &targets, series_tolerance, size)
                else {
                    break;
                };
                let torus = Torus {
                    residual: self.residual_of(&torus, &indices),
                    ..torus
                };
                if torus.residual.position <= tolerance && torus.residual.velocity <= tolerance {
                    return Ok(Torus {
                        actions: torus.loop_actions(),
                        ..torus
                    });
                }
                residuals.push(torus.residual.position.max(torus.residual.velocity));
                if let Some(before) = residuals
                    .len()
                    .checked_sub(STALL_HALVINGS + 1)
                    .map(|index| residuals[index])
                    && residuals[residuals.len() - 1] > before / 2.0
                {
                    if size >= REFINEMENT_BOX {
                        return Err(BuildError::Stalled);
                    }
                    break;
                }
                series_tolerance /= 2.0;
            }
            box_gaps.push(self.box_gap(&checks, &spectra, &targets));
            if let [.., first, second, third] = box_gaps.as_slice()
                && *second > first / 2.0
                && *third > second / 2.0
                && *third > tolerance
            {
                return Err(BuildError::Stalled);
            }
        }
        Err(BuildError::TooManyHarmonics)
    }

    /// The largest gap, in value or in derivative along the orbit, of the four series that keep
    /// every harmonic of the box.
    fn box_gap(&self, checks: &Checks, spectra: &[Vec<Term>; 4], targets: &[Target; 4]) -> f64 {
        (0..4)
            .filter(|&which| !(which == HEIGHT && self.linear()))
            .map(|which| {
                let (value, slope) = checks.gaps(SERIES[which].0, &spectra[which], &targets[which]);
                value.max(slope)
            })
            .fold(0.0, f64::max)
    }

    /// The torus of the four series cut at `tolerance`, its residual not yet measured.
    fn cut(
        &self,
        checks: &Checks,
        spectra: &[Vec<Term>; 4],
        targets: &[Target; 4],
        tolerance: f64,
        size: usize,
    ) -> Option<Torus> {
        let mut series = Vec::with_capacity(4);
        for (which, (spectrum, target)) in spectra.iter().zip(targets).enumerate() {
            let kind = SERIES[which].0;
            let terms = if which == HEIGHT && self.linear() {
                Vec::new()
            } else {
                checks.cut(kind, spectrum, target, tolerance)?
            };
            series.push(Series { kind, terms });
        }
        let [radius, height, radial_angle, azimuth]: [Series; 4] = series.try_into().ok()?;
        let mean_radius = self.mean_radius();
        let largest = [&radius, &height, &radial_angle, &azimuth]
            .iter()
            .map(|series| series.shape())
            .fold((0, 0), |(k, m), shape| {
                (k.max(shape.radial), m.max(shape.vertical))
            });
        Some(Torus {
            angular_momentum: self.launch.angular_momentum,
            energy: self.energy,
            mean_radius,
            frequencies: self.frequencies,
            radius: radius.scaled(mean_radius),
            height: height.scaled(mean_radius),
            radial_angle,
            azimuth,
            residual: Residual {
                position: 0.0,
                velocity: 0.0,
            },
            actions: Actions::default(),
            size,
            largest,
        })
    }

    /// The position and the velocity of a sample, in Cartesian coordinates.
    fn point(&self, index: usize) -> PhaseSpacePoint {
        let state = self.states[index];
        let vertical = if self.linear() { 0.0 } else { 1.0 };
        let (radius, azimuth) = (state[0], state[4]);
        let (sin, cos) = azimuth.sin_cos();
        let tangential = self.launch.angular_momentum / radius;
        PhaseSpacePoint {
            position: [radius * cos, radius * sin, vertical * state[1]],
            velocity: [
                state[2] * cos - tangential * sin,
                state[2] * sin + tangential * cos,
                vertical * state[3],
            ],
        }
    }

    /// The largest gaps between the torus at the angles of each check and the check.
    fn residual_of(&self, torus: &Torus, indices: &[usize]) -> Residual {
        indices.iter().fold(
            Residual {
                position: 0.0,
                velocity: 0.0,
            },
            |largest, &index| {
                let time = self.states[index][5];
                let frequencies = self.frequencies;
                let evaluated = torus.evaluate_radians(
                    frequencies.radial * time,
                    frequencies.vertical * time,
                    frequencies.azimuthal * time,
                );
                let point = self.point(index);
                Residual {
                    position: largest
                        .position
                        .max(distance(evaluated.position, point.position) / self.mean_radius()),
                    velocity: largest
                        .velocity
                        .max(distance(evaluated.velocity, point.velocity) / self.circular_speed),
                }
            },
        )
    }
}

/// The four series of a torus, R, z, `θ_R − u` and `φ − θ_φ`, by their index.
const HEIGHT: usize = 1;
const SERIES: [(Kind, Parity); 4] = [
    (Kind::Cosine, Parity::Even),
    (Kind::Sine, Parity::Odd),
    (Kind::Sine, Parity::Even),
    (Kind::Sine, Parity::Even),
];

/// The radial period of the planar orbit of `launch` in the time of Sundman: twice the time to
/// its first turning point, which sets the sampling and the length of the integration. The
/// integration stops at the first accepted step past the turn; Newton's method on `v_R` from the
/// step before, `ds = −v_R / (dv_R/ds)`, then locates the turn, as in the module `planar`.
fn sundman_period(potential: &impl Potential, launch: Launch) -> Result<f64, BuildError> {
    let mut free = Meridional {
        potential,
        angular_momentum: launch.angular_momentum,
        linear: true,
        stop_at_turn: false,
        launch_acceleration: 0.0,
    };
    let start = State::new(launch.radius, 0.0, 0.0, 0.0, 0.0, 0.0);
    free.launch_acceleration = free.accelerations(&start)[0];
    let stopping = Meridional {
        stop_at_turn: true,
        ..free
    };
    let epicycle = TAU / (potential.epicyclic_frequency(launch.radius) * launch.radius);
    let (times, states) = integrate(stopping, start, 0.0, TURN_HORIZON * epicycle, None)?;
    let ([.., from, _], [.., before, after]) = (times.as_slice(), states.as_slice()) else {
        return Err(BuildError::NoTurningPoint);
    };
    if after[2] * free.launch_acceleration >= 0.0 {
        return Err(BuildError::NoTurningPoint);
    }
    let slope = |state: &State| state[0] * free.accelerations(state)[0];
    let mut time = from - before[2] / slope(before);
    for _ in 0..MOST_ITERATIONS {
        let state = state_at(free, *before, *from, time)?;
        let next = time - state[2] / slope(&state);
        // Below the tolerance of the integrator, a correction is noise.
        if (next - time).abs() <= RELATIVE_TOLERANCE * time {
            return Ok(2.0 * next);
        }
        time = next;
    }
    Ok(2.0 * time)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::potential::{DiscSpheroidHalo, Logarithmic};
    use crate::torus::{planar, state_at};
    use std::f64::consts::FRAC_PI_2;
    use std::hint::black_box;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    /// The smaller tolerance of the logbook of 2026-12-13, in units of the mean radius, or
    /// radians.
    const TOLERANCE: f64 = 1e-7;
    /// TOLERANCE-PHASE, documentation/reference/specification/gravity.md, which holds for the
    /// gap of the positions over the radius and, apart, for the vertical phase.
    const TOLERANCE_PHASE: f64 = 1.0;
    /// TOLERANCE-ENERGY, documentation/reference/specification/gravity.md.
    const TOLERANCE_ENERGY: f64 = 1e-5;
    /// The radial periods over which a torus follows its orbit.
    const COMPARED_PERIODS: u64 = 100;
    const TICKS_PER_PERIOD: u64 = 1 << 20;
    /// The nearest tick to an eighth of the golden ratio less one, of a radial period: by the
    /// three-gap theorem, the comparisons then spread evenly over the radial phase, about 1,300
    /// of them over 100 periods, and over the vertical phase too, which turns at another rate:
    /// <https://en.wikipedia.org/wiki/Three-gap_theorem>.
    const TICKS_PER_COMPARISON: u64 = 81_007;
    /// The radial and the vertical angles at which the energy of the states is checked, each
    /// uniform over a turn from the launch: the multiples of π/64, which hold the turning points
    /// of both oscillations when the torus is symmetric.
    const GRID: u32 = 128;
    /// The radius of the Sun in the model, kpc, the mean radius of the orbits of the ladder.
    const SUN: f64 = 8.0;
    /// The scale height b of the disc of the model, kpc.
    const SCALE_HEIGHT: f64 = 0.26;
    /// The starts of the comparisons: the launch, a radial turning point in the plane; the
    /// quarter of the vertical turn from it, near the highest point; and a point off both.
    const STARTS: [(f64, f64); 3] = [(0.0, 0.0), (0.0, FRAC_PI_2), (1.0, 2.0)];

    fn flat() -> Logarithmic {
        Logarithmic {
            speed: 1.0,
            core_radius: 0.0,
            flattening: 1.0,
        }
    }

    /// The launch at the pericentre of the planar orbit whose turning radii are R̄(1 ∓ e), with
    /// the vertical speed that would lift a star at rest there to `height`.
    fn launch_of(potential: &impl Potential, mean_radius: f64, e: f64, height: f64) -> Launch {
        let (pericentre, apocentre) = (mean_radius * (1.0 - e), mean_radius * (1.0 + e));
        let squared = 2.0 * (potential.value(apocentre, 0.0) - potential.value(pericentre, 0.0))
            / (pericentre.powi(-2) - apocentre.powi(-2));
        Launch {
            radius: pericentre,
            angular_momentum: squared.sqrt(),
            vertical_speed: (2.0
                * (potential.value(pericentre, height) - potential.value(pericentre, 0.0)))
            .sqrt(),
        }
    }

    /// The potential in Cartesian coordinates, for the state x, y, z, `v_x`, `v_y`, `v_z`: the
    /// reference shares no equation of motion with the meridional form that builds the torus.
    struct Cartesian<'a, P> {
        potential: &'a P,
    }

    impl<P> Clone for Cartesian<'_, P> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<P> Copy for Cartesian<'_, P> {}

    impl<P: Potential> System<f64, State> for Cartesian<'_, P> {
        fn system(&self, _t: f64, y: &State, dy: &mut State) {
            let radius = y[0].hypot(y[1]);
            let [radial, vertical] = self.potential.gradient(radius, y[2]);
            dy[0] = y[3];
            dy[1] = y[4];
            dy[2] = y[5];
            dy[3] = -radial * y[0] / radius;
            dy[4] = -radial * y[1] / radius;
            dy[5] = -vertical;
        }
    }

    fn energy(potential: &impl Potential, point: PhaseSpacePoint) -> f64 {
        let [x, y, z] = point.position;
        let [v_x, v_y, v_z] = point.velocity;
        0.5 * v_x.mul_add(v_x, v_y.mul_add(v_y, v_z * v_z)) + potential.value(x.hypot(y), z)
    }

    /// The relative gap between the energy of a state of the torus and the energy of its launch,
    /// with the zero of the potential at the mean radius in the plane, as for the planar tori.
    fn energy_gap(potential: &impl Potential, torus: &Torus, point: PhaseSpacePoint) -> f64 {
        let zero = potential.value(torus.mean_radius(), 0.0);
        ((energy(potential, point) - torus.energy()) / (torus.energy() - zero)).abs()
    }

    fn angles(radial: f64, vertical: f64, azimuthal: f64) -> Angles {
        Angles {
            radial: BinaryAngle::from_radians(radial),
            vertical: BinaryAngle::from_radians(vertical),
            azimuthal: BinaryAngle::from_radians(azimuthal),
        }
    }

    /// The largest gaps between the torus and the orbit that DOP853 integrates in Cartesian
    /// coordinates from the state of the torus at `start`, over 100 radial periods.
    struct Followed {
        /// The gap between the two positions over the radius of the reference, in degrees, as
        /// for the planar tori.
        phase: f64,
        /// The angle between the two points of the vertical oscillation in the plane
        /// (`Ω_z` z, `v_z`), in degrees: the gap in z over the vertical amplitude, which the
        /// phase dilutes by the ratio of the amplitude to the radius.
        vertical_phase: f64,
        /// The relative gap of energy.
        energy: f64,
    }

    impl Followed {
        fn max(self, other: Self) -> Self {
            Self {
                phase: self.phase.max(other.phase),
                vertical_phase: self.vertical_phase.max(other.vertical_phase),
                energy: self.energy.max(other.energy),
            }
        }
    }

    fn follow(potential: &impl Potential, torus: &Torus, start: Angles) -> Followed {
        let tick = TAU / torus.frequencies().radial / TICKS_PER_PERIOD as f64;
        let rates = torus.rates(tick);
        let first = torus.evaluate(start);
        let [x, y, z] = first.position;
        let [v_x, v_y, v_z] = first.velocity;
        let mut reference = State::new(x, y, z, v_x, v_y, v_z);
        let system = Cartesian { potential };
        let vertical_frequency = torus.frequencies().vertical;
        let mut followed = Followed {
            phase: 0.0,
            vertical_phase: 0.0,
            energy: 0.0,
        };
        let comparisons = COMPARED_PERIODS * TICKS_PER_PERIOD / TICKS_PER_COMPARISON + 1;
        for comparison in 1..=comparisons {
            let ticks = comparison * TICKS_PER_COMPARISON;
            reference = state_at(
                system,
                reference,
                (ticks - TICKS_PER_COMPARISON) as f64 * tick,
                ticks as f64 * tick,
            )
            .unwrap();
            let point = torus.evaluate(start.advanced(rates, ticks));
            let position = [reference[0], reference[1], reference[2]];
            let radius = distance(position, [0.0; 3]);
            let (one, other) = (
                (vertical_frequency * point.position[2], point.velocity[2]),
                (vertical_frequency * reference[2], reference[5]),
            );
            let vertical_phase = (one.0 * other.1 - one.1 * other.0)
                .atan2(one.0 * other.0 + one.1 * other.1)
                .abs()
                .to_degrees();
            followed = followed.max(Followed {
                phase: (distance(point.position, position) / radius).to_degrees(),
                vertical_phase,
                energy: energy_gap(potential, torus, point),
            });
        }
        followed
    }

    /// The largest relative gap of energy of the states of the torus on the grid of radial and
    /// vertical angles.
    fn energy_on_grid(potential: &impl Potential, torus: &Torus) -> f64 {
        (0..GRID * GRID)
            .map(|j| {
                let radial = TAU * f64::from(j / GRID) / f64::from(GRID);
                let vertical = TAU * f64::from(j % GRID) / f64::from(GRID);
                energy_gap(
                    potential,
                    torus,
                    torus.evaluate(angles(radial, vertical, 0.0)),
                )
            })
            .fold(0.0, f64::max)
    }

    /// An orbit of the disc of the model, nearly circular and near the plane, whose torus the
    /// box of the smallest size holds: built once for the tests that use it.
    fn disc_torus() -> &'static (DiscSpheroidHalo, Torus) {
        static TORUS: OnceLock<(DiscSpheroidHalo, Torus)> = OnceLock::new();
        TORUS.get_or_init(|| {
            let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
            let launch = launch_of(&galaxy, SUN, 0.1, 0.05);
            let torus = Torus::build(&galaxy, launch, TOLERANCE).unwrap();
            (galaxy, torus)
        })
    }

    /// At a vertical speed of zero, the torus in three dimensions is the validated planar torus
    /// of the same orbit, in the potential of flat rotation: the same frequencies, the same
    /// terms, and the same states at every radial angle, whatever the vertical angle.
    #[test]
    fn at_no_vertical_speed_the_torus_is_the_planar_torus() {
        let launch = launch_of(&flat(), 1.0, 0.3, 0.0);
        assert!(launch.vertical_speed == 0.0);
        let planar =
            planar::Torus::build(launch.radius, launch.angular_momentum, TOLERANCE).unwrap();
        let torus = Torus::build(&flat(), launch, TOLERANCE).unwrap();
        let [radial, azimuthal] = planar.frequencies();
        let frequencies = torus.frequencies();
        for (one, other) in [
            (frequencies.radial, radial),
            (frequencies.azimuthal, azimuthal),
        ] {
            assert!((one / other - 1.0).abs() < 1e-10, "{one} against {other}");
        }
        let harmonics = torus.harmonics();
        let planar_harmonics = planar.harmonics();
        assert_eq!(
            [
                harmonics.radius.radial,
                harmonics.radial_angle.radial,
                harmonics.azimuth.radial
            ],
            [
                planar_harmonics.radius,
                planar_harmonics.radial_angle,
                planar_harmonics.azimuth
            ]
        );
        assert_eq!(harmonics.height.terms, 0);
        for shape in [harmonics.radius, harmonics.radial_angle, harmonics.azimuth] {
            assert_eq!((shape.vertical, shape.cross_terms), (0, 0));
        }
        let (mut position, mut velocity) = (0.0_f64, 0.0_f64);
        for j in 0..1024 {
            let radial = TAU * f64::from(j) / 1024.0;
            let flat = planar.evaluate(planar::Angles {
                radial: BinaryAngle::from_radians(radial),
                azimuthal: BinaryAngle::from_radians(2.0),
            });
            let point = torus.evaluate(angles(radial, 1.234 * f64::from(j), 2.0));
            let [x, y] = flat.position;
            let [v_x, v_y] = flat.velocity;
            position = position.max(distance(point.position, [x, y, 0.0]));
            velocity = velocity.max(distance(point.velocity, [v_x, v_y, 0.0]));
        }
        // Each torus holds its orbit within the tolerance, so the two hold each other within
        // twice that, in units of the mean radius, 1, and of v₀, 1.
        assert!(position <= 2.0 * TOLERANCE, "position {position}");
        assert!(velocity <= 2.0 * TOLERANCE, "velocity {velocity}");
    }

    /// Near the circular orbit, the radial, vertical and azimuthal frequencies tend to the
    /// epicyclic frequency κ, the vertical frequency ν and the circular frequency at the guiding
    /// radius, with gaps of the second order in the eccentricity and in the height, both
    /// proportional to e here: halving e divides each gap by about four.
    #[test]
    fn near_the_circular_orbit_the_frequencies_tend_to_the_epicyclic_ones() {
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let gaps = |e: f64| {
            let launch = launch_of(&galaxy, SUN, e, e * SCALE_HEIGHT);
            let measured = frequencies(&galaxy, launch).unwrap();
            let guiding = galaxy.guiding_radius(launch.angular_momentum);
            [
                (measured.radial, galaxy.epicyclic_frequency(guiding)),
                (measured.vertical, galaxy.vertical_frequency(guiding)),
                (measured.azimuthal, galaxy.circular_speed(guiding) / guiding),
            ]
            .map(|(one, limit)| (one / limit - 1.0).abs())
        };
        let (wide, narrow) = (gaps(0.02), gaps(0.01));
        println!("gaps at e = 0.02: {wide:?}; at e = 0.01: {narrow:?}");
        for (wide, narrow) in wide.into_iter().zip(narrow) {
            assert!(narrow < 1e-3, "gap {narrow} at e = 0.01");
            assert!(
                (3.0..5.0).contains(&(wide / narrow)),
                "gaps {wide} and {narrow}: not of the second order"
            );
        }
    }

    /// The distance finds the resonances of even `n_z` up to order 8, 5:2 among them, and
    /// passes over those of odd `n_z`, which a potential even in z does not hold.
    #[test]
    fn the_distance_to_a_resonance_finds_a_known_ratio() {
        let at = |vertical: f64| {
            resonance(Frequencies {
                radial: 1.0,
                vertical,
                azimuthal: 0.5,
            })
        };
        let near = at(1.501);
        assert_eq!(near.harmonic, [3, -2]);
        assert!((near.distance - 2e-3).abs() < 1e-12);
        // 2:1 is (2, −1), of odd n_z; its double (4, −2) resonates.
        assert_eq!(at(2.0).harmonic, [4, -2]);
        assert!(at(2.0).distance.abs() < 1e-15);
        // 5:2, of order 7: the ratio of the planar orbit of e = 0.9 of the ladder.
        let five_to_two = at(2.500_02);
        assert_eq!(five_to_two.harmonic, [5, -2]);
        assert!((five_to_two.distance - 4e-5).abs() < 1e-12);
        // 4:3 is (4, −3), of odd n_z, and its double is of order 14: the nearest is 3:2, at
        // |3 − 2 × 4/3| = 1/3.
        let four_to_three = at(4.0 / 3.0);
        assert_eq!(four_to_three.harmonic, [3, -2]);
        assert!((four_to_three.distance - 1.0 / 3.0).abs() < 1e-12);
        // The golden ratio is far from every resonance of low order: its nearest within order
        // 8 is 3:2, at |3 − 2 × 1.618…| = 0.236; 5:3, nearer, is (10, −6), of order 16.
        let golden = at(f64::midpoint(1.0, 5.0_f64.sqrt()));
        assert_eq!(golden.harmonic, [3, -2]);
        assert!((golden.distance - (5.0_f64.sqrt() - 2.0)).abs() < 1e-12);
    }

    /// The comparisons start at the launch, a turning point of the radius in the plane, at the
    /// quarter of the vertical turn, near the highest point, and off both; the energy is read on
    /// a grid of 128 × 128 angles.
    #[test]
    fn a_torus_in_three_dimensions_keeps_the_phase_and_the_energy_of_its_orbit() {
        let (galaxy, torus) = disc_torus();
        let residual = torus.residual();
        assert!(residual.position <= TOLERANCE && residual.velocity <= TOLERANCE);
        for (radial, vertical) in STARTS {
            let followed = follow(galaxy, torus, angles(radial, vertical, 2.0));
            let (phase, vertical_phase, gap) =
                (followed.phase, followed.vertical_phase, followed.energy);
            println!(
                "from ({radial}, {vertical}): phase {phase:.2e} degree, vertical phase \
                 {vertical_phase:.2e} degree, energy {gap:.2e}"
            );
            assert!(phase <= TOLERANCE_PHASE, "phase {phase} degree");
            assert!(
                vertical_phase <= TOLERANCE_PHASE,
                "vertical phase {vertical_phase} degree"
            );
            assert!(gap <= TOLERANCE_ENERGY, "energy {gap}");
        }
        let gap = energy_on_grid(galaxy, torus);
        println!("energy on the grid {gap:.2e}");
        assert!(gap <= TOLERANCE_ENERGY, "energy on the grid {gap}");
    }

    /// The comparison has teeth: the same torus with a radial frequency off by 10⁻³ leaves its
    /// orbit by more than TOLERANCE-PHASE within 100 periods.
    #[test]
    fn a_torus_with_a_wrong_radial_frequency_misses_the_phase() {
        let (galaxy, torus) = disc_torus();
        let mut wrong = torus.clone();
        wrong.frequencies.radial *= 1.0 + 1e-3;
        let phase = follow(galaxy, &wrong, angles(0.0, 0.0, 2.0)).phase;
        println!("phase {phase:.2} degree");
        assert!(phase > TOLERANCE_PHASE, "phase {phase} degree");
    }

    /// The vertical phase has teeth of its own: the same torus with a vertical frequency off by
    /// 10⁻³ leaves the vertical oscillation of its orbit by more than TOLERANCE-PHASE within 100
    /// radial periods, about 250 vertical ones, which the phase of the positions barely sees: the
    /// vertical amplitude, 0.05 kpc, is about 1/150 of the radius.
    #[test]
    fn a_torus_with_a_wrong_vertical_frequency_misses_the_vertical_phase() {
        let (galaxy, torus) = disc_torus();
        let mut wrong = torus.clone();
        wrong.frequencies.vertical *= 1.0 + 1e-3;
        let followed = follow(galaxy, &wrong, angles(0.0, 0.0, 2.0));
        let (phase, vertical_phase) = (followed.phase, followed.vertical_phase);
        println!("phase {phase:.2} degree, vertical phase {vertical_phase:.2} degree");
        assert!(
            vertical_phase > TOLERANCE_PHASE,
            "vertical phase {vertical_phase} degree"
        );
    }

    /// In the plane, the radial action is `(1/π) ∫ p_R dR` from the pericentre to the apocentre,
    /// `p_R = √(2(E − Φ) − L_z²/R²)`, which a quadrature gives with no torus: with
    /// R = R̄ − ΔR cos ψ, the integrand `p_R ΔR sin ψ` is smooth in ψ, and the midpoint rule at
    /// 4 096 nodes leaves an error near 10⁻⁸. The torus holds its orbit within 10⁻⁷, so its action
    /// lies within about 10⁻⁶ of the quadrature.
    #[test]
    fn the_radial_action_of_a_planar_torus_is_the_integral_of_its_radial_momentum() {
        const NODES: usize = 4096;
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let e = 0.2;
        let launch = launch_of(&galaxy, SUN, e, 0.0);
        let torus = Torus::build(&galaxy, launch, TOLERANCE).unwrap();
        let (mean, half_width) = (SUN, SUN * e);
        let squared_momentum = launch.angular_momentum * launch.angular_momentum;
        let energy = 0.5 * squared_momentum / (launch.radius * launch.radius)
            + galaxy.value(launch.radius, 0.0);
        let integral: f64 = (0..NODES)
            .map(|j| {
                let psi = std::f64::consts::PI * (j as f64 + 0.5) / NODES as f64;
                let radius = mean - half_width * psi.cos();
                let squared = 2.0 * (energy - galaxy.value(radius, 0.0))
                    - squared_momentum / (radius * radius);
                squared.max(0.0).sqrt() * half_width * psi.sin()
            })
            .sum::<f64>()
            / NODES as f64;
        let actions = torus.actions();
        let gap = (actions.radial / integral - 1.0).abs();
        println!(
            "J_r {:.9} against {integral:.9}, gap {gap:.2e}",
            actions.radial
        );
        assert!(gap < 1e-6, "J_r {} against {integral}", actions.radial);
        assert!(actions.vertical == 0.0);
        assert!(actions.azimuthal == launch.angular_momentum);
    }

    /// The actions and the frequencies of a torus obey dE = Ω·dJ, since Ω = ∂H/∂J: Binney and
    /// Tremaine, Galactic Dynamics, second edition, section 3.5. No step of the construction
    /// imposes it: between the torus of a launch and that of the launch moved by 10⁻³ of its
    /// radius, or by 10⁻² of its vertical speed, the gap of energy is the mean of their
    /// frequencies times the gap of their actions, to the third order of the step and to the
    /// error of the actions: within 10⁻⁶ of the gap here, ten times the residual of 10⁻⁷ within
    /// which a torus holds its orbit, since both sides are differences between two close tori.
    #[test]
    fn the_actions_and_the_frequencies_obey_the_first_law() {
        let (galaxy, torus) = disc_torus();
        let launch = launch_of(galaxy, SUN, 0.1, 0.05);
        for moved in [
            Launch {
                radius: launch.radius * (1.0 + 1e-3),
                ..launch
            },
            Launch {
                vertical_speed: launch.vertical_speed * (1.0 + 1e-2),
                ..launch
            },
        ] {
            let other = Torus::build(galaxy, moved, TOLERANCE).unwrap();
            let (one, two) = (torus.actions(), other.actions());
            let (first, second) = (torus.frequencies(), other.frequencies());
            let predicted = f64::midpoint(first.radial, second.radial) * (two.radial - one.radial)
                + f64::midpoint(first.vertical, second.vertical) * (two.vertical - one.vertical)
                + f64::midpoint(first.azimuthal, second.azimuthal)
                    * (two.azimuthal - one.azimuthal);
            let gap = other.energy() - torus.energy();
            let relative = (predicted / gap - 1.0).abs();
            println!("dE {gap:.6e}, Ω·dJ {predicted:.6e}, relative gap {relative:.2e}");
            assert!(relative < 1e-6, "dE {gap} against Ω·dJ {predicted}");
        }
    }

    /// An orbit without a torus is refused before any fit: the planar orbit of e = 0.9 turns at
    /// 5:2 and its vertical oscillation is unstable, so the launch lifted to 0.3 kpc leaves the
    /// disc and wanders, its frequencies drifting by 10⁻¹ between the halves of the run. The
    /// integration alone takes most of the time; the fits of the boxes would take minutes in a
    /// build without optimizations before the cap refused it.
    #[test]
    fn an_orbit_without_a_torus_is_refused_early() {
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let launch = launch_of(&galaxy, SUN, 0.9, 0.3);
        let start = Instant::now();
        let built = Torus::build(&galaxy, launch, TOLERANCE);
        let elapsed = start.elapsed().as_secs_f64();
        println!("refused in {elapsed:.2} s: {built:?}");
        assert!(matches!(built, Err(BuildError::Irregular)), "{built:?}");
        assert!(elapsed < 5.0, "refused in {elapsed} s");
    }

    /// The eccentricities of the ladder, those of the planar tori, and the heights to which the
    /// vertical speed at the launch would lift a star at rest there: 0 to about 8 times the scale
    /// height b of the disc of the model, 0.26 kpc.
    const ECCENTRICITIES: [f64; 7] = [0.05, 0.10, 0.20, 0.30, 0.50, 0.70, 0.90];
    const HEIGHTS: [f64; 5] = [0.0, 0.1, 0.3, 1.0, 2.0];
    /// The tolerances tried in turn on the residual of a torus.
    const LADDER_TOLERANCES: [f64; 3] = [1e-7, 1e-5, 1e-3];
    /// The workers of the ladder.
    const WORKERS: usize = 6;

    /// The terms that each series needs at `tolerance`, in the anomalies u and w, and in u and
    /// the local vertical phase ψ = atan2(ν(R) z, `v_z`), ν(R) the vertical frequency of the
    /// plane at R; the second also needs the series of the map w − ψ to reach the angles, the
    /// fifth. A series that the box does not hold is `None`. The coefficients in (u, ψ) are the
    /// least squares under the weights times the Jacobian ∂ψ/∂w, from the series of ψ − w in
    /// (u, w), whose smallest value comes last.
    fn shapes_in_both_angles(
        potential: &impl Potential,
        orbit: &Orbit,
        size: usize,
        tolerance: f64,
    ) -> ([Option<Shape>; 4], [Option<Shape>; 5], f64) {
        let indices = orbit.check_indices();
        let checks = orbit.checks(&indices);
        let targets = orbit.targets(&indices);
        let spectra = orbit.spectra(size);
        let uniform: [Option<Shape>; 4] = std::array::from_fn(|which| {
            let kind = SERIES[which].0;
            checks
                .cut(kind, &spectra[which], &targets[which], tolerance)
                .map(|terms| Series { kind, terms }.shape())
        });
        let system = Meridional {
            potential,
            angular_momentum: orbit.launch.angular_momentum,
            linear: false,
            stop_at_turn: false,
            launch_acceleration: 0.0,
        };
        let step = 1e-6 * orbit.mean_radius();
        let (mut phases, mut rates) = (Vec::new(), Vec::new());
        let mut last = 0.0;
        for state in &orbit.states {
            let (radius, height, radial_speed, speed) = (state[0], state[1], state[2], state[3]);
            let nu = potential.vertical_frequency(radius);
            let nu_slope = (potential.vertical_frequency(radius + step)
                - potential.vertical_frequency(radius - step))
                / (2.0 * step);
            let raw = (nu * height).atan2(speed);
            let phase = raw + TAU * ((last - raw) / TAU).round();
            last = phase;
            phases.push(phase);
            let along_y = nu_slope * radius * radial_speed * height + nu * radius * speed;
            let along_x = radius * system.accelerations(state)[1];
            rates.push(
                (speed * along_y - nu * height * along_x)
                    / (nu * height).mul_add(nu * height, speed * speed),
            );
        }
        let [u, w] = orbit.anomalies();
        let lag: Vec<f64> = phases.iter().zip(&w).map(|(psi, w)| psi - w).collect();
        let [u_thin, w_thin, psi_thin, lag_thin] =
            [&u, &w, &phases, &lag].map(|values| thinned(values, size));
        let weights = birkhoff_weights(u_thin.len());
        let lag_series = Series {
            kind: Kind::Sine,
            terms: fit(
                (&u_thin, &w_thin),
                &weights,
                &lag_thin,
                Kind::Sine,
                &orbit.harmonics(size, Parity::Even),
            ),
        };
        let jacobians: Vec<f64> = u_thin
            .iter()
            .zip(&w_thin)
            .map(|(u, w)| 1.0 + lag_series.evaluate(&Phases::new(*u, *w))[2])
            .collect();
        let least = jacobians.iter().copied().fold(f64::INFINITY, f64::min);
        let local_weights: Vec<f64> = weights.iter().zip(&jacobians).map(|(a, b)| a * b).collect();
        let mut values: Vec<Vec<f64>> = orbit
            .values()
            .into_iter()
            .map(|values| thinned(&values, size))
            .collect();
        values.push(lag_thin.iter().map(|lag| -lag).collect());
        let mut targets: Vec<Target> = targets.into_iter().collect();
        targets.push(Target {
            values: indices.iter().map(|&i| -lag[i]).collect(),
            slopes: indices
                .iter()
                .map(|&i| (orbit.rates[1] - rates[i]) / orbit.rates[0])
                .collect(),
        });
        let pick = |values: &[f64]| indices.iter().map(|&i| values[i]).collect::<Vec<f64>>();
        let local_checks = Checks::new(
            &pick(&u),
            &pick(&phases),
            indices.iter().map(|&i| rates[i] / orbit.rates[0]).collect(),
        );
        let local: [Option<Shape>; 5] = std::array::from_fn(|which| {
            let (kind, parity) = if which < 4 {
                SERIES[which]
            } else {
                (Kind::Sine, Parity::Even)
            };
            let terms = fit(
                (&u_thin, &psi_thin),
                &local_weights,
                &values[which],
                kind,
                &orbit.harmonics(size, parity),
            );
            local_checks
                .cut(kind, &terms, &targets[which], tolerance)
                .map(|terms| Series { kind, terms }.shape())
        });
        (uniform, local, least)
    }

    /// The largest gap, in value or in derivative along the orbit, of the series that keep only
    /// the terms in one anomaly, k = 0 or m = 0, over the four series.
    fn separable_residual(orbit: &Orbit, size: usize) -> f64 {
        let indices = orbit.check_indices();
        let checks = orbit.checks(&indices);
        let targets = orbit.targets(&indices);
        let spectra = orbit.spectra(size);
        (0..4)
            .filter(|&which| !(which == HEIGHT && orbit.linear()))
            .map(|which| {
                let terms: Vec<Term> = spectra[which]
                    .iter()
                    .copied()
                    .filter(|term| term.radial == 0 || term.vertical == 0)
                    .collect();
                let (value, slope) = checks.gaps(SERIES[which].0, &terms, &targets[which]);
                value.max(slope)
            })
            .fold(0.0, f64::max)
    }

    fn describe(shape: Option<Shape>) -> String {
        shape.map_or_else(
            || "-".to_owned(),
            |shape| {
                format!(
                    "{}/{} ({},{})",
                    shape.terms, shape.cross_terms, shape.radial, shape.vertical
                )
            },
        )
    }

    fn total(shapes: &[Option<Shape>]) -> String {
        if shapes.iter().all(Option::is_some) {
            let (terms, cross) = shapes
                .iter()
                .flatten()
                .fold((0, 0), |(terms, cross), shape| {
                    (terms + shape.terms, cross + shape.cross_terms)
                });
            format!("{terms}/{cross}")
        } else {
            "-".to_owned()
        }
    }

    /// One rung of the ladder: its line of the table, its line of the comparison of the
    /// vertical angles, its distance to a resonance with the phase, and its torus.
    fn rung(
        galaxy: &DiscSpheroidHalo,
        e: f64,
        height: f64,
    ) -> (String, String, (f64, String), Option<Torus>) {
        let launch = launch_of(galaxy, SUN, e, height);
        let mut orbit = match Orbit::integrate(galaxy, launch) {
            Ok(orbit) => orbit,
            Err(error) => {
                let line = format!("e {e:.2} | height {height:.1} | no orbit: {error:?}");
                return (line.clone(), line, (f64::NAN, String::new()), None);
            }
        };
        // The frequencies of the head come before the build: on an orbit without a torus, the
        // refinements of the boxes fit noise and can leave the frequencies anywhere.
        let frequencies = frequencies(galaxy, launch).unwrap();
        let start = Instant::now();
        let mut refusals = Vec::new();
        let built = LADDER_TOLERANCES
            .iter()
            .find_map(|&tolerance| match orbit.torus(tolerance) {
                Ok(torus) => Some((tolerance, torus)),
                Err(error) => {
                    refusals.push(format!("{error:?} at {tolerance:.0e}"));
                    None
                }
            });
        let build_time = start.elapsed().as_secs_f64();
        let size = built
            .as_ref()
            .map_or(BOXES[BOXES.len() - 1], |(_, torus)| torus.size);
        let nearest = resonance(frequencies);
        let [low, high] = orbit.radii;
        let measured_e = (high - low) / (high + low);
        let separable = separable_residual(&orbit, size);
        let head = format!(
            "e {e:.2} | height {height:.1} | measured e {measured_e:.3}, z_max {:.3} | \
             Ω_R {:.4}, Ω_z {:.4}, Ω_φ {:.4} | drift {:.1e} | d {:.4} at ({}, {})",
            orbit.largest_height(),
            frequencies.radial,
            frequencies.vertical,
            frequencies.azimuthal,
            orbit.drift(),
            nearest.distance,
            nearest.harmonic[0],
            nearest.harmonic[1],
        );
        let (line, verdict, torus) = match built {
            Some((tolerance, torus)) => {
                let harmonics = torus.harmonics();
                let residual = torus.residual();
                let followed = STARTS
                    .iter()
                    .map(|&(radial, vertical)| {
                        follow(galaxy, &torus, angles(radial, vertical, 2.0))
                    })
                    .fold(
                        Followed {
                            phase: 0.0,
                            vertical_phase: 0.0,
                            energy: 0.0,
                        },
                        Followed::max,
                    );
                let (phase, vertical_phase, gap) =
                    (followed.phase, followed.vertical_phase, followed.energy);
                let vertical = if orbit.linear() {
                    "-".to_owned()
                } else {
                    format!("{vertical_phase:.2e}")
                };
                let grid = energy_on_grid(galaxy, &torus);
                let holds = phase <= TOLERANCE_PHASE
                    && vertical_phase <= TOLERANCE_PHASE
                    && gap.max(grid) <= TOLERANCE_ENERGY;
                let verdict = match (holds, tolerance <= TOLERANCE) {
                    (true, true) => "holds".to_owned(),
                    (true, false) => format!("holds at {tolerance:.0e}"),
                    (false, _) => format!("fails at {tolerance:.0e}"),
                };
                let line = format!(
                    "{head} | box {} tolerance {tolerance:.0e} | R {} z {} θ_R−u {} φ−θ_φ {} | \
                     residual {:.1e}, {:.1e} | separable {separable:.1e} | phase {phase:.2e} \
                     degree, vertical {vertical} degree | energy {gap:.1e}, grid {grid:.1e} | \
                     built in {build_time:.1} s | {verdict}",
                    torus.size,
                    describe(Some(harmonics.radius)),
                    describe(Some(harmonics.height)),
                    describe(Some(harmonics.radial_angle)),
                    describe(Some(harmonics.azimuth)),
                    residual.position,
                    residual.velocity,
                );
                (
                    line,
                    format!("{verdict}, phase {phase:.2e}, vertical {vertical}"),
                    Some(torus),
                )
            }
            None => (
                format!(
                    "{head} | no torus: {} | separable {separable:.1e} at box {size} | refused \
                     in {build_time:.1} s | fails",
                    refusals.join(", ")
                ),
                "no torus".to_owned(),
                None,
            ),
        };
        let comparison = if orbit.linear() {
            format!("e {e:.2} | height {height:.1} | planar: no vertical angle")
        } else {
            let (uniform, local, least) = shapes_in_both_angles(galaxy, &orbit, size, TOLERANCE);
            format!(
                "e {e:.2} | height {height:.1} | box {size} | uniform w: R {} z {} θ_R−u {} \
                 φ−θ_φ {} total {} | local ψ: R {} z {} θ_R−u {} φ−θ_φ {} w−ψ {} total {} | \
                 least ∂ψ/∂w {least:.2}",
                describe(uniform[0]),
                describe(uniform[1]),
                describe(uniform[2]),
                describe(uniform[3]),
                total(&uniform),
                describe(local[0]),
                describe(local[1]),
                describe(local[2]),
                describe(local[3]),
                describe(local[4]),
                total(&local),
            )
        };
        (line, comparison, (nearest.distance, verdict), torus)
    }

    /// The ladder of BACKLOG-44: run in release, alone, `cargo test --release -p
    /// simulation-domain ladder -- --ignored --nocapture`. Each line gives the launch, the
    /// eccentricity and the largest |z| of the orbit, its frequencies in radians per unit of
    /// time (kpc per km/s), their drift between the two halves of the integration, the nearest
    /// resonance; then the box and the tolerance that the torus reached, its terms per series as
    /// terms/cross terms (largest |k|, largest |m|), its residual, the residual of the
    /// separable series, the phase and the energy over 100 radial periods from the three starts,
    /// the energy on the grid, and the verdict.
    #[test]
    #[ignore = "a measurement, to run in release"]
    fn ladder() {
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let rungs: Vec<(f64, f64)> = ECCENTRICITIES
            .into_iter()
            .flat_map(|e| HEIGHTS.into_iter().map(move |height| (e, height)))
            .collect();
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..WORKERS {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&(e, height)) = rungs.get(index) else {
                            break;
                        };
                        let result = rung(&galaxy, e, height);
                        results.lock().unwrap().push((index, result));
                    }
                });
            }
        });
        let mut results = results.into_inner().unwrap();
        results.sort_by_key(|(index, _)| *index);
        println!("The envelope:");
        for (_, (line, _, _, _)) in &results {
            println!("{line}");
        }
        println!("\nThe vertical angle, terms/cross terms per series at {TOLERANCE:.0e}:");
        for (_, (_, comparison, _, _)) in &results {
            println!("{comparison}");
        }
        println!("\nThe distance to the nearest resonance against the verdict:");
        let mut by_distance: Vec<(f64, String, (f64, f64))> = results
            .iter()
            .map(|(index, (_, _, (distance, verdict), _))| {
                (*distance, verdict.clone(), rungs[*index])
            })
            .collect();
        by_distance.sort_by(|one, other| one.0.total_cmp(&other.0));
        for (distance, verdict, (e, height)) in by_distance {
            println!("d {distance:.4} | e {e:.2} | height {height:.1} | {verdict}");
        }
        println!("\nThe time of one evaluation, one core, 1,000,000 evaluations:");
        let share = f64::midpoint(5.0_f64.sqrt(), -1.0);
        for (index, (_, _, _, torus)) in &results {
            let Some(torus) = torus else { continue };
            let (e, height) = rungs[*index];
            let tick = share * TAU / torus.frequencies().radial;
            let rates = torus.rates(tick);
            let mut angles = Angles::default();
            let mut sum = 0.0;
            let start = Instant::now();
            for _ in 0..1_000_000 {
                angles = angles.advanced(rates, 1);
                sum += black_box(torus.evaluate(black_box(angles))).position[0];
            }
            println!(
                "e {e:.2} | height {height:.1} | {:.0} ns ({sum:.3})",
                start.elapsed().as_secs_f64() * 1e3
            );
        }
        instability(&galaxy);
    }

    /// The trace of the monodromy matrix of the linear vertical oscillation about the planar
    /// orbit of `launch`, `d²z/dt² = −∂²Φ/∂z²(R(t), 0) z`, over one radial period: the map of
    /// (z, `v_z`) over a period has determinant one, so the oscillation is stable where
    /// |trace| < 2, with `trace = 2 cos(2π Ω_z/Ω_R)`, and grows by the larger root of
    /// `λ² − trace λ + 1` per period where |trace| > 2: the theory of Floquet of Hill's
    /// equation, Magnus and Winkler, Hill's Equation, 1966, chapter 1.
    fn vertical_monodromy(potential: &impl Potential, launch: Launch) -> f64 {
        let period = sundman_period(potential, launch).unwrap();
        let system = Meridional {
            potential,
            angular_momentum: launch.angular_momentum,
            linear: true,
            stop_at_turn: false,
            launch_acceleration: 0.0,
        };
        let column = |height: f64, speed: f64| {
            let start = State::new(launch.radius, height, 0.0, speed, 0.0, 0.0);
            state_at(system, start, 0.0, period).unwrap()
        };
        column(1.0, 0.0)[1] + column(0.0, 1.0)[3]
    }

    /// The test of the vertical instability of the planar orbits of large eccentricity: the
    /// trace of the monodromy, the ratio `Ω_z/Ω_R` of the linear oscillation and the distance to
    /// a resonance along the eccentricity; then the largest |z| of the orbits launched to
    /// growing heights, for e = 0.9 and, as a control, e = 0.7. Where the plane is stable, the
    /// largest |z| grows with the launch height; where it is unstable, every launch off the
    /// plane grows to the same amplitude within the run.
    fn instability(galaxy: &DiscSpheroidHalo) {
        println!("\nThe vertical stability of the planar orbits:");
        for step in 1..=19 {
            let e = 0.05 * f64::from(step);
            let launch = launch_of(galaxy, SUN, e, 0.0);
            let trace = vertical_monodromy(galaxy, launch);
            let growth = if trace.abs() > 2.0 {
                let root = f64::midpoint(trace.abs(), (trace * trace - 4.0).sqrt());
                format!("unstable, growth {root:.4} per radial period")
            } else {
                "stable".to_owned()
            };
            let frequencies = frequencies(galaxy, launch).unwrap();
            let nearest = resonance(frequencies);
            println!(
                "e {e:.2} | trace {trace:+.6} | Ω_z/Ω_R {:.6} | d {:.2e} at ({}, {}) | {growth}",
                frequencies.vertical / frequencies.radial,
                nearest.distance,
                nearest.harmonic[0],
                nearest.harmonic[1],
            );
        }
        println!("\nThe largest |z| against the launch height, kpc:");
        for e in [0.7, 0.9] {
            for height in [1e-4, 1e-3, 1e-2, 3e-2, 0.1, 0.3] {
                let orbit = Orbit::integrate(galaxy, launch_of(galaxy, SUN, e, height)).unwrap();
                let largest = orbit.largest_height();
                println!(
                    "e {e:.2} | height {height:.0e} | z_max {largest:.3e} | z_max/height \
                     {:.1} | drift {:.1e}",
                    largest / height,
                    orbit.drift(),
                );
            }
        }
    }
}
