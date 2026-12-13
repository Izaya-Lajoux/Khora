//! The types that the three modules of the product carry with one meaning:
//! documentation/reference/architecture/modules.md, shared kernel. It holds types only, and
//! depends on nothing (DEPENDENCY-6).

/// An instant of the timeline: a count of the unit that the universe declares, from the epoch
/// of that universe (TIMELINE-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub units: i64,
}

/// A span of the timeline, in the unit that the universe declares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    pub units: i64,
}

/// The identifier of a revision: a complete state of a universe, published at a date.
/// Each commit publishes the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision {
    pub number: u64,
}
