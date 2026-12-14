//! The integrator: kick-drift-kick with one shared step, a power of two of the unit of the date
//! (ADR 0022, the option of one shared step inside each interval; STEP-1).
//!
//! One scheme advances two states: the stored state, `Bodies`, whose positions round
//! stochastically with keyed draws (ROUNDING-1, ROUNDING-2), and the reference in binary64,
//! `ReferenceState`, which ROUNDING-4 compares with it. Both take the same steps from the same
//! integrator, and each step evaluates the forces once: the accelerations at the end of a step
//! serve the first half kick of the next.
//!
//! The step is chosen once, at the start, from the shortest dynamical time of the pairs, and stays
//! fixed for the run, so the scheme stays symmetric in time (ADR 0022): a step that followed the
//! state would break the symplectic property of the method (Pelupessy, Jänes and Portegies Zwart,
//! 2012, <https://arxiv.org/abs/1205.5668>). The step levels of STEP-2 and STEP-3 come later.

use crate::bodies::{Bodies, BodiesError};
use crate::catalogue::GravityLevel;
use crate::gravity::{reference_accelerations, shortest_dynamical_time};
use crate::random::{Purpose, Update};
use crate::reference_frame::{ORIGIN_INDEX, power_of_two};
use shared_kernel::{Date, PersistentIdentifier};

/// η, the accuracy parameter of the step: a step lasts at most η τ, where τ is the shortest
/// dynamical time of the pairs, the least √(r³ / (μᵢ + μⱼ)).
///
/// Kick-drift-kick, the Störmer–Verlet method, keeps a modified energy H + Δt² H₂ + O(Δt⁴)
/// over exponentially long times (Hairer, Lubich and Wanner, 2003, Geometric numerical
/// integration illustrated by the Störmer–Verlet method, backward error analysis,
/// <https://doi.org/10.1017/S0962492902000144>). Per unit of reduced mass, H₂ = ∇²U(v, v)/12 −
/// |∇U|²/24, as the harmonic oscillator shows: there kick-drift-kick keeps
/// v² + ω² q² (1 − ω² Δt²/4) exactly. On a Kepler orbit at periapsis, where v is perpendicular to
/// r and v² = μ (1 + e)/r, Δt² H₂ is (Δt/τ)² (1 + 2e)/(12 (1 − e)) of the energy μ/(2a), with τ
/// the dynamical time there, and far smaller near apoapsis; on a circle H₂ stays constant. The
/// energy therefore departs from its initial value by at most about η² (1 + 2e)/(12 (1 − e)):
/// with η = 2⁻⁹, 1.8 × 10⁻⁶ at e = 0.6, 5.7 times below TOLERANCE-ENERGY, and within the
/// tolerance up to e ≈ 0.9. The period errs at the same order: (Δt/τ)²/3 on a circle, since the
/// circle of the scheme turns at a speed lower by (Δt/τ)²/8. CRITERION-GRAVITY-1 and
/// CRITERION-GRAVITY-2 measure both. A power of two keeps η τ exact.
pub const STEP_ACCURACY: f64 = 1.0 / 512.0;

/// A step of the integrator: 2^`exponent` units of the date, each `unit` long in the time unit of
/// the state, seconds for the stored state (STEP-1). The duration is the unit times a power of
/// two, exact, so every date stays an integer and every step the same binary64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    unit: f64,
    exponent: u32,
}

impl Step {
    /// The largest exponent: 2⁶² units, the largest power of two below the largest date.
    pub const LARGEST_EXPONENT: u32 = 62;

    /// The step of 2^`exponent` units of `unit`, or `None` for a unit that is not a positive
    /// normal binary64, an exponent beyond `LARGEST_EXPONENT`, or a duration beyond binary64.
    pub fn new(unit: f64, exponent: u32) -> Option<Self> {
        let step = Self { unit, exponent };
        (unit.is_normal()
            && unit > 0.0
            && exponent <= Self::LARGEST_EXPONENT
            && step.duration().is_finite())
        .then_some(step)
    }

    /// The largest step of a power of two of `unit` not above `bound`, by exact doublings, or
    /// `None` if `bound` is below one unit.
    pub fn largest_within(unit: f64, bound: f64) -> Option<Self> {
        let mut step = Self::new(unit, 0)?;
        if bound.is_nan() || step.duration() > bound {
            return None;
        }
        while let Some(longer) = Self::new(unit, step.exponent + 1) {
            if longer.duration() > bound {
                break;
            }
            step = longer;
        }
        Some(step)
    }

    pub const fn unit(self) -> f64 {
        self.unit
    }

    pub const fn exponent(self) -> u32 {
        self.exponent
    }

    /// The step in units of the date.
    pub const fn units(self) -> i64 {
        1 << self.exponent
    }

    /// The step in the time unit of the state: the unit times 2^`exponent`, exact.
    pub const fn duration(self) -> f64 {
        self.unit * power_of_two(self.exponent as i32)
    }
}

/// The step of a run of `bodies` with the date unit `unit`, in seconds: the largest power of two
/// of the unit not above `STEP_ACCURACY` times the shortest dynamical time of the pairs, computed
/// at the start and kept for the run, or `None` without a pair that pulls or below one unit. It
/// reads the separations at the start: a run that starts far from the closest approach of an
/// orbit takes a longer step than `STEP_ACCURACY` assumes, until the step levels of STEP-3
/// follow the state.
pub fn chosen_step(bodies: &Bodies, unit: f64) -> Option<Step> {
    Step::largest_within(unit, STEP_ACCURACY * shortest_dynamical_time(bodies)?)
}

/// Why the integrator refuses a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegratorError {
    /// An update whose date and draw index do not follow those of the previous update: it would
    /// draw again the words of an earlier update, or leave a rank undrawn.
    UpdateOutOfSequence {
        previous: Option<(Date, u64)>,
        next: (Date, u64),
    },
    /// A date beyond the range of the timeline.
    DateBeyondTheTimeline,
    /// A drift that the bodies refuse; the run ends there, half a kick into its step.
    Bodies(BodiesError),
}

/// The updates of one run, in sequence: each drift draws with the date at its end and its rank
/// among the updates of that date, its draw index (ROUNDING-2). With one shared step of at least
/// one unit, each drift is the first update at its date, of index 0; a frame that sub-cycles in
/// the step of its parent updates several times at one date (STEP-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawSequence {
    seed: u64,
    previous: Option<(Date, u64)>,
}

impl DrawSequence {
    /// The sequence of a universe of seed `seed`, before its first update.
    pub const fn new(seed: u64) -> Self {
        Self {
            seed,
            previous: None,
        }
    }

    /// The update of a drift that ends at `date`, of rank `draw_index` at that date: 0 at a date
    /// later than the previous update, or the previous index plus one at the same date. Any other
    /// is refused, and the sequence stays as it was.
    pub fn update(&mut self, date: Date, draw_index: u64) -> Result<Update, IntegratorError> {
        let follows = match self.previous {
            None => draw_index == 0,
            Some((previous, index)) if date == previous => index.checked_add(1) == Some(draw_index),
            Some((previous, _)) => date > previous && draw_index == 0,
        };
        if !follows {
            return Err(IntegratorError::UpdateOutOfSequence {
                previous: self.previous,
                next: (date, draw_index),
            });
        }
        self.previous = Some((date, draw_index));
        Ok(Update {
            seed: self.seed,
            purpose: Purpose::OffsetAfterDrift,
            draw_index,
            date,
        })
    }
}

/// A state that kick-drift-kick advances.
pub trait State {
    /// The acceleration of each body, in the sequence in which `kick` takes them.
    fn accelerations(&self) -> Vec<[f64; 3]>;

    /// Adds each acceleration times `duration` to the velocity of its body.
    fn kick(&mut self, accelerations: &[[f64; 3]], duration: f64);

    /// Moves each body by its velocity over `duration`, with the draws of `update`.
    fn drift(&mut self, duration: f64, update: Update) -> Result<(), BodiesError>;
}

impl State for Bodies {
    fn accelerations(&self) -> Vec<[f64; 3]> {
        Self::accelerations(self)
    }

    fn kick(&mut self, accelerations: &[[f64; 3]], duration: f64) {
        Self::kick(self, accelerations, duration);
    }

    fn drift(&mut self, duration: f64, update: Update) -> Result<(), BodiesError> {
        Self::drift(self, duration, update)
    }
}

/// The reference in binary64 of ROUNDING-4: positions in metres from the origin of the frame,
/// velocities and mass parameters in binary64, advanced by the reference model of gravity with
/// no rounding but that of binary64, and never sorted again.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceState {
    identifiers: Vec<PersistentIdentifier>,
    positions: Vec<[f64; 3]>,
    velocities: Vec<[f64; 3]>,
    mass_parameters: Vec<f64>,
}

impl ReferenceState {
    /// The state of `bodies` in binary64, in the sequence of their columns. The edge is a power of
    /// two, so a position is exact when its index from the origin and its offset fit within the
    /// 53 bits of binary64 together: always for an offset of zero or of at least 2⁻⁹ edge, since
    /// the index from the origin reaches at most 2²⁰ and the offset keeps 24 bits below its
    /// leading one. A smaller offset in a cell far from the origin rounds, by at most half a step
    /// of binary64 at that distance, 2⁻³³ edge at 2²⁰ edges.
    pub fn from_bodies(bodies: &Bodies) -> Self {
        let edge = bodies.frame().leaf_edge();
        Self {
            identifiers: bodies.identifiers().to_vec(),
            positions: bodies
                .positions()
                .iter()
                .map(|position| {
                    let indices = position.key().indices();
                    std::array::from_fn(|axis| {
                        (f64::from(indices[axis]) - f64::from(ORIGIN_INDEX)
                            + f64::from(position.offset()[axis]))
                            * edge
                    })
                })
                .collect(),
            velocities: bodies.velocities().to_vec(),
            mass_parameters: bodies
                .mass_parameters()
                .iter()
                .map(|each| f64::from(each.cubic_metres_per_square_second()))
                .collect(),
        }
    }

    pub fn identifiers(&self) -> &[PersistentIdentifier] {
        &self.identifiers
    }

    /// In metres from the origin of the frame.
    pub fn positions(&self) -> &[[f64; 3]] {
        &self.positions
    }

    pub fn velocities(&self) -> &[[f64; 3]] {
        &self.velocities
    }

    /// In m³ s⁻².
    pub fn mass_parameters(&self) -> &[f64] {
        &self.mass_parameters
    }
}

impl State for ReferenceState {
    fn accelerations(&self) -> Vec<[f64; 3]> {
        reference_accelerations(&self.positions, &self.mass_parameters)
    }

    fn kick(&mut self, accelerations: &[[f64; 3]], duration: f64) {
        assert_eq!(
            accelerations.len(),
            self.velocities.len(),
            "one acceleration per body"
        );
        for (velocity, acceleration) in self.velocities.iter_mut().zip(accelerations) {
            for (speed, component) in velocity.iter_mut().zip(acceleration) {
                *speed += component * duration;
            }
        }
    }

    /// The reference rounds nothing but binary64: it ignores the draws.
    fn drift(&mut self, duration: f64, _update: Update) -> Result<(), BodiesError> {
        for (position, velocity) in self.positions.iter_mut().zip(&self.velocities) {
            for (coordinate, speed) in position.iter_mut().zip(velocity) {
                *coordinate += speed * duration;
            }
        }
        Ok(())
    }
}

/// One step of a scheme over a state: the accelerations kept from the previous step, which it
/// may replace, the duration of the step, and the update of its drift.
pub(crate) type Scheme<S> = fn(&mut S, &mut Vec<[f64; 3]>, f64, Update) -> Result<(), BodiesError>;

/// One step of kick-drift-kick, the Störmer–Verlet method (ADR 0022): half a kick with the
/// accelerations at the start, kept from the previous step; the drift over the whole step; the
/// accelerations at the end, evaluated after the drift, so in the sequence that its sort leaves;
/// and half a kick with them, which the next step keeps. Its two halves mirror each other, so the
/// scheme is symmetric in time and of second order (Hairer, Lubich and Wanner, 2003,
/// <https://doi.org/10.1017/S0962492902000144>).
pub fn kick_drift_kick<S: State>(
    state: &mut S,
    accelerations: &mut Vec<[f64; 3]>,
    duration: f64,
    update: Update,
) -> Result<(), BodiesError> {
    // A product by a power of two: exact.
    let half = 0.5 * duration;
    state.kick(accelerations, half);
    state.drift(duration, update)?;
    *accelerations = state.accelerations();
    state.kick(accelerations, half);
    Ok(())
}

/// A state advanced by one shared step, from date to date, at one level of resolution of gravity
/// (`crate::catalogue`).
#[derive(Clone, Debug, PartialEq)]
pub struct Integrator<S> {
    state: S,
    step: Step,
    date: Date,
    draws: DrawSequence,
    accelerations: Vec<[f64; 3]>,
    level: GravityLevel,
}

impl<S> Integrator<S> {
    pub const fn state(&self) -> &S {
        &self.state
    }

    pub const fn level(&self) -> GravityLevel {
        self.level
    }

    pub const fn step(&self) -> Step {
        self.step
    }

    pub const fn date(&self) -> Date {
        self.date
    }
}

impl<S: State> Integrator<S> {
    /// `state` at `date`, advanced by `step` at the level `level`, with the draws of the universe
    /// of seed `seed`; the first evaluation of the forces happens here.
    pub fn new(state: S, step: Step, seed: u64, date: Date, level: GravityLevel) -> Self {
        let accelerations = state.accelerations();
        Self {
            state,
            step,
            date,
            draws: DrawSequence::new(seed),
            accelerations,
            level,
        }
    }

    /// Advances the state by one step of the scheme of its level, to the date one step later:
    /// kick-drift-kick at the exact level, with the pulls that the state evaluates, in binary64
    /// for `Bodies` and `ReferenceState`.
    pub fn advance(&mut self) -> Result<(), IntegratorError> {
        let scheme: Scheme<S> = match self.level {
            GravityLevel::Exact => kick_drift_kick,
        };
        self.advance_with(scheme)
    }

    /// The step with the scheme `scheme`, which a test replaces with a scheme of first order.
    pub(crate) fn advance_with(&mut self, scheme: Scheme<S>) -> Result<(), IntegratorError> {
        let end = Date {
            units: self
                .date
                .units
                .checked_add(self.step.units())
                .ok_or(IntegratorError::DateBeyondTheTimeline)?,
        };
        // One shared step of at least one unit: the drift is the first update at its end.
        let update = self.draws.update(end, 0)?;
        scheme(
            &mut self.state,
            &mut self.accelerations,
            self.step.duration(),
            update,
        )
        .map_err(IntegratorError::Bodies)?;
        self.date = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{
        Fixture, SECONDARY, SEED, Snapshot, body_of, cross, difference, norm, observe,
        pair_by_hand, relative, sun_earth, two_body_eccentric,
    };
    use crate::reference_frame::{CellKey, Position, ReferenceFrame};
    use crate::rounding::round_stochastically;
    use std::cell::Cell;
    use std::f64::consts::TAU;
    use std::time::Instant;

    /// The tolerances of documentation/reference/specification/gravity.md.
    const TOLERANCE_PERIOD: f64 = 1e-5;
    const TOLERANCE_ENERGY: f64 = 1e-5;
    const TOLERANCE_MOMENTUM: f64 = 1e-12;
    const TOLERANCE_ANGULAR_MOMENTUM: f64 = 1e-6;
    /// TOLERANCE-PHASE, in degrees after 100 orbits.
    const TOLERANCE_PHASE: f64 = 1.0;
    /// A quarter period of `pair-by-hand`, in units of its date.
    const QUARTER_PERIOD: i64 = 1 << 18;

    /// The dates at which an observable crosses zero upwards, each interpolated linearly between
    /// the two steps around it.
    #[derive(Default)]
    struct Crossings {
        previous: Option<(f64, f64)>,
        dates: Vec<f64>,
    }

    impl Crossings {
        fn observe(&mut self, date: f64, value: f64) {
            if let Some((before, last)) = self.previous
                && last < 0.0
                && value >= 0.0
            {
                self.dates
                    .push(before + (date - before) * (-last / (value - last)));
            }
            self.previous = Some((date, value));
        }

        /// The periods between the start, a passage, and each crossing, relative to `period`:
        /// the largest deviation and the mean period.
        fn periods(&self, period: f64) -> (f64, f64) {
            let mut start = 0.0;
            let mut largest = 0.0_f64;
            for date in &self.dates {
                largest = largest.max(((date - start) / period - 1.0).abs());
                start = *date;
            }
            (largest, start / self.dates.len() as f64)
        }
    }

    fn date_of<S>(integrator: &Integrator<S>) -> f64 {
        integrator.date().units as f64 * integrator.step().unit()
    }

    /// A scheme of first order, a kick then a drift with the accelerations at the start of the
    /// step: the seeded fault of the check of the order (FAULT-1).
    fn kick_drift<S: State>(
        state: &mut S,
        accelerations: &mut Vec<[f64; 3]>,
        duration: f64,
        update: Update,
    ) -> Result<(), BodiesError> {
        *accelerations = state.accelerations();
        state.kick(accelerations, duration);
        state.drift(duration, update)
    }

    /// The distance of B from (0, ½) after a quarter period of `pair-by-hand`, relative to the
    /// radius of its orbit, ½, at steps of 2^`exponent` units, on the stored state.
    fn quarter_period_error(scheme: Scheme<Bodies>, exponent: u32) -> f64 {
        let fixture = pair_by_hand();
        let mut integrator = fixture.integrator(fixture.step_of(exponent));
        while integrator.date().units < QUARTER_PERIOD {
            integrator.advance_with(scheme).unwrap();
        }
        assert_eq!(integrator.date().units, QUARTER_PERIOD);
        let (position, _) = body_of(&integrator.state().snapshot(), SECONDARY);
        norm(difference(position, [0.0, 0.5, 0.0])) / 0.5
    }

    #[test]
    fn a_step_is_the_largest_power_of_two_of_the_unit_within_its_bound() {
        let unit = 0.75;
        let step = Step::largest_within(unit, 0.75 * 1_024.0).unwrap();
        assert_eq!((step.exponent(), step.units()), (10, 1_024));
        assert_eq!(step.duration(), 768.0);
        let below = f64::from_bits(768.0_f64.to_bits() - 1);
        assert_eq!(Step::largest_within(unit, below).unwrap().exponent(), 9);
        assert_eq!(Step::largest_within(unit, 0.75).unwrap().exponent(), 0);
        assert_eq!(Step::largest_within(unit, 0.7), None);
        assert_eq!(Step::largest_within(unit, f64::NAN), None);
        let longest = Step::largest_within(1.0, f64::INFINITY).unwrap();
        assert_eq!(longest.exponent(), Step::LARGEST_EXPONENT);
        assert_eq!(Step::new(1.0, Step::LARGEST_EXPONENT + 1), None);
        assert_eq!(Step::new(0.0, 0), None);
        assert_eq!(Step::new(-1.0, 0), None);
    }

    /// A drift draws with the date at its end and its rank at that date: the sequence refuses an
    /// earlier date, a rank drawn already, a skipped rank, and a later date at a rank other than 0.
    #[test]
    fn the_draws_refuse_an_update_that_does_not_follow_the_previous_one() {
        let date = |units| Date { units };
        let mut draws = DrawSequence::new(7);
        assert!(draws.update(date(4), 1).is_err());
        let first = draws.update(date(4), 0).unwrap();
        assert_eq!((first.seed, first.date, first.draw_index), (7, date(4), 0));
        for (refused_date, refused_index) in [(3, 0), (4, 0), (4, 2), (5, 1)] {
            assert_eq!(
                draws.update(date(refused_date), refused_index),
                Err(IntegratorError::UpdateOutOfSequence {
                    previous: Some((date(4), 0)),
                    next: (date(refused_date), refused_index),
                })
            );
        }
        assert_eq!(draws.update(date(4), 1).unwrap().draw_index, 1);
        assert_eq!(draws.update(date(8), 0).unwrap().date, date(8));
    }

    /// A state that records what the integrator asks of it.
    #[derive(Default)]
    struct Recorder {
        evaluations: Cell<usize>,
        kicks: Vec<f64>,
        drifts: Vec<(f64, Update)>,
    }

    impl State for Recorder {
        fn accelerations(&self) -> Vec<[f64; 3]> {
            self.evaluations.set(self.evaluations.get() + 1);
            Vec::new()
        }

        fn kick(&mut self, _accelerations: &[[f64; 3]], duration: f64) {
            self.kicks.push(duration);
        }

        fn drift(&mut self, duration: f64, update: Update) -> Result<(), BodiesError> {
            self.drifts.push((duration, update));
            Ok(())
        }
    }

    /// Each step evaluates the forces once, kicks twice by half the step around one drift, and
    /// keys its drift by the date at its end, at the draw index 0; the dates are exact integers.
    #[test]
    fn each_step_evaluates_the_forces_once_and_keys_its_drift_by_the_date_at_its_end() {
        let step = Step::new(0.5, 2).unwrap();
        let mut integrator = Integrator::new(
            Recorder::default(),
            step,
            11,
            Date { units: 100 },
            GravityLevel::Exact,
        );
        for _ in 0..3 {
            integrator.advance().unwrap();
        }
        let recorder = integrator.state();
        assert_eq!(recorder.evaluations.get(), 1 + 3);
        assert_eq!(recorder.kicks, [1.0; 6]);
        let keys: Vec<_> = recorder
            .drifts
            .iter()
            .map(|(duration, update)| (*duration, update.date.units, update.draw_index))
            .collect();
        assert_eq!(keys, [(2.0, 104, 0), (2.0, 108, 0), (2.0, 112, 0)]);
        assert_eq!(integrator.date(), Date { units: 112 });
        let mut late = Integrator::new(
            Recorder::default(),
            step,
            11,
            Date {
                units: i64::MAX - 3,
            },
            GravityLevel::Exact,
        );
        assert_eq!(late.advance(), Err(IntegratorError::DateBeyondTheTimeline));
    }

    /// ROUNDING-4 over one orbit of `pair-by-hand` at 1 024 steps: the stored state and the
    /// reference in binary64, from the same bodies through the same steps of the same scheme,
    /// end within 10⁻⁶ of the radius of each other, and apart: the stored state rounds.
    #[test]
    fn the_stored_state_follows_the_reference_in_binary64_through_the_same_steps() {
        let fixture = pair_by_hand();
        let step = fixture.step_of(10);
        let (mut stored, mut reference) = (fixture.integrator(step), fixture.reference(step));
        for _ in 0..1_024 {
            stored.advance().unwrap();
            reference.advance().unwrap();
        }
        assert_eq!(stored.date(), reference.date());
        let [stored, reference] = [stored.state().snapshot(), reference.state().snapshot()]
            .map(|state| body_of(&state, SECONDARY).0);
        let gap = norm(difference(stored, reference)) / 0.5;
        println!(
            "after one orbit, B in the stored state lies {gap:.3e} of the radius from B in the reference"
        );
        assert!(gap <= 1e-6);
        assert!(gap > 0.0, "compared with itself");
    }

    /// CRITERION-GRAVITY-1: `sun-earth` on the stored state, at the step that the recipe chooses,
    /// 100 periods between successive passages of the Earth, relative to the Sun, through the axis
    /// x on its positive side, the angle at which it starts. Each passage is interpolated linearly
    /// between the two steps around it: on the axis, the component y of the acceleration, −μ y/r³,
    /// vanishes, so y is linear in the date to the second order, and the interpolation errs by
    /// about Δt (Δt/τ)²/6, 1.15 × 10⁻¹⁰ of the period with τ = 1/n, ten thousand times within
    /// TOLERANCE-PERIOD. Declared before the run: each period within
    /// TOLERANCE-PERIOD of the formula, and the largest deviation not exactly zero.
    #[test]
    fn criterion_gravity_1_sun_earth_returns_to_its_angle_within_the_tolerance_of_the_period() {
        let started = Instant::now();
        let fixture = sun_earth();
        let step = chosen_step(&fixture.bodies(), fixture.unit).unwrap();
        assert_eq!(step, fixture.step());
        let mut integrator = fixture.integrator(step);
        let horizon = fixture.steps_for(f64::from(fixture.orbits) + 1.0, step);
        let mut crossings = Crossings::default();
        let mut steps = 0;
        while crossings.dates.len() < 100 && steps < horizon {
            integrator.advance().unwrap();
            steps += 1;
            let (separation, _) = relative(&integrator.state().snapshot());
            if separation[0] > 0.0 {
                crossings.observe(date_of(&integrator), separation[1]);
            }
        }
        assert_eq!(crossings.dates.len(), 100);
        let (largest, mean) = crossings.periods(fixture.period);
        println!(
            "sun-earth: step 2^{} s, {steps} steps; mean period {:.9} days against {:.9} days, \
             {:.3e} relative; largest deviation of one period {largest:.3e}, against \
             {TOLERANCE_PERIOD:e}; {:.1} s",
            step.exponent(),
            mean / 86_400.0,
            fixture.period / 86_400.0,
            mean / fixture.period - 1.0,
            started.elapsed().as_secs_f64()
        );
        assert!(largest <= TOLERANCE_PERIOD);
        assert!(largest > 0.0, "compared with itself");
    }

    /// The largest relative deviations of a run of `two-body-eccentric`: period, energy,
    /// momentum and angular momentum.
    struct Deviations {
        period: f64,
        energy: f64,
        momentum: f64,
        angular_momentum: f64,
    }

    /// CRITERION-GRAVITY-2 over `fixture` on a state: the periods between successive passages at
    /// periapsis, where s = r · v, the product of the relative position and velocity, crosses
    /// zero upwards. s = r ṙ is odd in time around the periapsis of a Kepler orbit, so its second
    /// derivative vanishes there, and the linear interpolation errs at the third order, as in
    /// CRITERION-GRAVITY-1. The energy, the momentum and the angular momentum follow at each step.
    fn eccentric_run<S: State + Snapshot>(
        fixture: &Fixture,
        mut integrator: Integrator<S>,
    ) -> Deviations {
        let start = observe(&integrator.state().snapshot());
        let horizon = fixture.steps_for(f64::from(fixture.orbits) + 1.0, integrator.step());
        let mut crossings = Crossings::default();
        let (mut energy, mut momentum, mut angular_momentum) = (0.0_f64, 0.0_f64, 0.0_f64);
        let mut steps = 0;
        while crossings.dates.len() < 100 && steps < horizon {
            integrator.advance().unwrap();
            steps += 1;
            let state = integrator.state().snapshot();
            let (separation, velocity) = relative(&state);
            let radial: f64 = (0..3).map(|axis| separation[axis] * velocity[axis]).sum();
            crossings.observe(date_of(&integrator), radial);
            let observed = observe(&state);
            energy = energy.max(((observed.energy - start.energy) / start.energy).abs());
            momentum = momentum.max(norm(observed.momentum) / start.momentum_scale);
            angular_momentum = angular_momentum.max(
                norm(difference(
                    observed.angular_momentum,
                    start.angular_momentum,
                )) / start.angular_momentum_scale,
            );
        }
        assert_eq!(crossings.dates.len(), 100);
        Deviations {
            period: crossings.periods(fixture.period).0,
            energy,
            momentum,
            angular_momentum,
        }
    }

    /// CRITERION-GRAVITY-2: `two-body-eccentric` on the stored state, at the step that the recipe
    /// chooses, over 100 periods at periapsis. Declared before the run: each period within
    /// TOLERANCE-PERIOD of the formula; the largest deviation of `E_μ` within TOLERANCE-ENERGY of
    /// the initial energy, near (Δt/τ)² (1 + 2e)/(12 (1 − e)) (`STEP_ACCURACY`); the largest |`P_μ`|
    /// within TOLERANCE-MOMENTUM of the initial Σ μ |v|; the largest change of `L_μ` within
    /// TOLERANCE-ANGULAR-MOMENTUM of the initial Σ μ |r × v|; none of them exactly zero, since
    /// the offsets round stochastically and the pulls of a pair round apart in binary64.
    #[test]
    fn criterion_gravity_2_two_body_eccentric_keeps_its_period_its_energy_and_its_momenta() {
        let started = Instant::now();
        let fixture = two_body_eccentric();
        let bodies = fixture.bodies();
        let step = chosen_step(&bodies, fixture.unit).unwrap();
        assert_eq!(step, fixture.step());
        let periapsis_time = shortest_dynamical_time(&bodies).unwrap();
        let eccentricity = 0.6;
        let predicted = (step.duration() / periapsis_time).powi(2) * (1.0 + 2.0 * eccentricity)
            / (12.0 * (1.0 - eccentricity));
        let deviations = eccentric_run(&fixture, fixture.integrator(step));
        println!(
            "two-body-eccentric: step 2^{} s, {:.0} steps per orbit; largest deviation of a \
             period {:.3e} against {TOLERANCE_PERIOD:e}; of the energy {:.3e} against \
             {TOLERANCE_ENERGY:e}, predicted {predicted:.3e}; momentum {:.3e} \
             against {TOLERANCE_MOMENTUM:e}; change of angular momentum {:.3e} against \
             {TOLERANCE_ANGULAR_MOMENTUM:e}; {:.1} s",
            step.exponent(),
            fixture.period / step.duration(),
            deviations.period,
            deviations.energy,
            deviations.momentum,
            deviations.angular_momentum,
            started.elapsed().as_secs_f64()
        );
        assert!(deviations.period <= TOLERANCE_PERIOD);
        assert!(deviations.energy <= TOLERANCE_ENERGY);
        assert!(deviations.momentum <= TOLERANCE_MOMENTUM);
        assert!(deviations.angular_momentum <= TOLERANCE_ANGULAR_MOMENTUM);
        let floors = [
            deviations.period,
            deviations.energy,
            deviations.momentum,
            deviations.angular_momentum,
        ];
        assert!(
            floors.iter().all(|each| *each > 0.0),
            "compared with itself"
        );
    }

    /// CRITERION-GRAVITY-5: `pair-by-hand` on the stored state at 1 024 steps per orbit, 2¹⁰
    /// units, over 100 orbits. Declared before the run: the position of B after a quarter period,
    /// printed, at a distance from (0, ½) above zero; the largest deviation of `E_μ` from −⅛, relative
    /// to ⅛, within TOLERANCE-ENERGY and above zero; the angle swept by the relative orbit within
    /// TOLERANCE-PHASE of 100 turns, and not exactly 100 turns. The columns change their sequence
    /// on the way, so the accelerations kept between steps must follow the sorts of the drifts.
    #[test]
    fn criterion_gravity_5_pair_by_hand_keeps_its_energy_and_its_phase_over_100_orbits() {
        let started = Instant::now();
        let fixture = pair_by_hand();
        let step = fixture.step_of(10);
        let steps = fixture.steps_for(f64::from(fixture.orbits), step);
        assert_eq!(steps, 102_400);
        let mut integrator = fixture.integrator(step);
        let mut previous = relative(&integrator.state().snapshot()).0;
        let (mut quarter, mut energy, mut swept, mut reordered) = (None, 0.0_f64, 0.0, 0);
        for _ in 0..steps {
            let sequence = integrator.state().identifiers().to_vec();
            integrator.advance().unwrap();
            reordered += usize::from(integrator.state().identifiers() != sequence);
            let state = integrator.state().snapshot();
            if integrator.date().units == QUARTER_PERIOD {
                quarter = Some(body_of(&state, SECONDARY).0);
            }
            energy = energy.max((observe(&state).energy + 0.125).abs() / 0.125);
            let separation = relative(&state).0;
            let turn = previous[0] * separation[1] - previous[1] * separation[0];
            let along = previous[0] * separation[0] + previous[1] * separation[1];
            swept += turn.atan2(along);
            previous = separation;
        }
        assert_eq!(integrator.date().units, 100 << 20);
        let quarter = quarter.unwrap();
        let distance = norm(difference(quarter, [0.0, 0.5, 0.0])) / 0.5;
        let phase = swept.to_degrees() - 36_000.0;
        println!(
            "pair-by-hand at 1 024 steps per orbit: B after a quarter period at ({:.9}, {:.9}), \
             {distance:.3e} of the radius from (0, ½); largest deviation of the energy \
             {energy:.3e} of ⅛, against {TOLERANCE_ENERGY:e}; angle swept after 100 orbits \
             100 turns {phase:+.6}°, against ±{TOLERANCE_PHASE}°; {reordered} steps reordered \
             the columns; {:.1} s",
            quarter[0],
            quarter[1],
            started.elapsed().as_secs_f64()
        );
        assert!(energy <= TOLERANCE_ENERGY);
        assert!(phase.abs() <= TOLERANCE_PHASE);
        assert!(reordered > 0, "the columns never changed their sequence");
        assert!(
            distance > 0.0 && energy > 0.0 && phase != 0.0,
            "compared with itself"
        );
    }

    /// CRITERION-GRAVITY-5, the order: kick-drift-kick is of second order, so the error of the
    /// position of B after a quarter period at 512 steps per orbit is about 4 times that at
    /// 1 024; a scheme of first order, the seeded fault, gives about 2. Declared before the run:
    /// the ratio of kick-drift-kick within [3.6, 4.4], that of the fault within [1.8, 2.2], and
    /// no error exactly zero.
    #[test]
    fn criterion_gravity_5_the_error_falls_as_the_square_of_the_step_and_a_first_order_fault_does_not()
     {
        let [fine, coarse] =
            [10, 11].map(|exponent| quarter_period_error(kick_drift_kick, exponent));
        let [fault_fine, fault_coarse] =
            [10, 11].map(|exponent| quarter_period_error(kick_drift, exponent));
        let (order, fault) = (coarse / fine, fault_coarse / fault_fine);
        println!(
            "error of B after a quarter period, relative to the radius: kick-drift-kick \
             {coarse:.3e} at 512 and {fine:.3e} at 1 024 steps per orbit, a ratio of \
             {order:.4}; first-order fault {fault_coarse:.3e} and {fault_fine:.3e}, a ratio of \
             {fault:.4}"
        );
        assert!((3.6..=4.4).contains(&order), "{order}");
        assert!((1.8..=2.2).contains(&fault), "{fault}");
        assert!(fine > 0.0 && fault_fine > 0.0, "compared with itself");
    }

    /// A stored state that a test may wrap: the columns that it advances.
    trait Stored {
        fn columns(&self) -> &Bodies;
    }

    impl Stored for Bodies {
        fn columns(&self) -> &Bodies {
            self
        }
    }

    /// The stored state whose kernel reads each separation through `separation`, through the
    /// seam of `Bodies::accelerations_with`; its kicks and drifts are those of `Bodies`.
    struct Separated {
        bodies: Bodies,
        separation: fn(&ReferenceFrame, Position, Position) -> [f64; 3],
    }

    impl State for Separated {
        fn accelerations(&self) -> Vec<[f64; 3]> {
            self.bodies.accelerations_with(self.separation)
        }

        fn kick(&mut self, accelerations: &[[f64; 3]], duration: f64) {
            self.bodies.kick(accelerations, duration);
        }

        fn drift(&mut self, duration: f64, update: Update) -> Result<(), BodiesError> {
            self.bodies.drift(duration, update)
        }
    }

    impl Stored for Separated {
        fn columns(&self) -> &Bodies {
            &self.bodies
        }
    }

    /// How a configuration of CRITERION-ARCHITECTURE-21 evaluates the forces.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Forces {
        /// The kernel of the state: each pair in binary64, from the separations of the keys.
        Binary64,
        /// The kernel in binary32: each pair in binary32, sums in binary64.
        Binary32,
    }

    /// The precision in which a configuration of CRITERION-ARCHITECTURE-21 stores the velocities.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Velocities {
        /// As ADR 0031 decides.
        Binary64,
        /// The witness V32: binary32, rounded stochastically after each kick.
        Binary32,
    }

    /// How a witness of CRITERION-ARCHITECTURE-21 must fail.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Witness {
        /// Already after 100 orbits, on an error or the other.
        After100Orbits,
        /// On the error of phase extrapolated to `LUNAR_CENTURY_ORBITS` only: both errors within
        /// their tolerances after 100 orbits, the energy extrapolated too.
        PhaseExtrapolated,
    }

    /// One configuration of the stored state that CRITERION-ARCHITECTURE-21 compares with the
    /// reference; the offsets stay binary32, rounded stochastically, in every one. The
    /// barycentric velocities of the fixture start multiplied by `initial_velocity_scale`. A
    /// configuration that is no witness is the candidate or a measurement reported without a
    /// verdict.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Configuration {
        name: &'static str,
        forces: Forces,
        velocities: Velocities,
        initial_velocity_scale: f64,
        witness: Option<Witness>,
    }

    /// The state as the kernel of the state and ADR 0031 store it.
    const F64: Configuration = Configuration {
        name: "F64",
        forces: Forces::Binary64,
        velocities: Velocities::Binary64,
        initial_velocity_scale: 1.0,
        witness: None,
    };
    /// The velocities in binary32, the option that ADR 0031 rejected.
    const V32: Configuration = Configuration {
        name: "V32 with F64",
        forces: Forces::Binary64,
        velocities: Velocities::Binary32,
        initial_velocity_scale: 1.0,
        witness: Some(Witness::After100Orbits),
    };
    /// ε of the witness W: its initial velocities scaled by 1 + ε.
    const W_EPSILON: f64 = 6.94e-8;
    /// The analytic witness of the extrapolation of the phase: the state of F64 on an orbit
    /// slightly longer than that of the reference.
    const W: Configuration = Configuration {
        name: "W",
        forces: Forces::Binary64,
        velocities: Velocities::Binary64,
        initial_velocity_scale: 1.0 + W_EPSILON,
        witness: Some(Witness::PhaseExtrapolated),
    };
    /// The kernel in binary32, reported beside the others.
    const F32: Configuration = Configuration {
        name: "F32",
        forces: Forces::Binary32,
        velocities: Velocities::Binary64,
        initial_velocity_scale: 1.0,
        witness: None,
    };

    /// The configuration that CRITERION-ARCHITECTURE-21 asserts: it passes, and every witness
    /// fails as it must. `None` would leave only the floor asserted.
    const CANDIDATE: Option<Configuration> = Some(F64);

    /// The draw indices of the two half kicks of the witness with velocities in binary32, at the
    /// start and at the end of a step. A `DrawSequence` gives the drifts of one date the ranks 0,
    /// 1, 2 and so on, which never reach these, and the key of a draw chains the index through
    /// bijections (`crate::random`), so these keys differ from the key of every drift of the
    /// same seed and purpose. With the identifier and the date in the counter, no pair of key and
    /// counter serves twice: each date has one drift, one half kick that ends a step and one that
    /// starts the next. The purpose stays that of the drift: a code of its own would take a value
    /// from the generator, which is versioned (ADR 0032), for a test.
    const KICK_AT_START: u64 = u64::MAX - 1;
    const KICK_AT_END: u64 = u64::MAX;

    /// The stored state in one configuration. It keeps the seed and the date of its last drift,
    /// which the draws of the velocities in binary32 need and a kick does not receive.
    struct Configured {
        bodies: Bodies,
        configuration: Configuration,
        seed: u64,
        date: Date,
        drifted: bool,
    }

    impl Configured {
        /// `bodies` in `configuration`, their velocities multiplied by its initial scale, in
        /// binary64.
        fn new(bodies: &Bodies, configuration: Configuration, seed: u64) -> Self {
            let scaled = (0..bodies.len()).map(|index| {
                let mut body = bodies.body(index).unwrap();
                body.velocity = body
                    .velocity
                    .map(|speed| speed * configuration.initial_velocity_scale);
                body
            });
            Self {
                bodies: Bodies::new(bodies.frame(), scaled).unwrap(),
                configuration,
                seed,
                date: Date { units: 0 },
                drifted: false,
            }
        }
    }

    impl State for Configured {
        fn accelerations(&self) -> Vec<[f64; 3]> {
            match self.configuration.forces {
                Forces::Binary64 => self.bodies.accelerations(),
                Forces::Binary32 => self.bodies.binary32_accelerations().unwrap(),
            }
        }

        /// With velocities in binary32, each velocity and its increment add in binary64, and the
        /// sum rounds stochastically to binary32 with the keyed draws of its body; the velocities
        /// of the fixture, at the start, are those of the reference.
        fn kick(&mut self, accelerations: &[[f64; 3]], duration: f64) {
            if self.configuration.velocities == Velocities::Binary64 {
                self.bodies.kick(accelerations, duration);
                return;
            }
            let update = Update {
                seed: self.seed,
                purpose: Purpose::OffsetAfterDrift,
                draw_index: if self.drifted {
                    KICK_AT_END
                } else {
                    KICK_AT_START
                },
                date: self.date,
            };
            self.drifted = false;
            let bodies = (0..self.bodies.len()).map(|index| {
                let mut body = self.bodies.body(index).unwrap();
                let words = update.draw(body.identifier);
                body.velocity = std::array::from_fn(|axis| {
                    let sum = body.velocity[axis] + accelerations[index][axis] * duration;
                    f64::from(round_stochastically(sum, words[axis]))
                });
                body
            });
            // The keys do not change, so the columns keep their sequence, which the
            // accelerations follow.
            self.bodies = Bodies::new(self.bodies.frame(), bodies).unwrap();
        }

        fn drift(&mut self, duration: f64, update: Update) -> Result<(), BodiesError> {
            self.bodies.drift(duration, update)?;
            (self.date, self.drifted) = (update.date, true);
            Ok(())
        }
    }

    impl Stored for Configured {
        fn columns(&self) -> &Bodies {
            &self.bodies
        }
    }

    /// The matched seeds of CRITERION-ARCHITECTURE-21, eight as SAMPLING-5 asks: the seed of the
    /// fixtures and the seven after it.
    fn seeds() -> [u64; 8] {
        std::array::from_fn(|index| SEED + index as u64)
    }

    /// The orbits after which CRITERION-ARCHITECTURE-21 samples the errors: 10^(i/6) for i from 0
    /// to 12, rounded to whole orbits, the repeated 1 dropped, so that the dates spread evenly in
    /// logarithm from one orbit to 100, each at the angle where the orbit started.
    const GROWTH_ORBITS: [u32; 12] = [1, 2, 3, 5, 7, 10, 15, 22, 32, 46, 68, 100];

    /// The horizon of the extrapolation, in orbits: a century of the Moon, 36 525 days over its
    /// sidereal month of 27.321 66 days, 1 336.85 orbits, rounded (RESOLUTION-16). The sidereal
    /// month: Espenak, Eclipses and the Moon's orbit, NASA Goddard Space Flight Center, section
    /// 4.1, <https://eclipse.gsfc.nasa.gov/SEhelp/moonorbit.html>.
    const LUNAR_CENTURY_ORBITS: f64 = 1_337.0;

    /// The quantile 0.995 of the Student t distribution with 7 degrees of freedom, for a
    /// two-sided interval at 99 % from 8 runs: NIST/SEMATECH e-Handbook of Statistical Methods,
    /// 1.3.6.7.2, <https://www.itl.nist.gov/div898/handbook/eda/section3/eda3672.htm>.
    const STUDENT_QUANTILE: f64 = 3.499;

    /// The reference in binary64 of a fixture, from the bits of its stored state, masses
    /// included: `E_μ` at the start, then `E_μ` and the relative position after each step of
    /// `GROWTH_ORBITS`. It ignores the draws, so one run serves every seed and configuration.
    struct ReferenceRun {
        initial_energy: f64,
        energies: Vec<f64>,
        separations: Vec<[f64; 3]>,
    }

    fn reference_run(fixture: &Fixture, growth_steps: &[u64]) -> ReferenceRun {
        let mut reference = fixture.reference(fixture.step());
        let initial_energy = observe(reference.state()).energy;
        let (mut energies, mut separations) = (Vec::new(), Vec::new());
        for step in 1..=growth_steps[growth_steps.len() - 1] {
            reference.advance().unwrap();
            if growth_steps.contains(&step) {
                energies.push(observe(reference.state()).energy);
                separations.push(relative(reference.state()).0);
            }
        }
        ReferenceRun {
            initial_energy,
            energies,
            separations,
        }
    }

    /// One stored run against the reference after each step of `GROWTH_ORBITS`: the error of
    /// energy, (`E_μ` stored − `E_μ` reference) / |`E_μ` at the start|, and the error of phase,
    /// the angle in degrees between the relative positions of the two runs. Beside them, reported
    /// and not judged, the largest change of `L_μ` of the stored run over every step, relative to
    /// its Σ μ |r × v| at the start, as CRITERION-GRAVITY-2 measures it.
    #[derive(Clone, Debug, PartialEq)]
    struct Departure {
        energy: Vec<f64>,
        phase: Vec<f64>,
        angular_momentum: f64,
    }

    fn departure<S: State + Stored>(
        mut stored: Integrator<S>,
        reference: &ReferenceRun,
        growth_steps: &[u64],
    ) -> Departure {
        let scale = reference.initial_energy.abs();
        let start = observe(&stored.state().columns().snapshot());
        let (mut energy, mut phase, mut angular_momentum) = (Vec::new(), Vec::new(), 0.0_f64);
        for step in 1..=growth_steps[growth_steps.len() - 1] {
            stored.advance().unwrap();
            let state = stored.state().columns().snapshot();
            let observed = observe(&state);
            angular_momentum = angular_momentum.max(
                norm(difference(
                    observed.angular_momentum,
                    start.angular_momentum,
                )) / start.angular_momentum_scale,
            );
            if !growth_steps.contains(&step) {
                continue;
            }
            let index = energy.len();
            energy.push((observed.energy - reference.energies[index]) / scale);
            let (separation, expected) = (relative(&state).0, reference.separations[index]);
            let along: f64 = (0..3).map(|axis| separation[axis] * expected[axis]).sum();
            phase.push(norm(cross(separation, expected)).atan2(along).to_degrees());
        }
        Departure {
            energy,
            phase,
            angular_momentum,
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Verdict {
        Pass,
        Fail,
        Inconclusive,
    }

    /// The exponent of the growth of the root mean square over the runs of one error: the slope
    /// of the least-squares line of its logarithm on the logarithm of the date, over every date,
    /// with its interval at 99 %, the slope ± t s, where s² = (n − 1)/n Σᵢ (bᵢ − b̄)² is the
    /// variance of the jackknife over the n slopes bᵢ without run i (Efron and Tibshirani, 1993,
    /// An introduction to the bootstrap, chapter 11, <https://doi.org/10.1201/9780429246593>).
    #[derive(Clone, Copy, Debug)]
    struct Growth {
        exponent: f64,
        low: f64,
        high: f64,
    }

    /// The root mean square over `runs` of their error at the date `index`.
    fn root_mean_square_at(runs: &[&Vec<f64>], index: usize) -> f64 {
        (runs.iter().map(|run| run[index] * run[index]).sum::<f64>() / runs.len() as f64).sqrt()
    }

    impl Growth {
        fn of(dates: &[f64], runs: &[&Vec<f64>]) -> Self {
            assert_eq!(runs.len(), 8, "the quantile of t holds for 8 runs");
            let slope = |kept: &[&Vec<f64>]| {
                let points: Vec<(f64, f64)> = dates
                    .iter()
                    .enumerate()
                    .map(|(index, date)| (date.ln(), root_mean_square_at(kept, index).ln()))
                    .collect();
                let count = points.len() as f64;
                let mean_x = points.iter().map(|point| point.0).sum::<f64>() / count;
                let mean_y = points.iter().map(|point| point.1).sum::<f64>() / count;
                let covariance: f64 = points
                    .iter()
                    .map(|(x, y)| (x - mean_x) * (y - mean_y))
                    .sum();
                let variance: f64 = points.iter().map(|(x, _)| (x - mean_x).powi(2)).sum();
                covariance / variance
            };
            let exponent = slope(runs);
            let left_out: Vec<f64> = (0..runs.len())
                .map(|out| {
                    let mut kept = runs.to_vec();
                    kept.remove(out);
                    slope(&kept)
                })
                .collect();
            let count = runs.len() as f64;
            let mean = left_out.iter().sum::<f64>() / count;
            let deviations: f64 = left_out.iter().map(|each| (each - mean).powi(2)).sum();
            let half_width = STUDENT_QUANTILE * ((count - 1.0) / count * deviations).sqrt();
            Self {
                exponent,
                low: exponent - half_width,
                high: exponent + half_width,
            }
        }
    }

    /// One error of one configuration, judged: its root mean square after 100 orbits against its
    /// tolerance, then extrapolated to `LUNAR_CENTURY_ORBITS` by the upper bound of its exponent.
    /// The extrapolation passes if the upper bound keeps it within the tolerance, fails if the
    /// lower bound does not, and is inconclusive if the interval holds the exponent at which it
    /// meets the tolerance (VERDICT-2).
    #[derive(Clone, Copy, Debug)]
    struct Assessment {
        /// The root mean square after 100 orbits.
        last: f64,
        /// The largest magnitude after 100 orbits, and its seed.
        worst: (f64, u64),
        growth: Growth,
        tolerance: f64,
    }

    impl Assessment {
        fn of(dates: &[f64], runs: &[&Vec<f64>], tolerance: f64) -> Self {
            let last_index = dates.len() - 1;
            let worst = seeds()
                .into_iter()
                .zip(runs)
                .map(|(seed, run)| (run[last_index].abs(), seed))
                .fold(
                    (0.0, 0),
                    |worst, each| if each.0 > worst.0 { each } else { worst },
                );
            Self {
                last: root_mean_square_at(runs, last_index),
                worst,
                growth: Growth::of(dates, runs),
                tolerance,
            }
        }

        /// The root mean square extrapolated from 100 orbits with `exponent`.
        fn extrapolated(self, exponent: f64) -> f64 {
            self.last * (LUNAR_CENTURY_ORBITS / 100.0).powf(exponent)
        }

        /// The exponent at which the extrapolation meets the tolerance.
        fn threshold_exponent(self) -> f64 {
            (self.tolerance / self.last).ln() / (LUNAR_CENTURY_ORBITS / 100.0).ln()
        }

        fn verdict_at_100_orbits(self) -> Verdict {
            if self.last <= self.tolerance {
                Verdict::Pass
            } else {
                Verdict::Fail
            }
        }

        fn verdict_extrapolated(self) -> Verdict {
            if self.extrapolated(self.growth.high) <= self.tolerance {
                Verdict::Pass
            } else if self.extrapolated(self.growth.low) > self.tolerance {
                Verdict::Fail
            } else {
                Verdict::Inconclusive
            }
        }

        fn verdict(self) -> Verdict {
            match (self.verdict_at_100_orbits(), self.verdict_extrapolated()) {
                (Verdict::Pass, extrapolated) => extrapolated,
                _ => Verdict::Fail,
            }
        }
    }

    /// The verdict of a configuration from those of its two errors: any fail fails, then any
    /// inconclusive leaves it inconclusive.
    fn combined(verdicts: [Verdict; 2]) -> Verdict {
        if verdicts.contains(&Verdict::Fail) {
            Verdict::Fail
        } else if verdicts.contains(&Verdict::Inconclusive) {
            Verdict::Inconclusive
        } else {
            Verdict::Pass
        }
    }

    /// The runs of one configuration over the matched seeds, their errors judged.
    struct Measured {
        configuration: Configuration,
        runs: Vec<Departure>,
        energy: Assessment,
        phase: Assessment,
    }

    impl Measured {
        fn verdict(&self) -> Verdict {
            combined([self.energy.verdict(), self.phase.verdict()])
        }

        fn verdict_at_100_orbits(&self) -> Verdict {
            combined([
                self.energy.verdict_at_100_orbits(),
                self.phase.verdict_at_100_orbits(),
            ])
        }
    }

    /// Prints one error of one configuration: every value of every run, the root mean square at
    /// each date, and the assessment.
    fn print_error(observable: &str, unit: &str, runs: &[&Vec<f64>], assessment: Assessment) {
        println!("    error of {observable} after {GROWTH_ORBITS:?} orbits:");
        for (seed, run) in seeds().iter().zip(runs) {
            let values: Vec<String> = run.iter().map(|each| format!("{each:+.3e}")).collect();
            println!("      seed {seed}: [{}]", values.join(", "));
        }
        let series: Vec<String> = (0..GROWTH_ORBITS.len())
            .map(|index| format!("{:.3e}", root_mean_square_at(runs, index)))
            .collect();
        println!("      root mean square: [{}]", series.join(", "));
        let growth = assessment.growth;
        println!(
            "      after 100 orbits: root mean square {:.3e}{unit}, worst {:.3e}{unit} (seed {}), \
             against {:e}{unit}: {:?}",
            assessment.last,
            assessment.worst.0,
            assessment.worst.1,
            assessment.tolerance,
            assessment.verdict_at_100_orbits()
        );
        println!(
            "      exponent {:.4}, interval at 99 % [{:.4}, {:.4}]; at {LUNAR_CENTURY_ORBITS} \
             orbits {:.3e}{unit} by the upper bound, {:.3e}{unit} by the exponent, {:.3e}{unit} \
             by the lower bound; the tolerance at the exponent {:.4}: {:?}",
            growth.exponent,
            growth.low,
            growth.high,
            assessment.extrapolated(growth.high),
            assessment.extrapolated(growth.exponent),
            assessment.extrapolated(growth.low),
            assessment.threshold_exponent(),
            assessment.verdict_extrapolated()
        );
    }

    /// The runs of one pass of CRITERION-ARCHITECTURE-21 over a fixture: the steps after which
    /// they were sampled, the reference, and each configuration judged.
    struct CriterionPass {
        growth_steps: [u64; GROWTH_ORBITS.len()],
        reference: ReferenceRun,
        measured: Vec<Measured>,
    }

    /// CRITERION-ARCHITECTURE-21 over `fixture` in each of `configurations`, as the test strategy
    /// states it: the stored state from each of the eight matched seeds, against the reference in
    /// binary64 from the same bits through the same steps; the root mean square over the runs of
    /// the error of energy and of the error of phase, after each date of `GROWTH_ORBITS`; the
    /// exponent of each, fitted over every date, with its interval at 99 %.
    ///
    /// Declared before the run: a configuration passes if each error after 100 orbits lies
    /// within its tolerance, TOLERANCE-ENERGY 10⁻⁵ and TOLERANCE-PHASE 1°, and each error
    /// extrapolated to 1 337 orbits by the upper bound of its exponent lies within the same
    /// tolerance. `CANDIDATE` passes; each witness fails as its `Witness` states, V32 already
    /// after 100 orbits: velocities in binary32 lost 20° of phase in 100 orbits in the logbook of
    /// 2026-12-13. F32 is reported. Every run of every configuration has an error of energy and an
    /// error of phase after 100 orbits, neither zero, else it compared the reference with itself.
    fn criterion_architecture_21(
        fixture: &Fixture,
        configurations: &[Configuration],
    ) -> CriterionPass {
        let started = Instant::now();
        let step = fixture.step();
        let steps = fixture.steps_for(f64::from(fixture.orbits), step);
        let growth_steps = GROWTH_ORBITS.map(|orbits| fixture.steps_for(f64::from(orbits), step));
        assert_eq!(growth_steps[GROWTH_ORBITS.len() - 1], steps);
        let dates = growth_steps.map(|each| each as f64);
        let reference = reference_run(fixture, &growth_steps);
        let bodies = fixture.bodies();
        let (shared, sampled, bodies) = (&reference, &growth_steps, &bodies);
        // Every run in a thread of its own: a run depends on its seed and configuration alone, so
        // the threads change no bit.
        let runs: Vec<Vec<Departure>> = std::thread::scope(|scope| {
            let handles: Vec<Vec<_>> = configurations
                .iter()
                .map(|configuration| {
                    seeds()
                        .into_iter()
                        .map(|seed| {
                            scope.spawn(move || {
                                let state = Configured::new(bodies, *configuration, seed);
                                let stored = Integrator::new(
                                    state,
                                    step,
                                    seed,
                                    Date { units: 0 },
                                    GravityLevel::Exact,
                                );
                                departure(stored, shared, sampled)
                            })
                        })
                        .collect()
                })
                .collect();
            handles
                .into_iter()
                .map(|runs| runs.into_iter().map(|run| run.join().unwrap()).collect())
                .collect()
        });
        let measured: Vec<Measured> = configurations
            .iter()
            .zip(runs)
            .map(|(configuration, runs)| {
                let energy: Vec<&Vec<f64>> = runs.iter().map(|run| &run.energy).collect();
                let phase: Vec<&Vec<f64>> = runs.iter().map(|run| &run.phase).collect();
                Measured {
                    configuration: *configuration,
                    energy: Assessment::of(&dates, &energy, TOLERANCE_ENERGY),
                    phase: Assessment::of(&dates, &phase, TOLERANCE_PHASE),
                    runs,
                }
            })
            .collect();
        println!(
            "{}: step 2^{} s, {steps} steps over 100 orbits, sampled after the steps {growth_steps:?}, \
             seeds {:?}, candidate {:?}",
            fixture.name,
            step.exponent(),
            seeds(),
            CANDIDATE.map(|candidate| candidate.name)
        );
        for each in &measured {
            println!(
                "  {}, forces {:?}, velocities {:?}, initial velocities times {}, witness {:?}:",
                each.configuration.name,
                each.configuration.forces,
                each.configuration.velocities,
                each.configuration.initial_velocity_scale,
                each.configuration.witness
            );
            let energy: Vec<&Vec<f64>> = each.runs.iter().map(|run| &run.energy).collect();
            let phase: Vec<&Vec<f64>> = each.runs.iter().map(|run| &run.phase).collect();
            print_error("energy", "", &energy, each.energy);
            print_error("phase", "°", &phase, each.phase);
            let changes: Vec<f64> = each.runs.iter().map(|run| run.angular_momentum).collect();
            let (worst, seed) =
                changes
                    .iter()
                    .zip(seeds())
                    .fold((0.0_f64, 0), |largest, (change, seed)| {
                        if *change > largest.0 {
                            (*change, seed)
                        } else {
                            largest
                        }
                    });
            let mean_square =
                changes.iter().map(|change| change * change).sum::<f64>() / changes.len() as f64;
            println!(
                "    angular momentum, largest change over 100 orbits relative to Σ μ |r × v| at \
                 the start: root mean square {:.3e}, worst {worst:.3e} (seed {seed}), reported",
                mean_square.sqrt()
            );
            println!(
                "    verdict after 100 orbits {:?}; verdict {:?}",
                each.verdict_at_100_orbits(),
                each.verdict()
            );
        }
        println!("  {:.1} s", started.elapsed().as_secs_f64());
        for each in &measured {
            for (seed, run) in seeds().iter().zip(&each.runs) {
                let last = GROWTH_ORBITS.len() - 1;
                assert!(
                    run.energy[last] != 0.0 && run.phase[last] != 0.0,
                    "{}, seed {seed}: no error after 100 orbits, compared with itself",
                    each.configuration.name
                );
            }
        }
        if let Some(candidate) = CANDIDATE {
            for each in &measured {
                let name = each.configuration.name;
                match each.configuration.witness {
                    _ if each.configuration == candidate => {
                        assert_eq!(each.verdict(), Verdict::Pass, "{name}");
                    }
                    None => {}
                    Some(Witness::After100Orbits) => {
                        assert_eq!(each.verdict_at_100_orbits(), Verdict::Fail, "{name}");
                    }
                    Some(Witness::PhaseExtrapolated) => {
                        assert_eq!(each.verdict_at_100_orbits(), Verdict::Pass, "{name}");
                        assert_eq!(each.energy.verdict(), Verdict::Pass, "{name}");
                        assert_eq!(each.phase.verdict_extrapolated(), Verdict::Fail, "{name}");
                    }
                }
            }
        }
        CriterionPass {
            growth_steps,
            reference,
            measured,
        }
    }

    #[test]
    fn criterion_architecture_21_two_body_eccentric_against_the_reference_over_100_orbits() {
        criterion_architecture_21(&two_body_eccentric(), &[F64, V32, F32]);
    }

    #[test]
    fn criterion_architecture_21_sun_earth_against_the_reference_over_100_orbits() {
        criterion_architecture_21(&sun_earth(), &[F64, V32, F32]);
    }

    /// The true anomaly in radians of a Kepler orbit of eccentricity `eccentricity` at the mean
    /// anomaly `mean`, from its periapsis: Kepler's equation E − e sin E = M solved by Newton's
    /// iteration from E = M + e sin M, then tan(ν/2) = √((1 + e)/(1 − e)) tan(E/2) (Murray and
    /// Dermott, 1999, Solar system dynamics, section 2.4, <https://doi.org/10.1017/CBO9781139174817>).
    fn true_anomaly(mean: f64, eccentricity: f64) -> f64 {
        let mean = mean.rem_euclid(TAU);
        let mut anomaly = mean + eccentricity * mean.sin();
        for _ in 0..64 {
            let change = (anomaly - eccentricity * anomaly.sin() - mean)
                / (1.0 - eccentricity * anomaly.cos());
            anomaly -= change;
            if change.abs() <= 1e-15 {
                break;
            }
        }
        2.0 * ((1.0 + eccentricity).sqrt() * (0.5 * anomaly).sin())
            .atan2((1.0 - eccentricity).sqrt() * (0.5 * anomaly).cos())
    }

    /// The mean anomaly of the true anomaly `true_anomaly` on an orbit of eccentricity
    /// `eccentricity`, in [0, 2π): the inverse of `true_anomaly`.
    fn mean_anomaly(true_anomaly: f64, eccentricity: f64) -> f64 {
        let anomaly = 2.0
            * ((1.0 - eccentricity).sqrt() * (0.5 * true_anomaly).sin())
                .atan2((1.0 + eccentricity).sqrt() * (0.5 * true_anomaly).cos());
        (anomaly - eccentricity * anomaly.sin()).rem_euclid(TAU)
    }

    /// The mean motion and the eccentricity of the relative orbit of the two bodies of
    /// `fixture`, from its initial conditions, at periapsis, the relative velocity multiplied by
    /// `scale`: a = 1/(2/r − v²/μ) and e = r v²/μ − 1, with μ the sum of the mass parameters.
    fn relative_orbit(fixture: &Fixture, scale: f64) -> (f64, f64) {
        let [primary, secondary] = fixture.recipe.initial();
        let mass_parameter: f64 = [primary, secondary]
            .iter()
            .map(|body| f64::from(body.mass_parameter.cubic_metres_per_square_second()))
            .sum();
        let radius = norm(difference(secondary.position, primary.position));
        let speed = scale * norm(difference(secondary.velocity, primary.velocity));
        let square = speed * speed / mass_parameter;
        let semi_major_axis = 1.0 / (2.0 / radius - square);
        (
            (mass_parameter / semi_major_axis.powi(3)).sqrt(),
            radius * square - 1.0,
        )
    }

    /// The angle in degrees, in [0°, 180°], between two directions in the plane given by their
    /// angles in radians.
    fn angle_between(one: f64, other: f64) -> f64 {
        (one - other)
            .sin()
            .atan2((one - other).cos())
            .abs()
            .to_degrees()
    }

    /// CRITERION-ARCHITECTURE-21 on `two-body-eccentric`: the witness W of the extrapolation of
    /// the phase.
    ///
    /// W: `two-body-eccentric` with the shipped kernel (F64), its initial barycentric velocities
    /// both scaled by 1 + ε, ε = 6.94 × 10⁻⁸; same seeds, steps, dates and fit. The scaling
    /// lengthens the semi-major axis by δa/a = 2ε(2a/r₀ − 1) = 8ε at periapsis, so the period by
    /// 12ε and the mean anomaly lags by 360° × N × 12ε after N orbits; at a whole orbit the
    /// bodies are near periapsis, where the true anomaly turns about (1 + e)²/(1 − e²)^{3/2} = 5
    /// times faster than the mean anomaly, so the error of phase is about 360° × N × 60ε: 0.15° at
    /// 100 orbits, 2.0° at 1 337. The energy changes by δE/E = −δa/a = 8ε = 5.6 × 10⁻⁷,
    /// constant. Predictions: (a) at each sampled date, the rms phase error over the seeds lies
    /// within 10 % of the value predicted by solving Kepler's equation for the scaled orbit and
    /// for the reference orbit at that date (binary64, computed in the test from the fixture's
    /// elements, not from the run); (b) the exponent of the phase error lies in [0.9, 1.1]; (c)
    /// phase at 100 orbits within TOLERANCE-PHASE, energy at 100 orbits and extrapolated within
    /// TOLERANCE-ENERGY; (d) phase extrapolated to 1 337 orbits by the LOWER bound of its
    /// exponent beyond 1°, so the verdict is Fail on the phase extrapolation only. A miss of any
    /// prediction is reported as a failed calibration; ε is not changed.
    ///
    /// The predicted curve of (a) takes the periods of the formula. The test also reads the
    /// period of the scheme from the reference run, at its last date, and prints the curve that
    /// it gives; it would use that one if the two differed by more than 1 % at a date.
    ///
    /// The first run met every prediction. (a) The measured phase over the predicted one lies
    /// between 0.9995 and 1.0000 at every date: 0.1499° predicted and 0.1498° measured after 100
    /// orbits. The period of the scheme is 1.81 × 10⁻⁶ longer than that of the formula, and its
    /// curve agrees with the formula's to four digits, so the test keeps the formula's. (b) The
    /// exponent is 0.9999, in [0.9996, 1.0002]. (c) The phase after 100 orbits is 0.1498°. The
    /// energy is 5.550 × 10⁻⁷ after 100 orbits, against 8ε = 5.552 × 10⁻⁷ predicted, with
    /// exponent −0.0001 and 5.555 × 10⁻⁷ extrapolated. (d) By the lower bound the phase reaches
    /// 2.001° at 1 337 orbits, so the verdict is Fail on the phase extrapolation only.
    #[test]
    fn criterion_architecture_21_two_body_eccentric_witness_w_against_the_reference_over_100_orbits()
     {
        let fixture = two_body_eccentric();
        let pass = criterion_architecture_21(&fixture, &[W]);
        let witness = &pass.measured[0];
        let ((motion, eccentricity), (scaled_motion, scaled_eccentricity)) = (
            relative_orbit(&fixture, 1.0),
            relative_orbit(&fixture, 1.0 + W_EPSILON),
        );
        let seconds = pass
            .growth_steps
            .map(|steps| steps as f64 * fixture.step().duration());
        // The mean motion of the scheme: the true anomaly of the reference after its last step,
        // turned into a mean anomaly, plus the whole turns of the formula.
        let last = seconds[seconds.len() - 1];
        let separation = pass.reference.separations[seconds.len() - 1];
        let mean = mean_anomaly(separation[1].atan2(separation[0]), eccentricity);
        let turns = ((motion * last - mean) / TAU).round();
        let scheme_motion = (turns * TAU + mean) / last;
        let predicted = |motion: f64, scaled_motion: f64| -> Vec<f64> {
            seconds
                .iter()
                .map(|time| {
                    angle_between(
                        true_anomaly(scaled_motion * time, scaled_eccentricity),
                        true_anomaly(motion * time, eccentricity),
                    )
                })
                .collect()
        };
        let formula = predicted(motion, scaled_motion);
        let scheme = predicted(scheme_motion, scheme_motion * scaled_motion / motion);
        let use_scheme = formula
            .iter()
            .zip(&scheme)
            .any(|(one, other)| (one / other - 1.0).abs() > 0.01);
        let prediction = if use_scheme { &scheme } else { &formula };
        let phases: Vec<&Vec<f64>> = witness.runs.iter().map(|run| &run.phase).collect();
        let ratios: Vec<f64> = (0..GROWTH_ORBITS.len())
            .map(|index| root_mean_square_at(&phases, index) / prediction[index])
            .collect();
        let growth = witness.phase.growth;
        let lower = witness.phase.extrapolated(growth.low);
        let format = |values: &[f64]| -> String {
            values
                .iter()
                .map(|each| format!("{each:.4e}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "  W: relative orbit e = {eccentricity:.12}, period {:.6} s by the formula, {:.6} s by \
             the scheme; scaled e = {scaled_eccentricity:.12}, period {:.6} s, {:.4e} longer",
            TAU / motion,
            TAU / scheme_motion,
            TAU / scaled_motion,
            motion / scaled_motion - 1.0
        );
        println!(
            "  (a) predicted phase, periods of the formula: [{}]°",
            format(&formula)
        );
        println!(
            "      predicted phase, period of the scheme:  [{}]°",
            format(&scheme)
        );
        println!(
            "      measured over predicted ({}): [{}], within 10 %: {}",
            if use_scheme { "scheme" } else { "formula" },
            format(&ratios),
            ratios.iter().all(|ratio| (ratio - 1.0).abs() <= 0.1)
        );
        println!(
            "  (b) exponent of the phase {:.4} in [{:.4}, {:.4}], predicted in [0.9, 1.1]: {}",
            growth.exponent,
            growth.low,
            growth.high,
            (0.9..=1.1).contains(&growth.exponent)
        );
        println!(
            "  (c) phase after 100 orbits {:.4e}°, energy after 100 orbits {:.4e} (predicted \
             8ε = {:.4e}), extrapolated {:.4e}: {:?}, {:?}",
            witness.phase.last,
            witness.energy.last,
            8.0 * W_EPSILON,
            witness.energy.extrapolated(witness.energy.growth.high),
            witness.phase.verdict_at_100_orbits(),
            witness.energy.verdict()
        );
        println!(
            "  (d) phase at {LUNAR_CENTURY_ORBITS} orbits by the lower bound {lower:.4e}°, \
             predicted beyond 1°: {:?}",
            witness.phase.verdict_extrapolated()
        );
        for (index, ratio) in ratios.iter().enumerate() {
            assert!(
                (ratio - 1.0).abs() <= 0.1,
                "(a) after {} orbits: {ratio}",
                GROWTH_ORBITS[index]
            );
        }
        assert!((0.9..=1.1).contains(&growth.exponent), "(b) {growth:?}");
        assert!(lower > TOLERANCE_PHASE, "(d) {lower}");
    }

    /// The leaf edge of the frame that holds the frame of a translated run, 2³⁷ m: a frame of
    /// frames, which `Bodies::new` would refuse (CELL-3).
    const PARENT_LEAF_EDGE_EXPONENT: i32 = 37;

    /// The light-year in metres: the speed of light, 299 792 458 m/s, exact in the SI, times the
    /// Julian year of 365.25 days of 86 400 s (IAU Style Manual, 1989,
    /// <https://www.iau.org/static/publications/stylemanual1989.pdf>). The product,
    /// 9 460 730 472 580 800, is an even integer below 2⁵⁴, so binary64 holds it exactly.
    const LIGHT_YEAR: f64 = 299_792_458.0 * 31_557_600.0;

    fn parent_frame() -> ReferenceFrame {
        ReferenceFrame::new(PARENT_LEAF_EDGE_EXPONENT).unwrap()
    }

    /// The origin of the parent frame, as a position in it.
    fn parent_origin() -> Position {
        Position::new(CellKey::from_indices([ORIGIN_INDEX; 3]).unwrap(), [0.0; 3]).unwrap()
    }

    /// The origin of `frame` in metres from the origin of its parent: the difference of its
    /// placement from the keys of the parent, times the edge of the parent.
    fn placement_in_metres(frame: &ReferenceFrame) -> [f64; 3] {
        let edge = parent_frame().leaf_edge();
        frame
            .placement()
            .unwrap()
            .difference(parent_origin())
            .map(|cells| cells * edge)
    }

    /// The seeded fault of the translation: the separation through absolute coordinates, the
    /// placement of the frame in metres plus each position in metres from the origin of the
    /// frame, in binary64, subtracted, then converted to edges. Far from the origin of the parent
    /// an absolute coordinate needs more bits than binary64 holds, and the subtraction loses the
    /// bits that the keys keep (CELL-2).
    fn separation_through_absolute_metres(
        frame: &ReferenceFrame,
        from: Position,
        to: Position,
    ) -> [f64; 3] {
        let (placement, edge) = (placement_in_metres(frame), frame.leaf_edge());
        let absolute = |position: Position| -> [f64; 3] {
            let indices = position.key().indices();
            std::array::from_fn(|axis| {
                placement[axis]
                    + (f64::from(indices[axis]) - f64::from(ORIGIN_INDEX)
                        + f64::from(position.offset()[axis]))
                        * edge
            })
        };
        let (from, to) = (absolute(from), absolute(to));
        std::array::from_fn(|axis| (from[axis] - to[axis]) / edge)
    }

    /// The bits of the magnitude of a coordinate from the origin of the parent, counted in steps
    /// of an offset in [½, 1), 2⁻²⁴ of the edge of `frame`, 1/16 m: `parent_cells` cells of the
    /// parent, `cells` cells of the frame from its origin and `offset` of a cell, in integers.
    fn bits_of_absolute_coordinate(
        frame: &ReferenceFrame,
        parent_cells: i128,
        cells: i128,
        offset: f32,
    ) -> u32 {
        let cell = 1_i128 << 24;
        let parent_cell = cell << (PARENT_LEAF_EDGE_EXPONENT - frame.leaf_edge_exponent());
        // An offset in [0, 1) times 2²⁴ is exact in binary64; the cast keeps its whole steps.
        let steps =
            parent_cells * parent_cell + cells * cell + (f64::from(offset) * 16_777_216.0) as i128;
        128 - steps.unsigned_abs().leading_zeros()
    }

    /// The frames of the translated runs of `fixture`, checked before the runs: its frame placed
    /// at the origin of a parent of edge 2³⁷ m, and the same frame placed n cells of the parent
    /// away along x, n = round(10 light-years / 2³⁷ m). Asserts that the second placement, from
    /// the keys of the parent, lies within one cell of the parent of 10 light-years; that every
    /// coordinate that the frame can hold, and that of each body at the start, needs at most 53
    /// bits in steps of 1/16 m at the origin; and that the coordinate x of each of them needs
    /// more than 53 bits at 10 light-years, beyond binary64.
    fn translated_frames(fixture: &Fixture) -> [ReferenceFrame; 2] {
        assert_eq!(LIGHT_YEAR.to_bits(), 9_460_730_472_580_800.0_f64.to_bits());
        let parent_edge = parent_frame().leaf_edge();
        let cells = (10.0 * LIGHT_YEAR / parent_edge).round() as i64;
        let [origin, far] = [0, cells].map(|cells| {
            fixture
                .frame()
                .placed_at(parent_origin().translated([cells, 0, 0]).unwrap())
        });
        assert_eq!(placement_in_metres(&origin), [0.0; 3]);
        let distance = placement_in_metres(&far);
        assert!((distance[0] - 10.0 * LIGHT_YEAR).abs() <= parent_edge);
        assert_eq!([distance[1], distance[2]], [0.0; 2]);
        let edges = i128::from(ORIGIN_INDEX);
        let bits = |parent_cells: i64, cells: i128, offset: f32| {
            bits_of_absolute_coordinate(&origin, i128::from(parent_cells), cells, offset)
        };
        // The farthest coordinate of the frame from its origin, 2²⁰ edges, and the nearest to
        // the origin of the parent once the frame lies 10 light-years away.
        let (widest_at_origin, nearest_far) = (bits(0, edges, 0.0), bits(cells, -edges, 0.0));
        let bodies = fixture.bodies();
        let at_start: Vec<(u32, u32)> = bodies
            .positions()
            .iter()
            .map(|position| {
                let index = i128::from(position.key().indices()[0]) - edges;
                let offset = position.offset()[0];
                (bits(0, index, offset), bits(cells, index, offset))
            })
            .collect();
        println!(
            "{}: frame placed {cells} cells of 2^{PARENT_LEAF_EDGE_EXPONENT} m away, {:.6} \
             light-years ({:+.3e} m from 10); bits of a coordinate in steps of 1/16 m: at most \
             {widest_at_origin} in the frame at the origin, at least {nearest_far} at 10 \
             light-years; the bodies at the start, at the origin and at 10 light-years: \
             {at_start:?}",
            fixture.name,
            distance[0] / LIGHT_YEAR,
            distance[0] - 10.0 * LIGHT_YEAR
        );
        assert!(widest_at_origin <= 53 && nearest_far > 53);
        assert!(at_start.iter().all(|(near, far)| *near <= 53 && *far > 53));
        for position in bodies.positions() {
            let [_, y, z] = position
                .key()
                .indices()
                .map(|index| i128::from(index) - edges);
            let [_, y_offset, z_offset] = position.offset();
            assert!(bits(0, y, y_offset) <= 53 && bits(0, z, z_offset) <= 53);
        }
        [origin, far]
    }

    /// The bits of a stored state: each body in the sequence of the columns, with its
    /// identifier, cell key, offsets and velocity, then the position and the velocity of the
    /// secondary relative to the primary.
    type StateBits = (Vec<(u64, u64, [u32; 3], [u64; 3])>, [u64; 3], [u64; 3]);

    fn state_bits(bodies: &Bodies) -> StateBits {
        let columns = (0..bodies.len())
            .map(|index| {
                (
                    bodies.identifiers()[index].number,
                    bodies.keys()[index].code(),
                    bodies.offsets()[index].map(f32::to_bits),
                    bodies.velocities()[index].map(f64::to_bits),
                )
            })
            .collect();
        let (separation, velocity) = relative(&bodies.snapshot());
        (
            columns,
            separation.map(f64::to_bits),
            velocity.map(f64::to_bits),
        )
    }

    /// Two runs compared at the start and after each of `steps` steps in lockstep: the count of
    /// the dates at which their bits differ, and the first, in steps.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Divergence {
        differing: u64,
        first: Option<u64>,
    }

    fn lockstep<A: State + Stored, B: State + Stored>(
        mut one: Integrator<A>,
        mut other: Integrator<B>,
        steps: u64,
    ) -> Divergence {
        let mut divergence = Divergence {
            differing: 0,
            first: None,
        };
        for step in 0..=steps {
            if step > 0 {
                one.advance().unwrap();
                other.advance().unwrap();
            }
            if state_bits(one.state().columns()) != state_bits(other.state().columns()) {
                divergence.differing += 1;
                divergence.first.get_or_insert(step);
            }
        }
        divergence
    }

    /// The stored state of `fixture` in `frame` with the shipped integrator.
    fn shipped(fixture: &Fixture, frame: ReferenceFrame) -> Integrator<Bodies> {
        Integrator::new(
            fixture.bodies_in(frame),
            fixture.step(),
            SEED,
            Date { units: 0 },
            GravityLevel::Exact,
        )
    }

    /// The same, its separation replaced by the path through absolute coordinates.
    fn through_absolute_metres(fixture: &Fixture, frame: ReferenceFrame) -> Integrator<Separated> {
        let state = Separated {
            bodies: fixture.bodies_in(frame),
            separation: separation_through_absolute_metres,
        };
        Integrator::new(
            state,
            fixture.step(),
            SEED,
            Date { units: 0 },
            GravityLevel::Exact,
        )
    }

    /// CRITERION-ARCHITECTURE-18, the translated run of CRITERION-UNIVERSE-6: `two-body-eccentric`
    /// at the origin of its parent and 10 light-years away, by whole cells of the parent, with
    /// the same seed, over 100 orbits. Declared before the run: the same bits at every step, the
    /// columns and the relative position and velocity; zero differing steps.
    #[test]
    fn criterion_architecture_18_a_run_moved_ten_light_years_by_whole_cells_of_its_parent_keeps_every_bit()
     {
        let started = Instant::now();
        let fixture = two_body_eccentric();
        let [origin, far] = translated_frames(&fixture);
        let steps = fixture.steps_for(f64::from(fixture.orbits), fixture.step());
        let translation = lockstep(shipped(&fixture, origin), shipped(&fixture, far), steps);
        println!(
            "{steps} steps: {translation:?}; {:.1} s",
            started.elapsed().as_secs_f64()
        );
        assert_eq!(translation.differing, 0, "{translation:?}");
    }

    /// CRITERION-UNIVERSE-6: `two-body-eccentric` over 100 orbits, the same seed, in the four runs
    /// of {shipped, through absolute metres} × {origin, 10 light-years}, the second integrator the
    /// shipped one with its separation replaced by `separation_through_absolute_metres`. Declared
    /// before the run:
    ///
    /// - Shipped at 10 light-years against shipped at the origin: zero differing steps, the
    ///   metamorphic relation of translation.
    /// - Through absolute metres at 10 light-years against shipped at 10 light-years: at least
    ///   one differing step. There the step of binary64 is 16 m, and the kernel takes the
    ///   separation in binary64, so the error enters from the first pull; the test prints the
    ///   first differing step and asserts only that one exists.
    /// - Through absolute metres at the origin against shipped at the origin: zero differing
    ///   steps. The placement adds 0 exactly, and a position in metres from the origin of the
    ///   frame keeps its bits unless its offset lies below about 2⁻¹¹ of the edge, beyond the 53
    ///   bits of binary64 beside its cell index; even then the difference rounds as the keys
    ///   round it, unless the offset of the other body needs the bits below the step of the first
    ///   one too. This holds for this fixture and this seed, which the assertion pins; another
    ///   fixture or seed could break it without a fault in the kernel.
    #[test]
    fn criterion_universe_6_two_body_eccentric_moved_ten_light_years_keeps_every_bit_and_absolute_metres_do_not()
     {
        let started = Instant::now();
        let fixture = two_body_eccentric();
        let [origin, far] = translated_frames(&fixture);
        let steps = fixture.steps_for(f64::from(fixture.orbits), fixture.step());
        let fixture = &fixture;
        let [translation, mutant_at_origin, mutant_far] = std::thread::scope(|scope| {
            [
                scope.spawn(move || {
                    lockstep(shipped(fixture, origin), shipped(fixture, far), steps)
                }),
                scope.spawn(move || {
                    lockstep(
                        shipped(fixture, origin),
                        through_absolute_metres(fixture, origin),
                        steps,
                    )
                }),
                scope.spawn(move || {
                    lockstep(
                        shipped(fixture, far),
                        through_absolute_metres(fixture, far),
                        steps,
                    )
                }),
            ]
            .map(|run| run.join().unwrap())
        });
        println!(
            "{steps} steps; shipped at 10 light-years against shipped at the origin: \
             {translation:?}; through absolute metres at the origin against shipped at the \
             origin: {mutant_at_origin:?}; through absolute metres at 10 light-years against \
             shipped at 10 light-years: {mutant_far:?}; {:.1} s",
            started.elapsed().as_secs_f64()
        );
        assert_eq!(translation.differing, 0, "{translation:?}");
        assert!(
            mutant_far.first.is_some(),
            "the path through absolute metres kept every bit at 10 light-years"
        );
        assert_eq!(mutant_at_origin.differing, 0, "{mutant_at_origin:?}");
    }
}
