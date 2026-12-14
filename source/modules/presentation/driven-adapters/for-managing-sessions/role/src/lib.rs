//! The connector from the presentation to the roles, for the session (DEPENDENCY-4).

use presentation_driven_port_for_managing_sessions::{
    ForManagingSessions, Refusal, Request, UnfitUniverse,
};
use role_driving_port_for_managing_sessions as role;

/// The roles, as the presentation manages its session through them.
#[derive(Debug)]
pub struct Roles<Port>(pub Port);

const fn unfit(unfit: role::UnfitUniverse) -> UnfitUniverse {
    match unfit {
        role::UnfitUniverse::EccentricityOutsideTheEllipse => {
            UnfitUniverse::EccentricityOutsideTheEllipse
        }
        role::UnfitUniverse::SemiMajorAxisNotPositive => UnfitUniverse::SemiMajorAxisNotPositive,
        role::UnfitUniverse::NoMassParameter => UnfitUniverse::NoMassParameter,
        role::UnfitUniverse::OrbitBeyondTheFrame => UnfitUniverse::OrbitBeyondTheFrame,
        role::UnfitUniverse::StepBelowTheUnit => UnfitUniverse::StepBelowTheUnit,
    }
}

impl<Port: role::ForManagingSessions> ForManagingSessions for Roles<Port> {
    fn manage(&self, request: Request) -> Result<(), Refusal> {
        let request = match request {
            Request::StartEmptyUniverse => role::Request::Start(role::StartingUniverse::Empty),
            Request::StartTwoBody {
                primary,
                secondary,
                semi_major_axis_metres,
                eccentricity_millionths,
                seed,
            } => role::Request::Start(role::StartingUniverse::TwoBody {
                primary,
                secondary,
                semi_major_axis_metres,
                eccentricity_millionths,
                seed,
            }),
            Request::Pause => role::Request::Pause,
            Request::Resume => role::Request::Resume,
            Request::SetPace {
                nanoseconds_per_second,
            } => role::Request::SetPace {
                nanoseconds_per_second,
            },
        };
        self.0
            .manage(request)
            .map(|_| ())
            .map_err(|refusal| match refusal {
                role::Refusal::NoSession => Refusal::NoSession,
                role::Refusal::ZeroPace => Refusal::ZeroPace,
                role::Refusal::UnfitUniverse(reason) => Refusal::UnfitUniverse(unfit(reason)),
            })
    }
}
