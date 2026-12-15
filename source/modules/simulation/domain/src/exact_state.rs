//! An exact state: the leaf edge of a frame and its bodies, each with its identity, its exact
//! position, its velocity and its mass parameter. A universe starts from one with
//! `crate::Universe::start_from_exact_state`.
//!
//! It is the side of the domain of the start from a checkpoint that
//! documentation/reference/architecture/ports.md plans: `for-evolving-universes` starts "a
//! universe from a recipe or from a checkpoint", and `for-inspecting-universes` answers "a request
//! for a checkpoint". An exact position enters as the simulation gives it out, bit for bit, with
//! no rounding on the way in (POSITION-3). Until the port offers checkpoints, only the tests of
//! the application start from an exact state.

use crate::bodies::{Bodies, BodiesError, Body};
use crate::reference_frame::{FrameError, Position, ReferenceFrame};
use crate::root_frame_after;
use shared_kernel::{ExactPosition, MassParameter, PersistentIdentifier};

/// One body of an exact state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExactBody {
    pub identifier: PersistentIdentifier,
    /// In the root frame of the universe, whose leaf edge is that of the state.
    pub position: ExactPosition,
    /// In metres per second, along the axes of the frame.
    pub velocity: [f64; 3],
    pub mass_parameter: MassParameter,
}

/// The bodies of a universe in one frame, exactly, with the seed of its draws (ROUNDING-2).
#[derive(Clone, Debug, PartialEq)]
pub struct ExactState {
    /// The edge of a leaf cell of the frame is 2^`leaf_edge_exponent` m.
    pub leaf_edge_exponent: i32,
    pub bodies: Vec<ExactBody>,
    pub seed: u64,
}

/// Why a universe does not start from an exact state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactStateError {
    /// A leaf edge that no frame takes: beyond or below the normal range of binary64.
    Frame(FrameError),
    /// What the columns of bodies refuse, as `Bodies::new` checks it: a leaf edge beyond the
    /// 2²⁴ m of CELL-3, two bodies of one identifier, or a velocity that is not finite.
    Bodies(BodiesError),
    /// A body that holds the largest identifier, `u64::MAX`, which leaves no identifier above
    /// those of the bodies for the root frame (IDENTITY-1).
    NoIdentifierLeftForTheRootFrame,
    /// A body whose exact position names another frame than the root frame of the universe, the
    /// least identifier above those of the bodies, or another leaf edge than that of the state.
    PositionInAnotherFrame(PersistentIdentifier),
    /// Two bodies at one position: their separation is zero, so their pull and their dynamical
    /// time, from which the step follows, are singular.
    TwoBodiesAtOnePosition(PersistentIdentifier, PersistentIdentifier),
    /// No pair of bodies whose mass parameters add above zero: no dynamical time, so no step.
    NoPairPulls,
    /// A step, `STEP_ACCURACY` times the shortest dynamical time at the start, below one unit of
    /// the date, which could then not mark each step (STEP-1).
    StepBelowTheUnit,
}

impl ExactState {
    /// The identifier of the root frame of the state, and the columns of its bodies in that
    /// frame, once every check holds.
    pub(crate) fn bodies(&self) -> Result<(PersistentIdentifier, Bodies), ExactStateError> {
        let frame = ReferenceFrame::new(self.leaf_edge_exponent).map_err(ExactStateError::Frame)?;
        let identifiers: Vec<PersistentIdentifier> =
            self.bodies.iter().map(|body| body.identifier).collect();
        let root = root_frame_after(&identifiers)
            .ok_or(ExactStateError::NoIdentifierLeftForTheRootFrame)?;
        let mut placed = Vec::with_capacity(self.bodies.len());
        for body in &self.bodies {
            if body.position.frame() != root
                || body.position.leaf_edge_exponent() != self.leaf_edge_exponent
            {
                return Err(ExactStateError::PositionInAnotherFrame(body.identifier));
            }
            placed.push(Body {
                identifier: body.identifier,
                position: Position::from_exact(body.position),
                velocity: body.velocity,
                mass_parameter: body.mass_parameter,
            });
        }
        let bodies = Bodies::new(frame, placed).map_err(ExactStateError::Bodies)?;
        // Sorted by their bits, two bodies at one position stand side by side. An exact position
        // holds no −0, so equal positions have equal bits.
        let mut places: Vec<(u64, [u32; 3], PersistentIdentifier)> = bodies
            .positions()
            .iter()
            .zip(bodies.identifiers())
            .map(|(position, identifier)| {
                (
                    position.key().code(),
                    position.offset().map(f32::to_bits),
                    *identifier,
                )
            })
            .collect();
        places.sort_unstable();
        if let Some(pair) = places
            .windows(2)
            .find(|pair| (pair[0].0, pair[0].1) == (pair[1].0, pair[1].1))
        {
            return Err(ExactStateError::TwoBodiesAtOnePosition(
                pair[0].2, pair[1].2,
            ));
        }
        let mass_parameters = bodies.mass_parameters();
        let pulls = (0..mass_parameters.len()).any(|one| {
            (one + 1..mass_parameters.len()).any(|other| {
                f64::from(mass_parameters[one].cubic_metres_per_square_second())
                    + f64::from(mass_parameters[other].cubic_metres_per_square_second())
                    > 0.0
            })
        });
        if !pulls {
            return Err(ExactStateError::NoPairPulls);
        }
        Ok((root, bodies))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{SEED, solar_mass_parameters};
    use crate::two_body::ASTRONOMICAL_UNIT;
    use crate::{Recipe, Universe};
    use shared_kernel::Date;

    /// The exact state of `universe`, as a checkpoint would carry it.
    fn exact_state_of(universe: &Universe) -> ExactState {
        let bodies = universe.bodies().unwrap();
        let leaf_edge_exponent = bodies.frame().leaf_edge_exponent();
        ExactState {
            leaf_edge_exponent,
            bodies: (0..bodies.len())
                .filter_map(|index| bodies.body(index))
                .map(|body| ExactBody {
                    identifier: body.identifier,
                    position: body
                        .position
                        .exact(universe.root_frame(), leaf_edge_exponent),
                    velocity: body.velocity,
                    mass_parameter: body.mass_parameter,
                })
                .collect(),
            seed: SEED,
        }
    }

    /// A universe started from the exact state of `sun-earth` at its start, with its seed, is
    /// that universe: equal at the start, and equal after a day, every bit of its integrator, its
    /// draws and its trail included. Nothing rounds on the way in.
    #[test]
    fn a_universe_started_from_the_exact_state_of_another_is_that_universe() {
        let [sun, earth] = solar_mass_parameters();
        let mut original = Universe::start(Recipe::TwoBody {
            primary: sun,
            secondary: earth,
            semi_major_axis: ASTRONOMICAL_UNIT,
            eccentricity: 0.0,
            seed: SEED,
        })
        .unwrap();
        let mut restarted = Universe::start_from_exact_state(&exact_state_of(&original)).unwrap();
        assert_eq!(restarted, original);
        original.advance_towards(Date { units: 86_400 }).unwrap();
        restarted.advance_towards(Date { units: 86_400 }).unwrap();
        assert_eq!(restarted, original);
    }

    /// A body of identifier `number` in the frame 3, of leaf edge 2^`leaf_edge_exponent` m, at
    /// the cell code `cell_code` and the offset ½ on each axis, at rest.
    fn body(
        number: u64,
        leaf_edge_exponent: i32,
        cell_code: u64,
        cubic_metres_per_square_second: f32,
    ) -> ExactBody {
        ExactBody {
            identifier: PersistentIdentifier { number },
            position: ExactPosition::new(
                PersistentIdentifier { number: 3 },
                leaf_edge_exponent,
                cell_code,
                [0.5_f32.to_bits(); 3],
            )
            .unwrap(),
            velocity: [0.0; 3],
            mass_parameter: MassParameter::new(cubic_metres_per_square_second)
                .unwrap_or(MassParameter::ZERO),
        }
    }

    /// Each refusal of an exact state, named after what it refuses: a leaf edge that no frame
    /// takes; one beyond CELL-3; two bodies of one identifier; a velocity of NaN, +∞ or −∞; a
    /// body of identifier `u64::MAX`, alone or with a body 0, which the root frame would meet if
    /// its identifier wrapped; a position in the frame 3 when the root frame is 4, after a body
    /// 3, or at another leaf edge; two bodies at one position; no pair that pulls, with two
    /// massless bodies or one body, 2; and two bodies of the mass parameter of the Sun 1 m apart,
    /// whose step, about 10⁻¹³ s, falls below the second.
    ///
    /// Two states start, in their root frame 3: a pair of 1 m³ s⁻² each, 2¹⁰ cells apart; and
    /// the same pair in one leaf cell, at the offsets ½ and ¼, as a planet and a close moon.
    #[test]
    fn a_universe_refuses_an_exact_state_by_what_it_cannot_hold() {
        let state = |leaf_edge_exponent: i32, bodies: Vec<ExactBody>| ExactState {
            leaf_edge_exponent,
            bodies,
            seed: SEED,
        };
        let pair = |leaf_edge_exponent: i32| {
            vec![
                body(1, leaf_edge_exponent, 0, 1.0),
                body(2, leaf_edge_exponent, 1 << 30, 1.0),
            ]
        };
        let identifier = |number: u64| PersistentIdentifier { number };
        let moving = |velocity: [f64; 3]| ExactBody {
            velocity,
            ..body(2, 20, 1, 1.0)
        };
        let numbered = |number: u64| ExactBody {
            identifier: identifier(number),
            ..body(1, 20, 0, 1.0)
        };
        let refused = [
            (
                state(20, vec![body(1, 20, 0, 1.0), moving([f64::NAN, 0.0, 0.0])]),
                ExactStateError::Bodies(BodiesError::VelocityNotFinite(identifier(2))),
            ),
            (
                state(
                    20,
                    vec![body(1, 20, 0, 1.0), moving([0.0, f64::INFINITY, 0.0])],
                ),
                ExactStateError::Bodies(BodiesError::VelocityNotFinite(identifier(2))),
            ),
            (
                state(
                    20,
                    vec![body(1, 20, 0, 1.0), moving([0.0, 0.0, f64::NEG_INFINITY])],
                ),
                ExactStateError::Bodies(BodiesError::VelocityNotFinite(identifier(2))),
            ),
            (
                state(20, vec![numbered(u64::MAX)]),
                ExactStateError::NoIdentifierLeftForTheRootFrame,
            ),
            (
                state(
                    20,
                    vec![
                        numbered(0),
                        ExactBody {
                            position: body(2, 20, 1, 1.0).position,
                            ..numbered(u64::MAX)
                        },
                    ],
                ),
                ExactStateError::NoIdentifierLeftForTheRootFrame,
            ),
            (
                state(2_000, pair(2_000)),
                ExactStateError::Frame(FrameError::EdgeTooLarge),
            ),
            (
                state(-1_100, pair(-1_100)),
                ExactStateError::Frame(FrameError::EdgeTooSmall),
            ),
            (
                state(25, pair(25)),
                ExactStateError::Bodies(BodiesError::LeafEdgeBeyondTolerance),
            ),
            (
                state(
                    20,
                    vec![
                        body(1, 20, 0, 1.0),
                        body(1, 20, 1, 1.0),
                        body(2, 20, 2, 1.0),
                    ],
                ),
                ExactStateError::Bodies(BodiesError::DuplicateIdentifier(identifier(1))),
            ),
            (
                state(20, vec![body(1, 20, 0, 1.0), body(2, 19, 1, 1.0)]),
                ExactStateError::PositionInAnotherFrame(identifier(2)),
            ),
            (
                state(
                    20,
                    vec![
                        body(1, 20, 7, 1.0),
                        body(2, 20, 1, 1.0),
                        body(3, 20, 7, 0.0),
                    ],
                ),
                ExactStateError::PositionInAnotherFrame(identifier(1)),
            ),
            (
                state(20, vec![body(2, 20, 7, 1.0), body(1, 20, 7, 1.0)]),
                ExactStateError::TwoBodiesAtOnePosition(identifier(1), identifier(2)),
            ),
            (
                state(20, vec![body(1, 20, 0, 0.0), body(2, 20, 1, 0.0)]),
                ExactStateError::NoPairPulls,
            ),
            (
                state(20, vec![body(2, 20, 0, 1.0)]),
                ExactStateError::NoPairPulls,
            ),
            (
                state(
                    0,
                    vec![body(1, 0, 0, 1.327_124_4e20), body(2, 0, 1, 1.327_124_4e20)],
                ),
                ExactStateError::StepBelowTheUnit,
            ),
        ];
        for (exact, refusal) in refused {
            assert_eq!(
                Universe::start_from_exact_state(&exact),
                Err(refusal),
                "{exact:?}"
            );
        }
        let moon = ExactBody {
            position: ExactPosition::new(identifier(3), 20, 7, [0.25_f32.to_bits(); 3]).unwrap(),
            ..body(2, 20, 7, 1.0)
        };
        for accepted in [pair(20), vec![body(1, 20, 7, 1.0), moon]] {
            let universe = Universe::start_from_exact_state(&state(20, accepted)).unwrap();
            assert_eq!(universe.root_frame(), identifier(3));
        }
    }
}
