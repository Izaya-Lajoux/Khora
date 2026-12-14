//! The domain of the simulation: the universe and its timeline, the bodies in the cells of their
//! reference frame, with the keyed draws that round their state, and the tori of the galactic
//! populations in their potential.

pub mod bodies;
pub mod potential;
pub mod random;
pub mod reference_frame;
pub mod rounding;
pub mod torus;

use shared_kernel::{Date, Revision};

/// The identifier that names one entity for the whole history of a universe: the key of the
/// subject of its draws (ROUNDING-2). A generated member will take the key that POPULATION-5 gives
/// it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersistentIdentifier {
    pub number: u64,
}

/// What a universe starts from (START-1). Only the empty universe exists yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipe {
    /// A universe with no body.
    Empty,
}

/// The unit of the dates of a universe, in nanoseconds of the International System.
/// The unit of the molecular scale will need a finer one: expected change 13 of
/// documentation/reference/architecture/modules.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateUnit {
    pub nanoseconds: u64,
}

/// A universe on its one timeline (TIMELINE-1): its date and its last committed revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Universe {
    unit: DateUnit,
    date: Date,
    revision: Revision,
}

impl Universe {
    /// A universe at the epoch of its timeline, as its recipe gives it.
    pub const fn start(recipe: Recipe) -> Self {
        match recipe {
            // A second: the scales of an empty universe are those of its first bodies.
            Recipe::Empty => Self {
                unit: DateUnit {
                    nanoseconds: 1_000_000_000,
                },
                date: Date { units: 0 },
                revision: Revision { number: 0 },
            },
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

    /// Advances the date to the target, and commits a revision there; a target at or before the
    /// date changes nothing, since the timeline runs one way. An empty universe owes no work, so
    /// it reaches any target.
    pub const fn advance_towards(&mut self, target: Date) {
        if target.units > self.date.units {
            self.date = target;
            self.revision = Revision {
                number: self.revision.number + 1,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_never_goes_back_and_each_advance_commits_one_revision() {
        let mut universe = Universe::start(Recipe::Empty);
        universe.advance_towards(Date { units: 10 });
        universe.advance_towards(Date { units: 5 });
        universe.advance_towards(Date { units: 10 });
        assert_eq!(universe.date(), Date { units: 10 });
        assert_eq!(universe.revision(), Revision { number: 1 });
    }
}
