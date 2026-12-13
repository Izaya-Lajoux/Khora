//! Recorded observations, in place of the roles: each one serves once, in order, and the last
//! one stays.

use presentation_driven_port_for_observing_universes::{
    ForObservingUniverses, Observation, Refusal,
};
use std::cell::RefCell;

#[derive(Debug, Default)]
pub struct RecordedObservations {
    remaining: RefCell<Vec<Result<Observation, Refusal>>>,
}

impl RecordedObservations {
    /// Serves these observations, in order.
    pub fn new(observations: Vec<Result<Observation, Refusal>>) -> Self {
        Self {
            remaining: RefCell::new(observations.into_iter().rev().collect()),
        }
    }
}

impl ForObservingUniverses for RecordedObservations {
    fn observe(&self) -> Result<Observation, Refusal> {
        let mut remaining = self.remaining.borrow_mut();
        if remaining.len() > 1 {
            remaining
                .pop()
                .unwrap_or_else(|| Err(Refusal("nothing recorded".to_owned())))
        } else {
            remaining
                .last()
                .cloned()
                .unwrap_or_else(|| Err(Refusal("nothing recorded".to_owned())))
        }
    }
}
