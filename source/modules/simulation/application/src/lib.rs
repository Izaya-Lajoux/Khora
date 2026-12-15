//! The simulation: evolves its universe along the timeline, with or without a player, and
//! answers with the facts of its committed revisions.

#[cfg(test)]
mod signatures;

use shared_kernel::{Date, Sealed};
#[cfg(test)]
use simulation_domain::exact_state::{ExactState, ExactStateError};
use simulation_domain::trail::{self, TrailError};
use simulation_domain::two_body::TwoBodyError;
use simulation_domain::{AdvanceError, Recipe, StartError, Universe};
use simulation_driving_port_for_evolving_universes::{
    self as evolving, Committed, ForEvolvingUniverses, Refusal, UnfitRecipe,
};
use simulation_driving_port_for_inspecting_universes::{
    self as inspecting, Body, Facts, ForInspectingUniverses, Request, Trail, TrailBody, TrailRow,
    Unoffered, Window,
};
use std::sync::{Arc, PoisonError, RwLock};

/// The last revision that the writer published: the universe at that revision, frozen. Nothing
/// changes it once published; a newer revision replaces the pointer, never the universe.
type Published = Arc<RwLock<Option<Arc<Universe>>>>;

/// The simulation of at most one universe, as one writer and its readers (ADR 0021): the writer
/// evolves the universe, and each reader inspects the last revision that the writer published.
/// Before any start, a reader finds no universe.
pub fn simulation() -> (Writer, Reader) {
    let published = Published::default();
    (
        Writer {
            universe: None,
            published: Arc::clone(&published),
        },
        Reader { published },
    )
}

/// The one writer of a simulation. It is not `Clone`, so that its type alone keeps it one
/// (OWNERSHIP-1). It owns the universe of its last revision: a start builds a new universe, an
/// advance a copy of the last one; the writer then publishes it as one `Arc`, under the lock for
/// as long as a pointer takes to swap. A refused start or advance publishes nothing and drops
/// what it built, so no part of it reaches a reader (REVISION-2).
///
/// A copy of the universe costs O(N) for its N bodies and one pointer per commit that its trail
/// retains, at most `trail::CAPACITY`: the rows of a commit are shared, never copied.
#[derive(Debug)]
pub struct Writer {
    universe: Option<Arc<Universe>>,
    published: Published,
}

// The writer is not `Clone`: were it, the two implementations below would both apply to it, and
// the call that names neither would be ambiguous, which the compiler refuses. The idiom of
// `static_assertions::assert_not_impl_any`, written with the standard library alone:
// <https://docs.rs/static_assertions/1.1.0/static_assertions/macro.assert_not_impl_any.html>.
const _: fn() = || {
    trait AmbiguousIfClone<Marker> {
        fn some_item() {}
    }
    impl<T: ?Sized> AmbiguousIfClone<()> for T {}
    impl<T: Clone> AmbiguousIfClone<u8> for T {}
    let _ = <Writer as AmbiguousIfClone<_>>::some_item;
};

impl Writer {
    /// Publishes `universe` as the last revision, and keeps it. The lock is held only to swap the
    /// pointer: the revision that it replaces, if no reader holds it, is dropped after.
    fn publish(&mut self, universe: Universe) -> Committed {
        let universe = Arc::new(universe);
        let replaced = self
            .published
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(Arc::clone(&universe));
        drop(replaced);
        let committed = committed(&universe);
        self.universe = Some(universe);
        committed
    }
}

/// A reader of a simulation: as many as wanted, each a clone. A reading takes the lock only to
/// copy the pointer to the last published revision, then reads that revision with no lock held,
/// so it sees one complete revision, whatever the writer publishes meanwhile, and never holds
/// the writer back for longer than a pointer takes to copy (REVISION-3).
#[derive(Clone, Debug)]
pub struct Reader {
    published: Published,
}

impl Reader {
    /// The last published revision, or `None` before any start. Even after a panic of a thread
    /// that held the lock, the pointer is whole: the lock guards only its swap.
    fn last(&self) -> Option<Arc<Universe>> {
        self.published
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// The simulation of a universe started from the exact state `state`, its revision 0 published.
/// `for-evolving-universes` offers no start from a checkpoint yet, so only the tests of this
/// package start from an exact state, through this constructor. When the port offers
/// checkpoints, the tests go through the port, and this constructor is removed.
#[cfg(test)]
fn simulation_from_exact_state(state: &ExactState) -> Result<(Writer, Reader), ExactStateError> {
    let universe = Universe::start_from_exact_state(state)?;
    let (mut writer, reader) = simulation();
    writer.publish(universe);
    Ok((writer, reader))
}

fn committed(universe: &Universe) -> Committed {
    Committed {
        date: universe.date(),
        revision: universe.revision(),
        unit_nanoseconds: universe.unit().nanoseconds,
        root_frame: universe.root_frame(),
    }
}

fn recipe(recipe: evolving::Recipe) -> Recipe {
    match recipe {
        evolving::Recipe::Empty => Recipe::Empty,
        // Both conversions are exact for the orbits that a frame holds: an integer below 2⁵³
        // metres, and a quotient of two integers below 2⁵³, correctly rounded, IEEE 754-2019,
        // section 5.4.1, so 600 000 millionths give the binary64 nearest 0.6, as the literal does.
        evolving::Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis_metres,
            eccentricity_millionths,
            seed,
        } => Recipe::TwoBody {
            primary,
            secondary,
            semi_major_axis: semi_major_axis_metres as f64,
            eccentricity: f64::from(eccentricity_millionths) / 1e6,
            seed,
        },
    }
}

const fn unfit(error: StartError) -> UnfitRecipe {
    match error {
        StartError::TwoBody(TwoBodyError::EccentricityOutsideTheEllipse) => {
            UnfitRecipe::EccentricityOutsideTheEllipse
        }
        StartError::TwoBody(TwoBodyError::SemiMajorAxisNotPositive) => {
            UnfitRecipe::SemiMajorAxisNotPositive
        }
        StartError::TwoBody(TwoBodyError::NoMassParameter) => UnfitRecipe::NoMassParameter,
        StartError::TwoBody(TwoBodyError::OrbitBeyondTheFrame) => UnfitRecipe::OrbitBeyondTheFrame,
        StartError::StepBelowTheUnit => UnfitRecipe::StepBelowTheUnit,
    }
}

impl ForEvolvingUniverses for Writer {
    fn start(&mut self, recipe: evolving::Recipe) -> Result<Committed, UnfitRecipe> {
        let universe = Universe::start(self::recipe(recipe)).map_err(unfit)?;
        Ok(self.publish(universe))
    }

    /// An advance that commits no revision, towards a date that the universe has reached,
    /// publishes nothing.
    fn advance(&mut self, towards: Date) -> Result<Committed, Refusal> {
        let last = self.universe.as_ref().ok_or(Refusal::NoUniverse)?;
        let mut next = Universe::clone(last);
        next.advance_towards(towards)
            .map_err(|AdvanceError::UnsafeStep(_)| Refusal::UnsafeStep)?;
        if next.revision() == last.revision() {
            return Ok(committed(last));
        }
        Ok(self.publish(next))
    }
}

/// The facts of a committed revision, read from the last revision published, which one request
/// takes once. The trail retains every revision of its window; the bodies, with their velocities
/// and mass parameters, only that last revision, so a request of bodies at an older revision is
/// refused as expired, naming the last. A request of facts that asks for nothing still names the
/// date of its revision.
impl ForInspectingUniverses for Reader {
    fn inspect(&self, request: Request) -> Result<Sealed<Facts>, inspecting::Refusal> {
        let (revision, scope, fields) = match request {
            Request::Facts {
                revision,
                scope,
                fields,
            } => (revision, scope, fields),
            Request::Preview => return Err(inspecting::Refusal::NotYetOffered(Unoffered::Preview)),
            Request::Causes => return Err(inspecting::Refusal::NotYetOffered(Unoffered::Causes)),
            Request::Checkpoint => {
                return Err(inspecting::Refusal::NotYetOffered(Unoffered::Checkpoint));
            }
        };
        if fields.predicted_path {
            return Err(inspecting::Refusal::NotYetOffered(Unoffered::PredictedPath));
        }
        let universe = self.last().ok_or(inspecting::Refusal::NoUniverse)?;
        let root = universe.root_frame();
        if scope != root {
            return Err(inspecting::Refusal::IncompatibleScope { root });
        }
        let reading = universe
            .trail()
            .read(revision)
            .map_err(|error| match error {
                TrailError::Expired(window) => inspecting::Refusal::Expired(self::window(window)),
                TrailError::NotYetCommitted { newest } => {
                    inspecting::Refusal::NotYetCommitted { newest }
                }
            })?;
        // An empty universe has no frame of leaf cells, and no body to place in one.
        let leaf_edge_exponent = universe
            .bodies()
            .map_or(0, |bodies| bodies.frame().leaf_edge_exponent());
        let bodies = if fields.bodies {
            if revision != universe.revision() {
                return Err(inspecting::Refusal::Expired(Window {
                    oldest: universe.revision(),
                    date: universe.date(),
                }));
            }
            let mut answered: Vec<Body> = universe.bodies().map_or_else(Vec::new, |bodies| {
                (0..bodies.len())
                    .filter_map(|index| bodies.body(index))
                    .map(|body| Body {
                        identifier: body.identifier,
                        mass_parameter: body.mass_parameter,
                        position: body.position.exact(root, leaf_edge_exponent),
                        velocity: body.velocity,
                    })
                    .collect()
            });
            // In the sequence of the identifiers, as the rows of the trail.
            answered.sort_unstable_by_key(|body| body.identifier);
            Some(answered)
        } else {
            None
        };
        let trail = fields.trail.then(|| Trail {
            window: window(reading.window),
            rows: reading
                .rows
                .iter()
                .map(|row| TrailRow {
                    revision: row.revision,
                    date: row.date,
                    bodies: row
                        .bodies
                        .iter()
                        .map(|body| TrailBody {
                            identifier: body.identifier(),
                            position: body.exact(root, leaf_edge_exponent),
                            segment: body.segment(),
                        })
                        .collect(),
                })
                .collect(),
        });
        Ok(Sealed::new(
            revision,
            reading.date,
            universe.unit().nanoseconds,
            root,
            Facts { bodies, trail },
        ))
    }
}

const fn window(window: trail::Window) -> Window {
    Window {
        oldest: window.oldest,
        date: window.date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_kernel::{MassParameter, PersistentIdentifier, Revision};
    use simulation_domain::exact_state::ExactBody;
    use simulation_driving_port_for_inspecting_universes::Fields;

    /// REVISION-3: a reader that holds a revision keeps reading it, whole and unchanged, while
    /// the writer publishes newer ones, and its next reading finds the last. The Sun and the
    /// Earth of `sun-earth` commit a day, revision 1, which the reader takes; the writer then
    /// publishes 39 days more, one revision each.
    #[test]
    fn a_reader_holding_an_older_revision_keeps_reading_it_unchanged_while_the_writer_publishes_newer_ones()
     {
        let [primary, secondary] =
            [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap());
        let (mut writer, reader) = simulation();
        assert!(reader.last().is_none());
        writer
            .start(evolving::Recipe::TwoBody {
                primary,
                secondary,
                semi_major_axis_metres: 149_597_870_700,
                eccentricity_millionths: 0,
                seed: 137,
            })
            .unwrap();
        writer.advance(Date { units: 86_400 }).unwrap();
        let held = reader.last().unwrap();
        let as_taken = Universe::clone(&held);
        for day in 2..=40 {
            writer
                .advance(Date {
                    units: day * 86_400,
                })
                .unwrap();
        }
        let last = reader.last().unwrap();
        println!(
            "held: revision {:?}, trail window {:?}; last: revision {:?}",
            held.revision(),
            held.trail().window(),
            last.revision()
        );
        assert_eq!(*held, as_taken);
        assert_eq!(held.revision(), Revision { number: 1 });
        assert!(held.trail().read(Revision { number: 2 }).is_err());
        assert_eq!(last.revision(), Revision { number: 40 });
        assert!(last.trail().read(Revision { number: 1 }).is_ok());
    }

    /// The root frame of a universe of two bodies: the identifier after theirs, 1 and 2.
    const ROOT: PersistentIdentifier = PersistentIdentifier { number: 3 };

    /// The request of the bodies and the trail of the revision `revision`.
    fn every_field_at(revision: u64) -> Request {
        Request::Facts {
            revision: Revision { number: revision },
            scope: ROOT,
            fields: Fields {
                bodies: true,
                trail: true,
                predicted_path: false,
            },
        }
    }

    /// `sun-earth-escaping` of documentation/reference/test-strategy/fixtures.md: `sun-earth`
    /// at its start, as the simulation answers it through its ports, with the Earth leaving at
    /// 10⁷ m/s straight away from the Sun, along x.
    fn sun_earth_escaping() -> ExactState {
        let [primary, secondary] =
            [1.327_124_4e20, 3.986_004e14].map(|value| MassParameter::new(value).unwrap());
        let (mut writer, reader) = simulation();
        writer
            .start(evolving::Recipe::TwoBody {
                primary,
                secondary,
                semi_major_axis_metres: 149_597_870_700,
                eccentricity_millionths: 0,
                seed: 137,
            })
            .unwrap();
        let (_epoch, facts) = reader.inspect(every_field_at(0)).unwrap().into_parts();
        let bodies = facts.bodies.unwrap();
        ExactState {
            leaf_edge_exponent: bodies[0].position.leaf_edge_exponent(),
            bodies: bodies
                .iter()
                .map(|body| ExactBody {
                    identifier: body.identifier,
                    position: body.position,
                    velocity: if body.identifier == (PersistentIdentifier { number: 2 }) {
                        [1e7, 0.0, 0.0]
                    } else {
                        body.velocity
                    },
                    mass_parameter: body.mass_parameter,
                })
                .collect(),
            seed: 137,
        }
    }

    /// The bits of one body of an answer: the cell code and the offsets of its exact position,
    /// and its velocity.
    type BodyBits = (u64, [u32; 3], [u64; 3]);

    /// The bits of what an answer holds: its revision and its date, the bits of each body, and
    /// the window of its trail.
    fn bits(answer: &Sealed<Facts>) -> (Revision, Date, Vec<BodyBits>, Window) {
        let (date, facts) = answer.clone().into_parts();
        let bodies = facts
            .bodies
            .unwrap()
            .iter()
            .map(|body| {
                (
                    body.position.cell_code(),
                    body.position.offset_bits(),
                    body.velocity.map(f64::to_bits),
                )
            })
            .collect();
        (answer.revision(), date, bodies, facts.trail.unwrap().window)
    }

    /// CRITERION-ARCHITECTURE-7 (REVISION-2): a change refused after its preparation leaves no
    /// part of itself in any revision. `sun-earth-escaping` commits a day, 10 steps of 2¹³ s,
    /// revision 1 at 81 920 s. An advance towards 172 800 s takes step 11 on the copy, to
    /// 90 112 s, and the drift of step 12, to 98 304 s, carries the Earth out of the frame, which
    /// it crosses at 94 992.0 s: the writer refuses the advance as an unsafe step. A reader taken before the advance, and a reading after it, see the same
    /// revision, date, exact positions, velocities and trail; revision 2 is not yet committed.
    /// Then an advance towards 95 000 s commits step 11 alone, 90 112 s, as revision 2, and one
    /// towards 98 304 s is refused at step 12: the refused advance had taken one step on its
    /// copy before its refusal.
    #[test]
    fn criterion_architecture_7_an_advance_refused_part_way_through_the_writer_publishes_nothing_and_keeps_the_last_revision()
     {
        let (mut writer, reader) = simulation_from_exact_state(&sun_earth_escaping()).unwrap();
        let day = writer.advance(Date { units: 86_400 }).unwrap();
        assert_eq!(
            (day.date, day.revision),
            (Date { units: 81_920 }, Revision { number: 1 })
        );
        let earlier = reader.clone();
        let before = earlier.inspect(every_field_at(1)).unwrap();

        let refused = writer.advance(Date { units: 172_800 });

        let after = reader.inspect(every_field_at(1)).unwrap();
        println!("refused: {refused:?}; before and after: {:?}", bits(&after));
        assert_eq!(refused, Err(Refusal::UnsafeStep));
        assert_eq!(bits(&after), bits(&before));
        assert_eq!(after, before);
        assert_eq!(
            earlier.inspect(every_field_at(2)),
            Err(inspecting::Refusal::NotYetCommitted {
                newest: Revision { number: 1 }
            })
        );
        let step_11 = writer.advance(Date { units: 95_000 }).unwrap();
        assert_eq!(
            (step_11.date, step_11.revision),
            (Date { units: 90_112 }, Revision { number: 2 })
        );
        assert_eq!(
            writer.advance(Date { units: 98_304 }),
            Err(Refusal::UnsafeStep)
        );
    }

    /// A refused advance publishes nothing, not even a copy equal to the last revision: the
    /// pointer that a reader takes after the refusal is the one that the writer published
    /// before it. The ports cannot tell an equal copy from the revision itself, so this test
    /// reads the pointer, behind them.
    #[test]
    fn a_refused_advance_publishes_nothing_not_even_an_equal_copy() {
        let (mut writer, reader) = simulation_from_exact_state(&sun_earth_escaping()).unwrap();
        writer.advance(Date { units: 86_400 }).unwrap();
        let published = reader.last().unwrap();
        assert_eq!(
            writer.advance(Date { units: 172_800 }),
            Err(Refusal::UnsafeStep)
        );
        assert!(Arc::ptr_eq(&published, &reader.last().unwrap()));
    }
}
