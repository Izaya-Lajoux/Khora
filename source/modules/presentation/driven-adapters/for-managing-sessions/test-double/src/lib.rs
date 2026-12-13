//! Recorded refusals, in place of the roles: records each request, and refuses those that it is
//! told to refuse.

use presentation_driven_port_for_managing_sessions::{ForManagingSessions, Refusal, Request};
use std::cell::RefCell;

#[derive(Debug, Default)]
pub struct RecordingSessions {
    refusal: Option<Refusal>,
    received: RefCell<Vec<Request>>,
}

impl RecordingSessions {
    /// Refuses every request, with this reason.
    pub fn refusing(reason: &str) -> Self {
        Self {
            refusal: Some(Refusal(reason.to_owned())),
            received: RefCell::default(),
        }
    }

    /// The requests received so far, in order.
    pub fn received(&self) -> Vec<Request> {
        self.received.borrow().clone()
    }
}

impl ForManagingSessions for &RecordingSessions {
    fn manage(&self, request: Request) -> Result<(), Refusal> {
        self.received.borrow_mut().push(request);
        self.refusal.clone().map_or(Ok(()), Err)
    }
}
