//! The bodies of a reference frame, in columns: ADR 0030, ADR 0031 and ROUNDING-1.
//!
//! Each column holds one attribute of every body: the key of its cell and its offsets, its
//! velocity in binary64 and its mass parameter in binary32 (ADR 0038), the 48 bytes of a body
//! that ADR 0030 counts, with its persistent identifier, 8 bytes more, in a column of its own.
//! The columns follow the sequence of the cell keys, and of the identifiers within one cell: a
//! total order, so the same bodies give the same columns whatever the sequence in which they came
//! (ADR 0028), and bodies near in space lie near in memory. The store stays private to its
//! module (ADR 0023).
//!
//! The integrator advances the columns by kicks, which change the velocities in binary64, and
//! drifts, which move the positions with stochastic rounding (ROUNDING-1, ROUNDING-2), under the
//! accelerations of the kernel of gravity (`crate::gravity`).

use crate::gravity::{binary32_kernel_accelerations, correct_momentum, kernel_accelerations};
use crate::random::Update;
use crate::reference_frame::{CellKey, FrameError, Position, ReferenceFrame};
use crate::rounding::round_stochastically;
use shared_kernel::{MassParameter, PersistentIdentifier};

/// One body, as it enters the columns or leaves them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub identifier: PersistentIdentifier,
    pub position: Position,
    /// In metres per second, along the axes of the frame.
    pub velocity: [f64; 3],
    /// The mass parameter G m (ADR 0038, GRAVITY-3).
    pub mass_parameter: MassParameter,
}

/// The exponent of the largest leaf edge of a frame that holds bodies, 2²⁴ m: the step of a
/// binary32 offset, 2⁻²⁴ of the edge, is then the 1 m of TOLERANCE-POSITION (CELL-3). It is a
/// maximum, not a target.
pub const LARGEST_LEAF_EDGE_EXPONENT: i32 = 24;

/// Why the columns refuse their bodies or a drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodiesError {
    /// A frame whose leaf edge is above 2²⁴ m, which would not hold its bodies to
    /// TOLERANCE-POSITION (CELL-3).
    LeafEdgeBeyondTolerance,
    /// Two bodies with one identifier, which would leave their sequence undecided.
    DuplicateIdentifier(PersistentIdentifier),
    /// A body whose velocity has a component that is not a finite number: its first drift would
    /// carry it to no position.
    VelocityNotFinite(PersistentIdentifier),
    /// A body that the drift would take out of the frame; no body moved.
    LeavesTheFrame(PersistentIdentifier),
}

/// The bodies of one frame, in columns sorted by cell key, then by identifier.
#[derive(Clone, Debug, PartialEq)]
pub struct Bodies {
    frame: ReferenceFrame,
    identifiers: Vec<PersistentIdentifier>,
    keys: Vec<CellKey>,
    offsets: Vec<[f32; 3]>,
    velocities: Vec<[f64; 3]>,
    mass_parameters: Vec<MassParameter>,
}

impl Bodies {
    /// The columns of `bodies` in `frame`, in any input sequence. The frame holds bodies, so its
    /// leaf edge must stay within CELL-3; `frame` is private and no method changes its edge, so
    /// the columns keep this guarantee from their construction. They hold any mass parameter:
    /// only the kernel in binary32 needs it within the normal binary32 numbers in the units of
    /// the frame, and refuses it otherwise (`crate::gravity`).
    pub fn new(
        frame: ReferenceFrame,
        bodies: impl IntoIterator<Item = Body>,
    ) -> Result<Self, BodiesError> {
        if frame.leaf_edge_exponent() > LARGEST_LEAF_EDGE_EXPONENT {
            return Err(BodiesError::LeafEdgeBeyondTolerance);
        }
        let mut bodies: Vec<Body> = bodies.into_iter().collect();
        let mut identifiers: Vec<_> = bodies.iter().map(|body| body.identifier).collect();
        identifiers.sort_unstable();
        if let Some(pair) = identifiers.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(BodiesError::DuplicateIdentifier(pair[0]));
        }
        if let Some(body) = bodies
            .iter()
            .find(|body| !body.velocity.iter().all(|component| component.is_finite()))
        {
            return Err(BodiesError::VelocityNotFinite(body.identifier));
        }
        // With unique identifiers the order is total, so an unstable sort gives one sequence.
        bodies.sort_unstable_by_key(|body| (body.position.key(), body.identifier));
        Ok(Self {
            frame,
            identifiers: bodies.iter().map(|body| body.identifier).collect(),
            keys: bodies.iter().map(|body| body.position.key()).collect(),
            offsets: bodies.iter().map(|body| body.position.offset()).collect(),
            velocities: bodies.iter().map(|body| body.velocity).collect(),
            mass_parameters: bodies.iter().map(|body| body.mass_parameter).collect(),
        })
    }

    pub const fn frame(&self) -> ReferenceFrame {
        self.frame
    }

    pub const fn len(&self) -> usize {
        self.identifiers.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.identifiers.is_empty()
    }

    pub fn identifiers(&self) -> &[PersistentIdentifier] {
        &self.identifiers
    }

    pub fn keys(&self) -> &[CellKey] {
        &self.keys
    }

    pub fn offsets(&self) -> &[[f32; 3]] {
        &self.offsets
    }

    pub fn velocities(&self) -> &[[f64; 3]] {
        &self.velocities
    }

    pub fn mass_parameters(&self) -> &[MassParameter] {
        &self.mass_parameters
    }

    /// The body at `index` in the columns.
    pub fn body(&self, index: usize) -> Option<Body> {
        Some(Body {
            identifier: *self.identifiers.get(index)?,
            position: self.position(index),
            velocity: self.velocities[index],
            mass_parameter: self.mass_parameters[index],
        })
    }

    /// The position of every body, in the sequence of the columns.
    pub fn positions(&self) -> Vec<Position> {
        (0..self.len()).map(|index| self.position(index)).collect()
    }

    /// The acceleration of every body in m s⁻², in the sequence of the columns: the kernel of
    /// gravity, each pair in binary64 from the separations of the keys, then the correction of
    /// momentum (`crate::gravity`). A drift sorts the columns again, so accelerations follow the
    /// sequence of the drift after which they were computed.
    pub fn accelerations(&self) -> Vec<[f64; 3]> {
        self.accelerations_with(ReferenceFrame::separation)
    }

    /// The accelerations with the separation `separation`, which a test replaces with a path
    /// through absolute coordinates.
    pub(crate) fn accelerations_with(
        &self,
        separation: impl Fn(&ReferenceFrame, Position, Position) -> [f64; 3],
    ) -> Vec<[f64; 3]> {
        let mass_parameters: Vec<f64> = self
            .mass_parameters
            .iter()
            .map(|each| f64::from(each.cubic_metres_per_square_second()))
            .collect();
        let mut accelerations =
            kernel_accelerations(&self.frame, &self.positions(), &mass_parameters, separation);
        correct_momentum(&mut accelerations, &self.mass_parameters);
        accelerations
    }

    /// The accelerations from the kernel in binary32 (`crate::gravity`), then the correction of
    /// momentum, or the identifier of the first body whose mass parameter the units of the frame
    /// would take out of the normal binary32 numbers, which the kernel refuses.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the frames of a galaxy, which come later, evaluate in binary32"
        )
    )]
    pub(crate) fn binary32_accelerations(&self) -> Result<Vec<[f64; 3]>, PersistentIdentifier> {
        let mut accelerations = binary32_kernel_accelerations(
            &self.frame,
            &self.positions(),
            &self.mass_parameters,
            ReferenceFrame::separation,
        )
        .map_err(|beyond| self.identifiers[beyond.0])?;
        correct_momentum(&mut accelerations, &self.mass_parameters);
        Ok(accelerations)
    }

    /// Adds `accelerations` times `seconds` to the velocities, in binary64 (ROUNDING-1): one
    /// acceleration per body, in the sequence of the columns, as `accelerations` gives them.
    ///
    /// # Panics
    ///
    /// If `accelerations` does not hold one acceleration per body.
    pub fn kick(&mut self, accelerations: &[[f64; 3]], seconds: f64) {
        assert_eq!(accelerations.len(), self.len(), "one acceleration per body");
        for (velocity, acceleration) in self.velocities.iter_mut().zip(accelerations) {
            for (speed, component) in velocity.iter_mut().zip(acceleration) {
                *speed += component * seconds;
            }
        }
    }

    /// Moves every body by its velocity over `seconds`, its offsets rounded stochastically with
    /// the draws of `update` for its identifier (ROUNDING-2), then sorts the columns again. A body
    /// that would leave the frame refuses the whole drift, and no body moves.
    pub fn drift(&mut self, seconds: f64, update: Update) -> Result<(), BodiesError> {
        self.drift_with(seconds, update, round_stochastically)
    }

    /// The drift with the rounding `round`, which a test replaces by rounding to nearest.
    fn drift_with(
        &mut self,
        seconds: f64,
        update: Update,
        round: impl Fn(f64, u32) -> f32 + Copy,
    ) -> Result<(), BodiesError> {
        // The edge is a power of two, so dividing by it adds no rounding.
        let per_edge = 1.0 / self.frame.leaf_edge();
        let moved = (0..self.len())
            .map(|index| {
                let identifier = self.identifiers[index];
                let [x, y, z, _spare] = update.draw(identifier);
                let displacement = self.velocities[index].map(|speed| speed * seconds * per_edge);
                self.position(index)
                    .drifted_with(displacement, [x, y, z], round)
                    .map_err(|_leaves: FrameError| BodiesError::LeavesTheFrame(identifier))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (index, position) in moved.into_iter().enumerate() {
            self.keys[index] = position.key();
            self.offsets[index] = position.offset();
        }
        self.sort();
        Ok(())
    }

    fn position(&self, index: usize) -> Position {
        // The columns hold only the positions that `Position::new` or a drift accepted.
        Position::new(self.keys[index], self.offsets[index])
            .unwrap_or_else(|_| unreachable!("an offset in the columns left its cell"))
    }

    /// Sorts the columns by cell key, then by identifier, if a drift left them out of sequence.
    fn sort(&mut self) {
        let order = |index: usize| (self.keys[index], self.identifiers[index]);
        if (1..self.len()).all(|index| order(index - 1) < order(index)) {
            return;
        }
        let mut permutation: Vec<usize> = (0..self.len()).collect();
        permutation.sort_unstable_by_key(|index| order(*index));
        self.identifiers = permutation.iter().map(|i| self.identifiers[*i]).collect();
        self.keys = permutation.iter().map(|i| self.keys[*i]).collect();
        self.offsets = permutation.iter().map(|i| self.offsets[*i]).collect();
        self.velocities = permutation.iter().map(|i| self.velocities[*i]).collect();
        self.mass_parameters = permutation
            .iter()
            .map(|i| self.mass_parameters[*i])
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::{Purpose, philox_4x32_10};
    use crate::reference_frame::ORIGIN_INDEX;
    use shared_kernel::Date;

    const SEED: u64 = 0x5EED;

    fn update(date: i64) -> Update {
        Update {
            seed: SEED,
            purpose: Purpose::OffsetAfterDrift,
            draw_index: 0,
            date: Date { units: date },
        }
    }

    fn body(number: u64, indices: [u32; 3], offset: [f32; 3], velocity: [f64; 3]) -> Body {
        Body {
            identifier: PersistentIdentifier { number },
            position: Position::new(CellKey::from_indices(indices).unwrap(), offset).unwrap(),
            velocity,
            mass_parameter: MassParameter::new(1.0).unwrap(),
        }
    }

    /// A cloud of bodies around the origin of a frame of edge 1 m, with velocities of a few
    /// edges per second in every direction, from the words of Philox.
    fn cloud(count: u64) -> Vec<Body> {
        (0..count)
            .map(|number| {
                let words = philox_4x32_10([number as u32, 0, 0, 0], [7, 11]);
                let unit = |word: u32| f64::from(word) / f64::from(u32::MAX);
                body(
                    number * 7_919,
                    [0, 1, 2].map(|axis| ORIGIN_INDEX - 4 + (words[axis] & 7)),
                    [0, 1, 2].map(|axis| (unit(words[axis]) * 0.999) as f32),
                    [0, 1, 2].map(|axis| 3.0 * unit(words[(axis + 1) % 4]) - 1.5),
                )
            })
            .collect()
    }

    /// The bits of one body in the columns: identifier, key, offsets, velocity and mass parameter.
    type BodyBits = (u64, u64, [u32; 3], [u64; 3], u32);

    fn column_bits(bodies: &Bodies) -> Vec<BodyBits> {
        (0..bodies.len())
            .map(|index| {
                let body = bodies.body(index).unwrap();
                (
                    body.identifier.number,
                    body.position.key().code(),
                    body.position.offset().map(f32::to_bits),
                    body.velocity.map(f64::to_bits),
                    body.mass_parameter
                        .cubic_metres_per_square_second()
                        .to_bits(),
                )
            })
            .collect()
    }

    fn in_sequence(bodies: &Bodies) -> bool {
        bodies
            .keys()
            .iter()
            .zip(bodies.identifiers())
            .is_sorted_by(|one, other| one < other)
    }

    /// CRITERION-ARCHITECTURE-18, the columns: after each drift that takes bodies across cells,
    /// the columns follow the sequence of their cell keys, and of their identifiers in one cell.
    #[test]
    fn criterion_architecture_18_after_drifts_across_cells_the_columns_follow_the_cell_keys() {
        let frame = ReferenceFrame::new(0).unwrap();
        let mut bodies = Bodies::new(frame, cloud(200)).unwrap();
        assert!(in_sequence(&bodies));
        let mut reordered = 0;
        for date in 1..=20 {
            let before = bodies.identifiers().to_vec();
            bodies.drift(0.5, update(date)).unwrap();
            assert!(in_sequence(&bodies), "out of sequence at the date {date}");
            reordered += usize::from(bodies.identifiers() != before);
        }
        // The drifts did reorder the columns: the test is not vacuous.
        assert!(reordered > 10, "{reordered} drifts reordered the columns");
    }

    /// The same bodies, given in three sequences, give the same bits in every column after the
    /// same drifts (ADR 0028).
    #[test]
    fn the_columns_do_not_depend_on_the_sequence_of_the_bodies() {
        let frame = ReferenceFrame::new(0).unwrap();
        let given = cloud(100);
        let mut reversed = given.clone();
        reversed.reverse();
        let mut interleaved: Vec<Body> = given.iter().step_by(2).copied().collect();
        interleaved.extend(given.iter().skip(1).step_by(2).rev());
        let runs = [given, reversed, interleaved].map(|bodies| {
            let mut bodies = Bodies::new(frame, bodies).unwrap();
            for date in 1..=10 {
                bodies.drift(0.3, update(date)).unwrap();
            }
            column_bits(&bodies)
        });
        assert_eq!(runs[0], runs[1]);
        assert_eq!(runs[0], runs[2]);
    }

    /// Bodies in one cell, given in the reverse sequence of their identifiers, enter the columns
    /// in the sequence of their identifiers, before any drift sorts them again.
    #[test]
    fn the_columns_order_the_bodies_of_one_cell_by_identifier() {
        let frame = ReferenceFrame::new(0).unwrap();
        let reversed = (0..16)
            .rev()
            .map(|number| body(number, [ORIGIN_INDEX; 3], [0.5; 3], [0.0; 3]));
        let bodies = Bodies::new(frame, reversed).unwrap();
        let numbers: Vec<u64> = bodies.identifiers().iter().map(|id| id.number).collect();
        assert_eq!(numbers, (0..16).collect::<Vec<_>>());
    }

    /// A body draws from its identifier, not from its place in the columns: alone, or among
    /// bodies that move it along the columns, it reaches the same bits (ROUNDING-2, ADR 0028).
    #[test]
    fn a_body_draws_the_same_whatever_its_place_in_the_columns() {
        let frame = ReferenceFrame::new(0).unwrap();
        // A speed far below the gap of its offset, so that every drift rounds stochastically.
        let watched = body(1_000_003, [ORIGIN_INDEX; 3], [0.5; 3], [1e-9, -1e-9, 1e-9]);
        let bits_after_drifts = |others: Vec<Body>| {
            let mut bodies = Bodies::new(frame, others.into_iter().chain([watched])).unwrap();
            let index = |bodies: &Bodies| {
                bodies
                    .identifiers()
                    .iter()
                    .position(|id| *id == watched.identifier)
                    .unwrap()
            };
            let place = index(&bodies);
            for date in 1..=200 {
                bodies.drift(1.0, update(date)).unwrap();
            }
            let body = bodies.body(index(&bodies)).unwrap();
            (
                place,
                body.position.key().code(),
                body.position.offset().map(f32::to_bits),
            )
        };
        let (alone, key_alone, offset_alone) = bits_after_drifts(Vec::new());
        let (crowded, key_crowded, offset_crowded) = bits_after_drifts(cloud(100));
        // The crowd did move the body along the columns: the test is not vacuous.
        assert_ne!(alone, crowded);
        assert_eq!((key_alone, offset_alone), (key_crowded, offset_crowded));
    }

    /// Two bodies in one cell, at one offset and one velocity, draw from their own identifiers:
    /// their roundings part.
    #[test]
    fn two_bodies_in_one_cell_draw_independently() {
        let frame = ReferenceFrame::new(0).unwrap();
        let velocity = [1e-9, 1e-9, 1e-9];
        let twins = [3, 4].map(|number| body(number, [ORIGIN_INDEX; 3], [0.5; 3], velocity));
        let mut bodies = Bodies::new(frame, twins).unwrap();
        for date in 1..=1_000 {
            bodies.drift(1.0, update(date)).unwrap();
        }
        let [one, other] = [0, 1].map(|index| bodies.offsets()[index]);
        println!("{one:?} against {other:?}");
        assert_ne!(one.map(f32::to_bits), other.map(f32::to_bits));
        assert_ne!(
            update(1).draw(twins[0].identifier),
            update(1).draw(twins[1].identifier)
        );
    }

    /// CELL-3: the columns hold bodies, so they refuse a frame of leaf edge 2²⁵ m and accept 2²⁴ m.
    #[test]
    fn the_columns_refuse_a_frame_whose_leaf_edge_is_beyond_tolerance() {
        let beyond = ReferenceFrame::new(LARGEST_LEAF_EDGE_EXPONENT + 1).unwrap();
        assert_eq!(
            Bodies::new(beyond, []),
            Err(BodiesError::LeafEdgeBeyondTolerance)
        );
        let largest = ReferenceFrame::new(LARGEST_LEAF_EDGE_EXPONENT).unwrap();
        assert_eq!(largest.leaf_edge().to_bits(), 16_777_216.0_f64.to_bits());
        assert!(Bodies::new(largest, []).is_ok());
    }

    #[test]
    fn the_columns_refuse_two_bodies_with_one_identifier() {
        let frame = ReferenceFrame::new(0).unwrap();
        let twins = [[1, 1, 1], [2, 2, 2]].map(|indices| body(5, indices, [0.5; 3], [0.0; 3]));
        assert_eq!(
            Bodies::new(frame, twins),
            Err(BodiesError::DuplicateIdentifier(PersistentIdentifier {
                number: 5
            }))
        );
    }

    /// A velocity with a component that is not finite, NaN, +∞ or −∞, on any axis, is refused,
    /// naming its body; the largest finite component is accepted.
    #[test]
    fn the_columns_refuse_a_velocity_that_is_not_finite() {
        let frame = ReferenceFrame::new(0).unwrap();
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for axis in 0..3 {
                let mut velocity = [0.0; 3];
                velocity[axis] = value;
                let bodies = [
                    body(1, [1, 1, 1], [0.5; 3], [0.0; 3]),
                    body(2, [2, 2, 2], [0.5; 3], velocity),
                ];
                assert_eq!(
                    Bodies::new(frame, bodies),
                    Err(BodiesError::VelocityNotFinite(PersistentIdentifier {
                        number: 2
                    })),
                    "{velocity:?}"
                );
            }
        }
        assert!(Bodies::new(frame, [body(1, [1, 1, 1], [0.5; 3], [f64::MAX; 3])]).is_ok());
    }

    /// A kick adds the acceleration times the duration to the velocity, in binary64, in the
    /// sequence of the columns.
    #[test]
    fn a_kick_adds_the_acceleration_times_the_duration_to_each_velocity() {
        let frame = ReferenceFrame::new(0).unwrap();
        let twins = [
            body(1, [1, 1, 1], [0.5; 3], [1.0, 2.0, 3.0]),
            body(2, [2, 2, 2], [0.5; 3], [0.0; 3]),
        ];
        let mut bodies = Bodies::new(frame, twins).unwrap();
        bodies.kick(&[[0.5, -1.0, 0.25], [1e-20, 0.0, -4.0]], 2.0);
        assert_eq!(bodies.velocities(), [[2.0, 0.0, 3.5], [2e-20, 0.0, -8.0]]);
    }

    /// A drift that would take one body out of the frame moves none.
    #[test]
    fn a_drift_out_of_the_frame_moves_no_body() {
        let frame = ReferenceFrame::new(LARGEST_LEAF_EDGE_EXPONENT).unwrap();
        let edge = frame.leaf_edge();
        let bodies = [
            body(1, [ORIGIN_INDEX; 3], [0.5; 3], [edge, 0.0, 0.0]),
            body(2, [0, 9, 9], [0.5; 3], [-edge, 0.0, 0.0]),
        ];
        let mut bodies = Bodies::new(frame, bodies).unwrap();
        let before = column_bits(&bodies);
        assert_eq!(
            bodies.drift(1.0, update(1)),
            Err(BodiesError::LeavesTheFrame(PersistentIdentifier {
                number: 2
            }))
        );
        assert_eq!(column_bits(&bodies), before);
    }

    /// The probability that the outcome lies outside the interval, declared before the run.
    const FAILURE_PROBABILITY: f64 = 1e-6;
    const ADDITIONS: u32 = 1_000_000;
    /// The addition, in edges: a velocity of 10⁻¹⁰ m/s over 1 s in a frame of edge 1 m.
    const ADDITION: f64 = 1e-10;
    /// The step of a binary32 in [0.5, 1): 2⁻²⁴.
    const GAP: f64 = 1.0 / 16_777_216.0;

    /// The bounds of the central interval of the binomial distribution of `n` trials of
    /// probability `p`, outside of which each tail holds at most `alpha` / 2: the largest `low`
    /// with P(N < low) ≤ `alpha` / 2 and the smallest `high` with P(N > high) ≤ `alpha` / 2. The
    /// probabilities follow from the recurrence P(k + 1) = P(k) (n − k)/(k + 1) p/(1 − p), in
    /// logarithms from P(0) = (1 − p)ⁿ, which binary64 cannot hold directly.
    fn binomial_interval(n: u32, p: f64, alpha: f64) -> (u32, u32) {
        let mut logarithm = f64::from(n) * (-p).ln_1p();
        let odds = (p / (1.0 - p)).ln();
        let (mut below, mut low) = (0.0, 0);
        for k in 0..n {
            let probability = logarithm.exp();
            if below + probability <= alpha / 2.0 {
                low = k + 1;
            }
            below += probability;
            if 1.0 - below <= alpha / 2.0 {
                return (low, k);
            }
            logarithm += (f64::from(n - k) / f64::from(k + 1)).ln() + odds;
        }
        (low, n)
    }

    /// The offset of one body after the additions, by `drift`, each at its own date.
    fn offset_after_additions(round: impl Fn(f64, u32) -> f32 + Copy) -> f32 {
        let frame = ReferenceFrame::new(0).unwrap();
        let start = body(1, [ORIGIN_INDEX; 3], [0.75; 3], [ADDITION, 0.0, 0.0]);
        let mut bodies = Bodies::new(frame, [start]).unwrap();
        for date in 1..=ADDITIONS {
            bodies
                .drift_with(1.0, update(i64::from(date)), round)
                .unwrap();
        }
        assert_eq!(bodies.keys()[0], start.position.key());
        bodies.offsets()[0][0]
    }

    /// CRITERION-ARCHITECTURE-22: an offset of 0.75 of its edge receives 10⁶ additions of 10⁻¹⁰
    /// of the edge through the drift. Each addition rounds up by one gap of 2⁻²⁴ with the
    /// probability p of the bits that binary32 discards from 0.75 + 10⁻¹⁰, read from those bits,
    /// so the count of the steps up follows the binomial distribution of 10⁶ trials of p, whose
    /// mean is the sum that binary64 holds, about 10⁻⁴ of the edge. Rounding to nearest, through
    /// the same drift, leaves the offset unchanged, outside the interval.
    #[test]
    fn criterion_architecture_22_small_additions_move_a_binary32_offset_within_the_binomial_interval()
     {
        let sum = 0.75 + ADDITION;
        let discarded = sum.to_bits() - 0.75_f64.to_bits();
        let p = discarded as f64 / f64::from(1_u32 << 29);
        let (low, high) = binomial_interval(ADDITIONS, p, FAILURE_PROBABILITY);
        let steps = |offset: f32| (f64::from(offset) - 0.75) / GAP;

        let stochastic = steps(offset_after_additions(round_stochastically));
        let nearest = steps(offset_after_additions(|value, _| value as f32));
        println!(
            "p = {discarded}/2^29 = {p:.6e}; mean {:.1} steps, interval [{low}, {high}] steps at \
             1 - {FAILURE_PROBABILITY:e}, so [{:.6e}, {:.6e}] edges against the exact sum \
             {:.6e}; stochastic rounding: {stochastic} steps, {:.6e} edges; rounding to nearest: \
             {nearest} steps",
            f64::from(ADDITIONS) * p,
            f64::from(low) * GAP,
            f64::from(high) * GAP,
            f64::from(ADDITIONS) * ADDITION,
            stochastic * GAP,
        );
        let within = |steps: f64| (f64::from(low)..=f64::from(high)).contains(&steps);
        assert!(within(stochastic), "{stochastic} steps");
        assert!(!within(nearest), "rounding to nearest: {nearest} steps");
    }
}
