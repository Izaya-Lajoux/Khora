//! A universe with scripted outcomes, in place of the simulation: it reaches each later date
//! asked, or refuses as told, and records each request. The tests of configurator-batch hold it
//! to the same contract as the simulation.

use role_driven_port_for_advancing_universes::{
    Advanced, ForAdvancingUniverses, Refusal, StartingUniverse, UnfitUniverse,
};
use shared_kernel::{Date, PersistentIdentifier, Revision};
use std::sync::{Arc, Mutex, PoisonError};

/// The requests that the universe received: `start`, or the date of each advance.
pub type Requests = Arc<Mutex<Vec<Option<Date>>>>;

/// Reaches each later date asked, with dates in seconds, unless it is told to refuse.
#[derive(Debug, Default)]
pub struct ScriptedUniverse {
    reached: Option<Advanced>,
    /// The refusal of each advance, when it is told to refuse.
    refusing: Option<Refusal>,
    /// The refusal of each start, when it is told to refuse.
    unfit: Option<UnfitUniverse>,
    requests: Requests,
}

impl ForAdvancingUniverses for ScriptedUniverse {
    /// Starts any universe asked, at date 0 of a unit of a second, in a root frame of identifier
    /// 1, unless it is told to refuse a later start: a refused start leaves the earlier universe,
    /// as the simulation does.
    fn start(&mut self, _universe: StartingUniverse) -> Result<Advanced, UnfitUniverse> {
        self.record(None);
        if let (Some(unfit), Some(_)) = (self.unfit, self.reached) {
            return Err(unfit);
        }
        Ok(*self.reached.insert(Advanced {
            date: Date { units: 0 },
            revision: Revision { number: 0 },
            unit_nanoseconds: 1_000_000_000,
            root_frame: PersistentIdentifier { number: 1 },
        }))
    }

    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal> {
        self.record(Some(towards));
        let reached = self.reached.as_mut().ok_or(Refusal::NoUniverse)?;
        if let Some(refusal) = self.refusing {
            return Err(refusal);
        }
        // As the simulation does, a date at or before the date reached changes nothing, since the
        // timeline runs one way (TIMELINE-1).
        if towards.units > reached.date.units {
            reached.date = towards;
            reached.revision.number += 1;
        }
        Ok(*reached)
    }
}

impl ScriptedUniverse {
    /// A universe that refuses each advance with `refusal`: `NoUniverse`, as one that never
    /// started would, or `UnsafeStep`, as one whose bodies cannot take a step would.
    pub fn refusing(refusal: Refusal) -> Self {
        Self {
            refusing: Some(refusal),
            ..Self::default()
        }
    }

    /// A universe that starts once, then refuses each later start with `unfit`.
    #[must_use]
    pub const fn then_unfit(mut self, unfit: UnfitUniverse) -> Self {
        self.unfit = Some(unfit);
        self
    }

    /// The requests received so far, shared so that the test reads them while the roles own
    /// the universe.
    pub fn requests(&self) -> Requests {
        Arc::clone(&self.requests)
    }

    fn record(&self, request: Option<Date>) {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request);
    }
}
