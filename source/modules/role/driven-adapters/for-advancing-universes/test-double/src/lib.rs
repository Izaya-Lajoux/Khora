//! A universe with scripted outcomes, in place of the simulation: it reaches each date asked,
//! or refuses as told, and records each request.

use role_driven_port_for_advancing_universes::{
    Advanced, ForAdvancingUniverses, Refusal, StartingUniverse,
};
use shared_kernel::{Date, Revision};
use std::sync::{Arc, Mutex, PoisonError};

/// The requests that the universe received: `start`, or the date of each advance.
pub type Requests = Arc<Mutex<Vec<Option<Date>>>>;

/// Reaches each date asked, with dates in seconds, unless it is told to refuse.
#[derive(Debug, Default)]
pub struct ScriptedUniverse {
    reached: Option<Advanced>,
    refusing: bool,
    requests: Requests,
}

impl ForAdvancingUniverses for ScriptedUniverse {
    fn start(&mut self, _universe: StartingUniverse) -> Advanced {
        self.record(None);
        *self.reached.insert(Advanced {
            date: Date { units: 0 },
            revision: Revision { number: 0 },
            unit_nanoseconds: 1_000_000_000,
        })
    }

    fn advance(&mut self, towards: Date) -> Result<Advanced, Refusal> {
        self.record(Some(towards));
        let reached = self
            .reached
            .as_mut()
            .ok_or_else(|| Refusal("no universe".to_owned()))?;
        if self.refusing {
            return Err(Refusal("refused by the script".to_owned()));
        }
        reached.date = towards;
        reached.revision.number += 1;
        Ok(*reached)
    }
}

impl ScriptedUniverse {
    /// A universe that refuses each advance.
    pub fn refusing() -> Self {
        Self {
            refusing: true,
            ..Self::default()
        }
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
