//! The domain of the simulation: the universe and its timeline, the bodies in the cells of their
//! reference frame, with the keyed draws that round their state, their gravity and the integrator
//! that advances them, the recipe of two bodies on one orbit, the exact state from which a
//! universe starts as from a checkpoint, the catalogue of the phenomena and their levels, the
//! trail of the bodies, the tori of the galactic populations in their potential, the distribution
//! functions of their actions, and the generator that draws their members from keyed draws.

pub mod bodies;
pub mod catalogue;
pub mod distribution_function;
pub mod exact_state;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod generator;
pub mod gravity;
pub mod integrator;
pub mod potential;
pub mod random;
pub mod reference_frame;
pub mod rounding;
pub mod torus;
pub mod trail;
pub mod two_body;

use crate::bodies::Bodies;
use crate::catalogue::GravityLevel;
use crate::exact_state::{ExactState, ExactStateError};
use crate::gravity::shortest_dynamical_time;
use crate::integrator::{Integrator, IntegratorError, chosen_step};
use crate::trail::{SAMPLES_PER_DYNAMICAL_TIME, Trail, TrailBody, TrailRow, sampling_stride};
use crate::two_body::{PRIMARY, SECONDARY, TwoBody, TwoBodyError};
use shared_kernel::{Date, MassParameter, PersistentIdentifier, Revision};
use std::collections::BTreeMap;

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

/// The bodies of a universe: the integrator that advances them, the stride of the samples of
/// their trail, and the segment of each body (`crate::trail`).
#[derive(Clone, Debug, PartialEq)]
struct Run {
    integrator: Integrator<Bodies>,
    /// A power of two of steps, at most τ / `SAMPLES_PER_DYNAMICAL_TIME` long, with τ the shortest
    /// dynamical time at the start.
    sampling_steps: u64,
    segments: BTreeMap<PersistentIdentifier, u64>,
}

impl Run {
    /// The unit of the dates of every universe so far.
    const UNIT: DateUnit = DateUnit::SECOND;

    /// The run of `bodies` from the epoch, with the draws of `seed`, at the exact level, with the
    /// step that `chosen_step` gives them at the start; or `None` without a pair that pulls or
    /// with a step below one unit of the date.
    fn new(bodies: Bodies, seed: u64) -> Option<Self> {
        let step = chosen_step(&bodies, Self::UNIT.seconds())?;
        // `chosen_step` found a pair that pulls, so the time exists.
        let bound = shortest_dynamical_time(&bodies).unwrap_or(0.0) / SAMPLES_PER_DYNAMICAL_TIME;
        let mut sampling_steps: u64 = 1;
        // Each product is a power of two times the step: exact.
        while sampling_steps < 1 << 62 && (2 * sampling_steps) as f64 * step.duration() <= bound {
            sampling_steps *= 2;
        }
        let segments = bodies.identifiers().iter().map(|each| (*each, 0)).collect();
        Some(Self {
            integrator: Integrator::new(bodies, step, seed, Date { units: 0 }, GravityLevel::Exact),
            sampling_steps,
            segments,
        })
    }
}

/// The identifier of the root frame of a universe of the bodies `identifiers`: the least above
/// theirs, or 1 with no body (IDENTITY-1); or `None` when a body holds the largest identifier,
/// which leaves none above it. Adding to it would wrap to 0, which a body may hold.
pub(crate) const fn root_frame_after(
    identifiers: &[PersistentIdentifier],
) -> Option<PersistentIdentifier> {
    let mut largest = 0;
    let mut index = 0;
    while index < identifiers.len() {
        if identifiers[index].number > largest {
            largest = identifiers[index].number;
        }
        index += 1;
    }
    match largest.checked_add(1) {
        Some(number) => Some(PersistentIdentifier { number }),
        None => None,
    }
}

/// The root frame of an empty universe, and that of a universe of two bodies, numbered
/// `two_body::PRIMARY` and `two_body::SECONDARY`: evaluated when the crate compiles.
const ROOT_OF_NO_BODY: PersistentIdentifier = match root_frame_after(&[]) {
    Some(root) => root,
    None => panic!("1 follows 0"),
};
const ROOT_OF_TWO_BODIES: PersistentIdentifier = match root_frame_after(&[PRIMARY, SECONDARY]) {
    Some(root) => root,
    None => panic!("an identifier lies above those of the two bodies"),
};

/// The row of `bodies` at `date`, written by the commit of `revision`, in the sequence of the
/// identifiers.
fn row(
    bodies: &Bodies,
    segments: &BTreeMap<PersistentIdentifier, u64>,
    revision: Revision,
    date: Date,
) -> TrailRow {
    let mut placed: Vec<TrailBody> = bodies
        .identifiers()
        .iter()
        .zip(bodies.positions())
        .map(|(identifier, position)| {
            let segment = segments.get(identifier).copied().unwrap_or_default();
            TrailBody::new(*identifier, position, segment)
        })
        .collect();
    placed.sort_unstable_by_key(|body| body.identifier());
    TrailRow {
        revision,
        date,
        bodies: placed,
    }
}

/// A universe on its one timeline (TIMELINE-1): its date, its last committed revision, the
/// identifier of its root frame, its bodies, if it has any, with the integrator that advances
/// them, and the trail of those bodies.
#[derive(Clone, Debug, PartialEq)]
pub struct Universe {
    unit: DateUnit,
    date: Date,
    revision: Revision,
    root_frame: PersistentIdentifier,
    run: Option<Run>,
    trail: Trail,
}

impl Universe {
    /// A universe at the epoch of its timeline, as its recipe gives it. A universe of two bodies
    /// takes the step that `chosen_step` gives its bodies at the start, at the exact level.
    ///
    /// The universe numbers its entities in sequence, so each identifier names one entity for
    /// its whole history and derives from no storage handle (IDENTITY-1): the bodies of the recipe
    /// first, as the keyed draws of its fixtures name them (`crate::two_body::PRIMARY` and
    /// `SECONDARY`, which a renumbering would change bit for bit), then the root frame, the
    /// container of every body (POSITION-1), with the least identifier above theirs; 1 in an
    /// empty universe. A sequence never collides, where an identifier drawn from the seed could
    /// meet that of a body.
    pub fn start(recipe: Recipe) -> Result<Self, StartError> {
        let (run, root_frame) = match recipe {
            Recipe::Empty => (None, ROOT_OF_NO_BODY),
            Recipe::TwoBody {
                primary,
                secondary,
                semi_major_axis,
                eccentricity,
                seed,
            } => {
                let orbit = TwoBody::new(primary, secondary, semi_major_axis, eccentricity)
                    .map_err(StartError::TwoBody)?;
                let run =
                    Run::new(orbit.bodies().clone(), seed).ok_or(StartError::StepBelowTheUnit)?;
                (Some(run), ROOT_OF_TWO_BODIES)
            }
        };
        Ok(Self::at_the_epoch(run, root_frame))
    }

    /// A universe at the epoch of its timeline, from the exact state `state`: its bodies, in its
    /// root frame, which takes the identifier after theirs, as `start` numbers it. It is the
    /// start from a checkpoint of documentation/reference/architecture/ports.md, on the side of
    /// the domain (`crate::exact_state`).
    pub fn start_from_exact_state(state: &ExactState) -> Result<Self, ExactStateError> {
        let (root_frame, bodies) = state.bodies()?;
        let run = Run::new(bodies, state.seed).ok_or(ExactStateError::StepBelowTheUnit)?;
        Ok(Self::at_the_epoch(Some(run), root_frame))
    }

    /// The universe of `run`, or an empty one, in the root frame `root_frame`, at the epoch, its
    /// first revision committed.
    fn at_the_epoch(run: Option<Run>, root_frame: PersistentIdentifier) -> Self {
        let epoch = Date { units: 0 };
        let first = Revision { number: 0 };
        let trail = Trail::new(match &run {
            None => TrailRow {
                revision: first,
                date: epoch,
                bodies: Vec::new(),
            },
            Some(run) => row(run.integrator.state(), &run.segments, first, epoch),
        });
        Self {
            unit: Run::UNIT,
            date: epoch,
            revision: first,
            root_frame,
            run,
            trail,
        }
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

    /// The container whose frame holds every body of the universe.
    pub const fn root_frame(&self) -> PersistentIdentifier {
        self.root_frame
    }

    /// The bodies at the date of the universe, or `None` for a universe with no body.
    pub fn bodies(&self) -> Option<&Bodies> {
        self.run.as_ref().map(|run| run.integrator.state())
    }

    /// The trail of the bodies, up to the last committed revision.
    pub const fn trail(&self) -> &Trail {
        &self.trail
    }

    /// Advances the date towards the target, and commits a revision at the date reached if it
    /// moved, with its rows of the trail; a target at or before the date changes nothing, since
    /// the timeline runs one way. An empty universe owes no work, so it reaches any target. A
    /// universe with bodies takes every whole step that ends at or before the target, and reaches
    /// the end of the last one.
    ///
    /// The steps run on a copy of the integrator, kept once every step succeeded: a refused step
    /// leaves the universe as it was, its last committed revision and its trail whole
    /// (REVISION-2), where the integrator alone would stop half a kick into the step. The copy
    /// costs O(N), below the O(N²) of one step.
    pub fn advance_towards(&mut self, target: Date) -> Result<(), AdvanceError> {
        if target.units <= self.date.units {
            return Ok(());
        }
        let revision = Revision {
            number: self.revision.number + 1,
        };
        let (reached, rows) = match &mut self.run {
            None => (
                target,
                vec![TrailRow {
                    revision,
                    date: target,
                    bodies: Vec::new(),
                }],
            ),
            Some(run) => {
                let mut advanced = run.integrator.clone();
                let step = advanced.step().units();
                // The target lies after the date, and both within the timeline.
                let steps = ((target.units - advanced.date().units) / step) as u64;
                if steps == 0 {
                    return Ok(());
                }
                // The run starts at the epoch, 0, and moves by whole steps.
                let first = (advanced.date().units / step) as u64;
                let stride = sampling_stride(first, steps, run.sampling_steps);
                let mut rows = Vec::new();
                for index in 1..=steps {
                    advanced.advance().map_err(AdvanceError::UnsafeStep)?;
                    if index == steps || (first + index).is_multiple_of(stride) {
                        rows.push(row(
                            advanced.state(),
                            &run.segments,
                            revision,
                            advanced.date(),
                        ));
                    }
                }
                let reached = advanced.date();
                run.integrator = advanced;
                (reached, rows)
            }
        };
        self.date = reached;
        self.revision = revision;
        self.trail.commit(rows);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{SEED, solar_mass_parameters, two_body_eccentric};
    use crate::two_body::{ASTRONOMICAL_UNIT, SECONDARY};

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

    /// The bodies take 1 and 2, the root frame the next identifier; an empty universe gives its
    /// root frame 1.
    #[test]
    fn the_root_frame_takes_the_identifier_after_the_bodies() {
        let universe = Universe::start(solar(ASTRONOMICAL_UNIT, 0.6)).unwrap();
        assert_eq!(universe.root_frame(), PersistentIdentifier { number: 3 });
        let empty = Universe::start(Recipe::Empty).unwrap();
        assert_eq!(empty.root_frame(), PersistentIdentifier { number: 1 });
    }

    /// REVISION-2: an advance that a step refuses part-way leaves the universe as it was, its
    /// revision, its date, the bits of every body and its trail. The universe of
    /// `two-body-eccentric` commits a day, then its secondary takes a speed of 10⁸ m/s along y: its
    /// frame, of leaf edge 2²⁰ m, ends 2²⁰ edges, 2⁴⁰ m or about 1.1 × 10¹² m, from its origin, so
    /// of the 42 steps of 2¹¹ s of the next day, the copy takes five, and the drift of the sixth,
    /// past 1.2 × 10¹² m, leaves the frame. A universe that stepped its own integrator would keep
    /// those five steps.
    #[test]
    fn an_advance_refused_part_way_leaves_the_universe_as_it_was() {
        let mut universe = Universe::start(solar(ASTRONOMICAL_UNIT, 0.6)).unwrap();
        universe.advance_towards(Date { units: 86_400 }).unwrap();
        let run = universe.run.as_mut().unwrap();
        let state = run.integrator.state();
        let escaping = (0..state.len())
            .filter_map(|index| state.body(index))
            .map(|mut body| {
                if body.identifier == SECONDARY {
                    body.velocity = [0.0, 1e8, 0.0];
                }
                body
            });
        let escaping = Bodies::new(state.frame(), escaping).unwrap();
        run.integrator = Integrator::new(
            escaping,
            run.integrator.step(),
            SEED,
            run.integrator.date(),
            GravityLevel::Exact,
        );
        let mut alone = run.integrator.clone();
        let mut taken = 0;
        while alone.advance().is_ok() {
            taken += 1;
        }
        let before = universe.clone();
        let body_bits = |universe: &Universe| {
            let bodies = universe.bodies().unwrap();
            let velocities: Vec<[u64; 3]> = bodies
                .velocities()
                .iter()
                .map(|velocity| velocity.map(f64::to_bits))
                .collect();
            (bits(bodies), velocities)
        };

        let refused = universe.advance_towards(Date { units: 2 * 86_400 });

        println!("steps before the refusal: {taken}; {refused:?}");
        assert_eq!(taken, 5);
        assert!(matches!(
            refused,
            Err(AdvanceError::UnsafeStep(IntegratorError::Bodies(_)))
        ));
        assert_eq!(universe.revision(), before.revision());
        assert_eq!(universe.date(), before.date());
        assert_eq!(body_bits(&universe), body_bits(&before));
        assert_eq!(universe.trail(), before.trail());
        assert_eq!(universe, before);
    }

    /// The bits of `bodies` in the sequence of the identifiers: identifier, cell code and offsets.
    fn bits(bodies: &Bodies) -> Vec<(PersistentIdentifier, u64, [u32; 3])> {
        let mut bits: Vec<_> = bodies
            .identifiers()
            .iter()
            .zip(bodies.positions())
            .map(|(identifier, position)| {
                (
                    *identifier,
                    position.key().code(),
                    position.offset().map(f32::to_bits),
                )
            })
            .collect();
        bits.sort_unstable_by_key(|each| each.0);
        bits
    }

    fn row_bits(row: &TrailRow) -> Vec<(PersistentIdentifier, u64, [u32; 3])> {
        row.bodies
            .iter()
            .map(|body| {
                let position = body.position();
                (
                    body.identifier(),
                    position.key().code(),
                    position.offset().map(f32::to_bits),
                )
            })
            .collect()
    }

    /// The trail of `two-body-eccentric` over a day: the start, the samples every 8 steps, the
    /// largest power of two of steps of 2¹¹ s within τ/64 at periapsis, τ ≈ 1.3 × 10⁶ s, and the
    /// head of the commit at step 42. Each row holds the bits of the integrator of the fixture at
    /// its step, and segment 0.
    #[test]
    fn the_trail_rows_hold_the_bits_of_the_integrator_at_the_sampled_steps() {
        let mut universe = Universe::start(solar(ASTRONOMICAL_UNIT, 0.6)).unwrap();
        universe.advance_towards(Date { units: 86_400 }).unwrap();
        let fixture = two_body_eccentric();
        let mut integrator = fixture.integrator(fixture.step());
        let mut expected = vec![(0, bits(integrator.state()))];
        for step in 1_i64..=42 {
            integrator.advance().unwrap();
            if step % 8 == 0 || step == 42 {
                expected.push((step * 2_048, bits(integrator.state())));
            }
        }
        let read = universe.trail().read(Revision { number: 1 }).unwrap();
        let rows: Vec<(i64, Vec<_>)> = read
            .rows
            .iter()
            .map(|row| (row.date.units, row_bits(row)))
            .collect();
        assert_eq!(rows, expected);
        assert_eq!(read.date, universe.date());
        assert!(
            read.rows
                .iter()
                .flat_map(|row| &row.bodies)
                .all(|body| body.segment() == 0)
        );
        let revisions: Vec<u64> = read.rows.iter().map(|row| row.revision.number).collect();
        assert_eq!(revisions, [0, 1, 1, 1, 1, 1, 1]);
    }

    /// A commit of 100 days of `two-body-eccentric`, 4 218 steps, samples every 32 steps instead
    /// of 8, so that its rows stay within `ROWS_PER_COMMIT`, its head at the date reached.
    #[test]
    fn a_long_commit_keeps_its_rows_within_the_bound_and_its_head_at_the_date_reached() {
        let mut universe = Universe::start(solar(ASTRONOMICAL_UNIT, 0.6)).unwrap();
        universe
            .advance_towards(Date {
                units: 100 * 86_400,
            })
            .unwrap();
        let read = universe.trail().read(universe.revision()).unwrap();
        let committed: Vec<&&TrailRow> = read
            .rows
            .iter()
            .filter(|row| row.revision == universe.revision())
            .collect();
        assert!(committed.len() <= crate::trail::ROWS_PER_COMMIT);
        assert_eq!(committed.len(), 4_218 / 32 + 1);
        assert_eq!(committed[committed.len() - 1].date, universe.date());
        assert_eq!(
            row_bits(committed[committed.len() - 1]),
            bits(universe.bodies().unwrap())
        );
    }
}
