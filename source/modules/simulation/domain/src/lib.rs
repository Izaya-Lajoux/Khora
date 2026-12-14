//! The domain of the simulation: the universe and its timeline, the bodies in the cells of their
//! reference frame, with the keyed draws that round their state, their gravity and the integrator
//! that advances them, the recipe of two bodies on one orbit, the catalogue of the phenomena and
//! their levels, and the tori of the galactic populations in their potential.

pub mod bodies;
pub mod catalogue;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod gravity;
pub mod integrator;
pub mod potential;
pub mod random;
pub mod reference_frame;
pub mod rounding;
pub mod torus;
pub mod two_body;

use crate::bodies::Bodies;
use crate::catalogue::GravityLevel;
use crate::integrator::{Integrator, IntegratorError, chosen_step};
use crate::two_body::{TwoBody, TwoBodyError};
use shared_kernel::{Date, MassParameter, Revision};

/// What a universe starts from (START-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Recipe {
    /// A universe with no body.
    Empty,
    /// Two bodies at the periapsis of one Kepler orbit, as `crate::two_body` builds them, whose
    /// draws take the seed `seed` (ROUNDING-2).
    TwoBody {
        primary: MassParameter,
        secondary: MassParameter,
        /// In metres.
        semi_major_axis: f64,
        eccentricity: f64,
        seed: u64,
    },
}

/// The unit of the dates of a universe, in nanoseconds of the International System.
/// The unit of the molecular scale will need a finer one: expected change 13 of
/// documentation/reference/architecture/modules.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateUnit {
    pub nanoseconds: u64,
}

impl DateUnit {
    /// A second: the scales of an empty universe are those of its first bodies, and a universe of
    /// two bodies steps by powers of two of it.
    pub const SECOND: Self = Self {
        nanoseconds: 1_000_000_000,
    };

    /// The unit in seconds, the time unit of the bodies.
    pub const fn seconds(self) -> f64 {
        self.nanoseconds as f64 / 1e9
    }
}

/// Why a universe does not start from its recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// An orbit that the recipe of two bodies refuses.
    TwoBody(TwoBodyError),
    /// An orbit whose step, `STEP_ACCURACY` times the shortest dynamical time at the start, falls
    /// below one unit of the date, so the date could not mark each step (STEP-1).
    StepBelowTheUnit,
}

/// Why a universe does not advance: a step that the integrator refused. The universe stays as it
/// was before the request, at its last committed revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvanceError {
    UnsafeStep(IntegratorError),
}

/// A universe on its one timeline (TIMELINE-1): its date, its last committed revision, and its
/// bodies, if it has any, with the integrator that advances them.
#[derive(Clone, Debug, PartialEq)]
pub struct Universe {
    unit: DateUnit,
    date: Date,
    revision: Revision,
    bodies: Option<Integrator<Bodies>>,
}

impl Universe {
    /// A universe at the epoch of its timeline, as its recipe gives it. A universe of two bodies
    /// takes the step that `chosen_step` gives its bodies at the start, at the exact level.
    pub fn start(recipe: Recipe) -> Result<Self, StartError> {
        let unit = DateUnit::SECOND;
        let epoch = Date { units: 0 };
        let bodies = match recipe {
            Recipe::Empty => None,
            Recipe::TwoBody {
                primary,
                secondary,
                semi_major_axis,
                eccentricity,
                seed,
            } => {
                let orbit = TwoBody::new(primary, secondary, semi_major_axis, eccentricity)
                    .map_err(StartError::TwoBody)?;
                let bodies = orbit.bodies().clone();
                let step =
                    chosen_step(&bodies, unit.seconds()).ok_or(StartError::StepBelowTheUnit)?;
                Some(Integrator::new(
                    bodies,
                    step,
                    seed,
                    epoch,
                    GravityLevel::Exact,
                ))
            }
        };
        Ok(Self {
            unit,
            date: epoch,
            revision: Revision { number: 0 },
            bodies,
        })
    }

    pub const fn unit(&self) -> DateUnit {
        self.unit
    }

    pub const fn date(&self) -> Date {
        self.date
    }

    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// The bodies at the date of the universe, or `None` for a universe with no body.
    pub fn bodies(&self) -> Option<&Bodies> {
        self.bodies.as_ref().map(Integrator::state)
    }

    /// Advances the date towards the target, and commits a revision at the date reached if it
    /// moved; a target at or before the date changes nothing, since the timeline runs one way. An
    /// empty universe owes no work, so it reaches any target. A universe with bodies takes every
    /// whole step that ends at or before the target, and reaches the end of the last one.
    ///
    /// The steps run on a copy of the integrator, kept once every step succeeded: a refused step
    /// leaves the universe as it was, its last committed revision whole, where the integrator
    /// alone would stop half a kick into the step. The copy costs O(N), below the O(N²) of one
    /// step.
    pub fn advance_towards(&mut self, target: Date) -> Result<(), AdvanceError> {
        let reached = match &self.bodies {
            None => target,
            Some(integrator) => {
                let mut advanced = integrator.clone();
                while advanced
                    .date()
                    .units
                    .checked_add(advanced.step().units())
                    .is_some_and(|end| end <= target.units)
                {
                    advanced.advance().map_err(AdvanceError::UnsafeStep)?;
                }
                let reached = advanced.date();
                self.bodies = Some(advanced);
                reached
            }
        };
        if reached.units > self.date.units {
            self.date = reached;
            self.revision = Revision {
                number: self.revision.number + 1,
            };
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{SEED, solar_mass_parameters, two_body_eccentric};
    use crate::two_body::ASTRONOMICAL_UNIT;

    #[test]
    fn the_date_never_goes_back_and_each_advance_commits_one_revision() {
        let mut universe = Universe::start(Recipe::Empty).unwrap();
        for target in [10, 5, 10] {
            universe.advance_towards(Date { units: target }).unwrap();
        }
        assert_eq!(universe.date(), Date { units: 10 });
        assert_eq!(universe.revision(), Revision { number: 1 });
        assert_eq!(universe.bodies(), None);
    }

    /// The Sun and the Earth on an orbit of semi-major axis `semi_major_axis` in metres and
    /// eccentricity `eccentricity`, with the seed of the fixtures.
    fn solar(semi_major_axis: f64, eccentricity: f64) -> Recipe {
        let [sun, earth] = solar_mass_parameters();
        Recipe::TwoBody {
            primary: sun,
            secondary: earth,
            semi_major_axis,
            eccentricity,
            seed: SEED,
        }
    }

    /// The universe of two bodies starts as the fixture `two-body-eccentric`, with the step that
    /// the recipe chooses, and advances by whole steps as its integrator does, bit for bit.
    #[test]
    fn a_universe_of_two_bodies_advances_by_whole_steps_as_the_fixture_does() {
        let mut universe = Universe::start(solar(ASTRONOMICAL_UNIT, 0.6)).unwrap();
        let fixture = two_body_eccentric();
        assert_eq!(universe.bodies(), Some(&fixture.bodies()));
        let mut integrator = fixture.integrator(fixture.step());
        // Steps of 2¹¹ s: a day holds 42 whole steps, 86 016 s.
        universe.advance_towards(Date { units: 86_400 }).unwrap();
        for _ in 0..42 {
            integrator.advance().unwrap();
        }
        assert_eq!(universe.date(), Date { units: 86_016 });
        assert_eq!(universe.date(), integrator.date());
        assert_eq!(universe.revision(), Revision { number: 1 });
        assert_eq!(universe.bodies(), Some(integrator.state()));
        universe.advance_towards(Date { units: 86_017 }).unwrap();
        assert_eq!(universe.revision(), Revision { number: 1 });
    }

    #[test]
    fn a_universe_of_two_bodies_refuses_what_its_recipe_cannot_hold() {
        assert_eq!(
            Universe::start(solar(ASTRONOMICAL_UNIT, 1.0)),
            Err(StartError::TwoBody(
                TwoBodyError::EccentricityOutsideTheEllipse
            ))
        );
        // The Sun and the Earth 1 km apart: a dynamical time of about 2.7 × 10⁻⁶ s.
        assert_eq!(
            Universe::start(solar(1_000.0, 0.0)),
            Err(StartError::StepBelowTheUnit)
        );
    }
}
