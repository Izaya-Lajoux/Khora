//! The trail of the bodies of a universe: a bounded ring of rows, each the positions of every body
//! at one sampled date, kept by whole revision, from which a view draws where each body went
//! (OBSERVATION-7).
//!
//! The universe writes the trail as it commits (ADR 0021, one writer): the rows of one commit
//! carry the revision that the commit publishes, and the last of them, its head, holds the state
//! at the date of that revision. Between two heads the universe samples the state every
//! `sampling_stride` steps, a power of two of steps no longer than the shortest dynamical time at
//! the start over `SAMPLES_PER_DYNAMICAL_TIME`, so that a view that joins the rows by straight
//! lines follows the orbit; a commit that would hold more than `ROWS_PER_COMMIT` rows samples less
//! often, by doublings of the stride. The ring holds at most `CAPACITY` rows, and drops its
//! oldest revisions whole, so that a revision in the window keeps every row that it committed.
//!
//! Each body of a row carries its segment: a number that grows at each event that changes the
//! body, such as a merger, an impulse or a change of container. A view joins two rows of a body
//! only within one segment, and never draws its motion across such an event (OBSERVATION-8). No
//! such event exists yet, so every segment stays 0.

use crate::reference_frame::Position;
use shared_kernel::{Date, ExactPosition, PersistentIdentifier, Revision};
use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;

/// The rows that the trail of a universe holds at most: 4 096 rows of two bodies take 4 096 ×
/// (40 + 2 × 40) bytes, about 480 KiB, and keep at least 16 commits of `ROWS_PER_COMMIT` rows.
/// A ring of no row could not hold the head of a commit, so the type refuses it.
pub const CAPACITY: NonZeroUsize = NonZeroUsize::new(4_096).expect("a capacity of rows");

/// The rows that one commit adds at most, its head included: a sixteenth of `CAPACITY`.
pub const ROWS_PER_COMMIT: usize = 256;

// A commit fits in the ring, so the ring drops only whole revisions older than the commit.
const _: () = assert!(ROWS_PER_COMMIT < CAPACITY.get());

/// The samples per shortest dynamical time τ at the start: a sample at most every τ/64. Along a
/// circle of radius r, τ = 1/n is the time of one radian, so a chord between two samples lies at
/// most r (1 − cos(1/128)), 3.1 × 10⁻⁵ r, from the arc: Kepler's third law, n² r³ = μ, and the
/// sagitta of an arc of angle θ, r (1 − cos(θ/2)).
pub const SAMPLES_PER_DYNAMICAL_TIME: f64 = 64.0;

/// One body in one row: its identifier, its position and its segment. Its fields stay private,
/// and its position is a `Position`, whose own fields are private and whose every constructor
/// checks its key and its offsets: a row holds no position that `ExactPosition` would refuse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrailBody {
    identifier: PersistentIdentifier,
    position: Position,
    segment: u64,
}

impl TrailBody {
    /// The body `identifier` at `position`, in the segment `segment`.
    pub const fn new(identifier: PersistentIdentifier, position: Position, segment: u64) -> Self {
        Self {
            identifier,
            position,
            segment,
        }
    }

    pub const fn identifier(self) -> PersistentIdentifier {
        self.identifier
    }

    pub const fn position(self) -> Position {
        self.position
    }

    pub const fn segment(self) -> u64 {
        self.segment
    }

    /// The position of the body in bits, in the frame of the container `frame`, whose leaf edge is
    /// 2^`leaf_edge_exponent` m, as `Position::exact` gives it.
    pub fn exact(self, frame: PersistentIdentifier, leaf_edge_exponent: i32) -> ExactPosition {
        self.position.exact(frame, leaf_edge_exponent)
    }
}

/// The bodies at one sampled date, in the sequence of their identifiers, with the revision whose
/// commit wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct TrailRow {
    pub revision: Revision,
    pub date: Date,
    pub bodies: Vec<TrailBody>,
}

/// What the trail retains: its oldest revision and the date of its oldest row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub oldest: Revision,
    pub date: Date,
}

/// Why the trail cannot answer at a revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailError {
    /// A revision older than the window: the oldest retained is named.
    Expired(Window),
    /// A revision that no commit has published yet: the newest is named.
    NotYetCommitted { newest: Revision },
}

/// The rows of a revision and of the revisions before it that the window keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct TrailReading<'trail> {
    pub window: Window,
    /// The date of the revision read, that of its head.
    pub date: Date,
    /// Every row retained up to the revision read, none above it.
    pub rows: Vec<&'trail TrailRow>,
}

/// The ring of rows, by commit: the rows of a commit never change once it is in the ring, so each
/// commit is shared behind an `Arc`, and a copy of the trail, as a published revision holds one,
/// copies one pointer per retained commit and no row.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail {
    commits: VecDeque<Arc<[TrailRow]>>,
    /// The rows of every retained commit.
    rows: usize,
    capacity: usize,
}

impl Trail {
    /// The trail of `CAPACITY` rows, from its first row.
    pub fn new(first: TrailRow) -> Self {
        Self::with_capacity(CAPACITY, first)
    }

    /// The trail of `capacity` rows, which a test makes small.
    pub(crate) fn with_capacity(capacity: NonZeroUsize, first: TrailRow) -> Self {
        Self {
            commits: VecDeque::from([Arc::from([first])]),
            rows: 1,
            capacity: capacity.get(),
        }
    }

    /// The window: the oldest retained revision and the date of its first row.
    pub fn window(&self) -> Window {
        let first = &self.commits[0][0];
        Window {
            oldest: first.revision,
            date: first.date,
        }
    }

    /// Adds the rows of one commit, all of one revision, its head last, then drops the oldest
    /// revisions whole until the ring holds at most its capacity. A commit of more rows than the
    /// capacity keeps its head and as many of its last rows as fit. A commit of no row adds
    /// nothing.
    pub fn commit(&mut self, rows: impl IntoIterator<Item = TrailRow>) {
        let mut rows: Vec<TrailRow> = rows.into_iter().collect();
        if rows.is_empty() {
            return;
        }
        rows.drain(..rows.len().saturating_sub(self.capacity));
        self.rows += rows.len();
        self.commits.push_back(Arc::from(rows));
        // The commit just added fits alone, so the loop stops before it.
        while self.rows > self.capacity
            && let Some(oldest) = self.commits.pop_front()
        {
            self.rows -= oldest.len();
        }
    }

    /// The rows up to `revision` that the window keeps, with the window and the date of
    /// `revision`.
    pub fn read(&self, revision: Revision) -> Result<TrailReading<'_>, TrailError> {
        let window = self.window();
        let newest = self.commits[self.commits.len() - 1]
            .last()
            .map_or(window.oldest, |head| head.revision);
        if revision > newest {
            return Err(TrailError::NotYetCommitted { newest });
        }
        if revision < window.oldest {
            return Err(TrailError::Expired(window));
        }
        let rows: Vec<&TrailRow> = self
            .commits
            .iter()
            .flat_map(|commit| commit.iter())
            .take_while(|row| row.revision <= revision)
            .collect();
        Ok(TrailReading {
            window,
            date: rows[rows.len() - 1].date,
            rows,
        })
    }
}

/// The stride of the samples of one commit, in steps: `base`, doubled until the multiples of the
/// stride among the steps after `first` and before the head, the last of `steps`, leave room for
/// the head within `ROWS_PER_COMMIT` rows. Steps count from the start of the run.
pub fn sampling_stride(first: u64, steps: u64, base: u64) -> u64 {
    let multiples =
        |stride: u64| first.saturating_add(steps).saturating_sub(1) / stride - first / stride;
    let mut stride = base.max(1);
    while steps > 0 && multiples(stride) + 1 > ROWS_PER_COMMIT as u64 {
        stride = stride.saturating_mul(2);
    }
    stride
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(revision: u64, date: i64) -> TrailRow {
        TrailRow {
            revision: Revision { number: revision },
            date: Date { units: date },
            bodies: Vec::new(),
        }
    }

    /// The boundary of the window: a ring of 4 rows, after 6 revisions of one row each, keeps
    /// revisions 2 to 5. Revision 2 reads; revision 1 is refused as expired, naming revision 2
    /// and its date; revision 6 is refused as not yet committed, naming revision 5; and no
    /// reading holds a row above the revision that it asks.
    #[test]
    fn the_trail_answers_within_its_window_and_names_its_bounds_outside() {
        let mut trail = Trail::with_capacity(NonZeroUsize::new(4).unwrap(), row(0, 0));
        for revision in 1..6 {
            trail.commit([row(revision, 10 * revision as i64)]);
        }
        let oldest = Window {
            oldest: Revision { number: 2 },
            date: Date { units: 20 },
        };
        assert_eq!(trail.window(), oldest);
        let read = trail.read(Revision { number: 2 }).unwrap();
        assert_eq!(
            (read.window, read.date, read.rows.len()),
            (oldest, oldest.date, 1)
        );
        assert_eq!(
            trail.read(Revision { number: 1 }),
            Err(TrailError::Expired(oldest))
        );
        assert_eq!(
            trail.read(Revision { number: 6 }),
            Err(TrailError::NotYetCommitted {
                newest: Revision { number: 5 }
            })
        );
        for revision in 2..=5 {
            let asked = Revision { number: revision };
            let read = trail.read(asked).unwrap();
            assert!(read.rows.iter().all(|row| row.revision <= asked));
            assert_eq!(read.rows.len(), revision as usize - 1);
            assert_eq!(
                read.date,
                Date {
                    units: 10 * revision as i64
                }
            );
        }
    }

    /// The ring drops its oldest revisions whole: a revision of three rows leaves at once.
    #[test]
    fn the_trail_drops_its_oldest_revisions_whole() {
        let mut trail = Trail::with_capacity(NonZeroUsize::new(4).unwrap(), row(0, 0));
        trail.commit([row(1, 1), row(1, 2), row(1, 3)]);
        assert_eq!(trail.window().oldest, Revision { number: 0 });
        trail.commit([row(2, 4)]);
        assert_eq!(trail.window().oldest, Revision { number: 1 });
        trail.commit([row(3, 5)]);
        assert_eq!(trail.window().oldest, Revision { number: 2 });
        assert_eq!(trail.read(Revision { number: 3 }).unwrap().rows.len(), 2);
    }

    /// A copy of the trail, as a published revision holds one, shares the rows of every commit
    /// that it retains with the original, and copies none: a commit to the original afterwards
    /// leaves the copy as it was.
    #[test]
    fn a_copy_of_the_trail_shares_the_rows_of_its_commits() {
        let mut trail = Trail::with_capacity(NonZeroUsize::new(4).unwrap(), row(0, 0));
        trail.commit([row(1, 1), row(1, 2)]);
        let copy = trail.clone();
        assert!(
            trail
                .commits
                .iter()
                .zip(&copy.commits)
                .all(|(original, copied)| Arc::ptr_eq(original, copied))
        );
        trail.commit([row(2, 3), row(2, 4)]);
        assert_eq!(copy.window().oldest, Revision { number: 0 });
        assert_eq!(copy.read(Revision { number: 1 }).unwrap().rows.len(), 3);
        assert_eq!(trail.window().oldest, Revision { number: 1 });
    }

    /// The stride doubles until the samples of a commit and its head fit in `ROWS_PER_COMMIT`.
    #[test]
    fn a_long_commit_samples_less_often_and_keeps_room_for_its_head() {
        assert_eq!(sampling_stride(0, 42, 8), 8);
        assert_eq!(sampling_stride(0, 0, 8), 8);
        let steps = 100 * ROWS_PER_COMMIT as u64;
        let stride = sampling_stride(5, steps, 8);
        let samples = (5 + steps - 1) / stride - 5 / stride;
        assert!(samples < ROWS_PER_COMMIT as u64);
        assert!((5 + steps - 1) / (stride / 2) - 5 / (stride / 2) >= ROWS_PER_COMMIT as u64);
        assert_eq!(sampling_stride(0, u64::MAX / 2, 1).count_ones(), 1);
    }
}
