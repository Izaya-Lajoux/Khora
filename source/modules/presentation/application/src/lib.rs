//! The presentation: turns the situation of the player into a view, and the requests of the
//! player into requests to the roles. It holds no rule about what a role allows
//! (PRESENTATION-1): it shows what the roles answer.

use presentation_domain::{
    Direction, Viewpoint, to_metres, two_body_eccentric, written_date, written_distance,
    written_pace,
};
use presentation_driven_port_for_managing_sessions::{
    self as managing, ForManagingSessions, UnfitUniverse,
};
use presentation_driven_port_for_observing_universes::{
    self as observing, ForObservingUniverses, ObservedBody,
};
use presentation_driving_port_for_playing_sessions::{
    self as playing, ForPlayingSessions, Request, View,
};

const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;

/// What the player reads while no session has started, and how to start one.
const NO_SESSION: &str = "no session: start one in an empty universe";

/// Why the roles refused a request about the session, in words for the player.
const fn written_refusal(refusal: managing::Refusal) -> &'static str {
    match refusal {
        managing::Refusal::NoSession => NO_SESSION,
        managing::Refusal::ZeroPace => "a pace of zero: pause instead",
        managing::Refusal::UnfitUniverse(UnfitUniverse::EccentricityOutsideTheEllipse) => {
            "an eccentricity of one or more: no ellipse"
        }
        managing::Refusal::UnfitUniverse(UnfitUniverse::SemiMajorAxisNotPositive) => {
            "a semi-major axis of zero"
        }
        managing::Refusal::UnfitUniverse(UnfitUniverse::NoMassParameter) => {
            "two bodies without mass: nothing pulls"
        }
        managing::Refusal::UnfitUniverse(UnfitUniverse::OrbitBeyondTheFrame) => {
            "an orbit too wide to hold its bodies precisely"
        }
        managing::Refusal::UnfitUniverse(UnfitUniverse::StepBelowTheUnit) => {
            "an orbit too fast for the dates to mark each step"
        }
    }
}

/// The distance of each body from the heaviest, the first of the heaviest if several weigh the
/// same, in the words of the player: `body 2: 0.400000 au from body 1`. A body in another frame
/// than the heaviest has no line, since the presentation does not chain frames yet.
fn written_distances(bodies: &[ObservedBody]) -> Vec<String> {
    let Some(anchor) = bodies.iter().reduce(|heaviest, body| {
        if body.mass_parameter > heaviest.mass_parameter {
            body
        } else {
            heaviest
        }
    }) else {
        return Vec::new();
    };
    bodies
        .iter()
        .filter(|body| body.identifier != anchor.identifier)
        .filter_map(|body| {
            to_metres(body.position, anchor.position).map(|display| {
                format!(
                    "body {}: {} from body {}",
                    body.identifier.number,
                    written_distance(display.distance_metres()),
                    anchor.identifier.number
                )
            })
        })
        .collect()
}

/// The presentation of one front end.
#[derive(Debug)]
pub struct Presentation<Observing, Managing> {
    observing: Observing,
    managing: Managing,
    viewpoint: Viewpoint,
}

impl<Observing, Managing> Presentation<Observing, Managing> {
    pub fn new(observing: Observing, managing: Managing) -> Self {
        Self {
            observing,
            managing,
            viewpoint: Viewpoint::default(),
        }
    }
}

impl<Observing, Managing> Presentation<Observing, Managing>
where
    Observing: ForObservingUniverses,
    Managing: ForManagingSessions,
{
    /// The request that the session asks of the roles, with the refusal of the roles as feedback.
    fn manage(&self, request: managing::Request) -> View {
        let feedback = self
            .managing
            .manage(request)
            .err()
            .map(|refusal| written_refusal(refusal).to_owned());
        self.view(feedback)
    }

    fn view(&self, feedback: Option<String>) -> View {
        let lines = match self.observing.observe() {
            Ok(observation) => vec![
                format!(
                    "date: {}",
                    written_date(observation.date, observation.unit_nanoseconds)
                ),
                format!("revision: {}", observation.revision.number),
                if observation.paused {
                    "paused".to_owned()
                } else {
                    format!(
                        "pace: {}",
                        written_pace(observation.pace_nanoseconds_per_second)
                    )
                },
            ]
            .into_iter()
            .chain(written_distances(&observation.bodies))
            .collect(),
            Err(observing::Refusal::NoSession) => vec![NO_SESSION.to_owned()],
            Err(observing::Refusal::Unanswered) => {
                vec!["the universe did not answer for its last revision".to_owned()]
            }
        };
        let mut lines = lines;
        lines.push(format!(
            "viewpoint: {} m east, {} m north",
            self.viewpoint.east_metres, self.viewpoint.north_metres
        ));
        View {
            lines,
            viewpoint: playing::Viewpoint {
                east_metres: self.viewpoint.east_metres,
                north_metres: self.viewpoint.north_metres,
            },
            feedback,
        }
    }
}

impl<Observing, Managing> ForPlayingSessions for Presentation<Observing, Managing>
where
    Observing: ForObservingUniverses,
    Managing: ForManagingSessions,
{
    fn play(&mut self, request: Request) -> View {
        match request {
            // A change of viewpoint reaches no role (VIEWPOINT-1).
            Request::Pan(direction) => {
                self.viewpoint = self.viewpoint.panned(match direction {
                    playing::Direction::Left => Direction::Left,
                    playing::Direction::Right => Direction::Right,
                    playing::Direction::Up => Direction::Up,
                    playing::Direction::Down => Direction::Down,
                });
                self.view(None)
            }
            Request::Look => self.view(None),
            Request::StartEmptyUniverse => self.manage(managing::Request::StartEmptyUniverse),
            Request::StartTwoBodyEccentric => {
                let recipe = two_body_eccentric();
                self.manage(managing::Request::StartTwoBody {
                    primary: recipe.primary,
                    secondary: recipe.secondary,
                    semi_major_axis_metres: recipe.semi_major_axis_metres,
                    eccentricity_millionths: recipe.eccentricity_millionths,
                    seed: recipe.seed,
                })
            }
            Request::Pause => self.manage(managing::Request::Pause),
            Request::Resume => self.manage(managing::Request::Resume),
            // The roles hold whether the session is paused; with no session, they refuse the
            // pause.
            Request::TogglePause => self.manage(match self.observing.observe() {
                Ok(observation) if observation.paused => managing::Request::Resume,
                Ok(_) | Err(observing::Refusal::NoSession | observing::Refusal::Unanswered) => {
                    managing::Request::Pause
                }
            }),
            Request::SetPace { seconds_per_second } => {
                match seconds_per_second.checked_mul(NANOSECONDS_PER_SECOND) {
                    Some(nanoseconds_per_second) => self.manage(managing::Request::SetPace {
                        nanoseconds_per_second,
                    }),
                    None => self.view(Some(format!(
                        "a pace of {seconds_per_second} seconds per second is beyond what a pace can hold"
                    ))),
                }
            }
        }
    }
}
