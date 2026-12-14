//! The presentation: turns the situation of the player into a view, and the requests of the
//! player into requests to the roles. It holds no rule about what a role allows
//! (PRESENTATION-1): it shows what the roles answer.

use presentation_domain::{Direction, Viewpoint, written_date, written_pace};
use presentation_driven_port_for_managing_sessions::{self as managing, ForManagingSessions};
use presentation_driven_port_for_observing_universes::{self as observing, ForObservingUniverses};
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
    }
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
            ],
            Err(observing::Refusal::NoSession) => vec![NO_SESSION.to_owned()],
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
            Request::Pause => self.manage(managing::Request::Pause),
            Request::Resume => self.manage(managing::Request::Resume),
            // The roles hold whether the session is paused; with no session, they refuse the
            // pause.
            Request::TogglePause => self.manage(match self.observing.observe() {
                Ok(observation) if observation.paused => managing::Request::Resume,
                Ok(_) | Err(observing::Refusal::NoSession) => managing::Request::Pause,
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
