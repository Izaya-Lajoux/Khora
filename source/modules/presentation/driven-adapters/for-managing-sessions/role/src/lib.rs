//! The connector from the presentation to the roles, for the session (DEPENDENCY-4).

use presentation_driven_port_for_managing_sessions::{ForManagingSessions, Refusal, Request};
use role_driving_port_for_managing_sessions as role;

/// The roles, as the presentation manages its session through them.
#[derive(Debug)]
pub struct Roles<Port>(pub Port);

impl<Port: role::ForManagingSessions> ForManagingSessions for Roles<Port> {
    fn manage(&self, request: Request) -> Result<(), Refusal> {
        let request = match request {
            Request::StartEmptyUniverse => role::Request::Start(role::StartingUniverse::Empty),
            Request::Pause => role::Request::Pause,
            Request::Resume => role::Request::Resume,
            Request::SetPace {
                nanoseconds_per_second,
            } => role::Request::SetPace {
                nanoseconds_per_second,
            },
        };
        self.0.manage(request).map(|_| ()).map_err(|refusal| {
            Refusal(
                match refusal {
                    role::Refusal::NoSession => "no session: start one in an empty universe",
                    role::Refusal::ZeroPace => "a pace of zero: pause instead",
                }
                .to_owned(),
            )
        })
    }
}
