//! Reference frames, cell keys and offsets: CELL-1 to CELL-4 and ADR 0030.
//!
//! A reference frame divides its cube into an octree of 21 levels, whose leaves are cubes of one
//! edge, a power of two metres that each frame chooses. A position is the key of a leaf cell and
//! an offset in binary32 in [0, 1) of the edge on each axis. The key interleaves the indices of
//! the cell on the three axes into a Morton code of 63 bits, x in the lowest bit of each triple:
//! the node of the octree that holds a cell at a level is a prefix of its key, and the sequence of
//! the keys is the Z-order of the octree.
//!
//! The origin of a frame lies at the lower corner of the cell of index 2²⁰ on each axis, the
//! corner that the eight octants of the root share, so the frame spans 2²⁰ edges on either side
//! of its origin. A body at the origin then straddles the first division of the octree, a cost to
//! a walk of the tree but not to precision.

use crate::rounding::round_stochastically;
use shared_kernel::{ExactPosition, PersistentIdentifier};

/// The levels of the octree of a frame: 21 bits of index on each of three axes fill 63 bits.
pub const LEVELS: u32 = 21;
/// The leaf cells along an axis of a frame.
pub const CELLS_PER_AXIS: u32 = 1 << LEVELS;
/// The index of the cell whose lower corner is the origin of the frame, on each axis.
pub const ORIGIN_INDEX: u32 = 1 << (LEVELS - 1);
/// The exponent of the largest leaf edge that a frame accepts: 1002, since the frame spans 2²¹
/// edges in all, 2²⁰ on either side of its origin, so each component of a vector between two of
/// its positions stays within 2²¹ × 2¹⁰⁰² = 2¹⁰²³ m, a finite binary64 (`f64::MAX_EXP` is
/// 1024). The 2⁴⁹ m edges of a galaxy frame, and
/// the 2²¹ edges that span it, are far inside. CELL-3 bounds the frames that hold bodies far
/// lower, and `Bodies::new` enforces it.
const LARGEST_LEAF_EDGE_EXPONENT: i32 = f64::MAX_EXP - 1 - LEVELS as i32;
/// The exponent of the smallest normal binary64, below which the edge in metres would lose bits.
const SMALLEST_LEAF_EDGE_EXPONENT: i32 = f64::MIN_EXP - 1;

/// Why a frame, a position or a move is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    /// A leaf edge above the normal range of binary64 for the 2²¹ cells of an axis.
    EdgeTooLarge,
    /// A leaf edge below the normal range of binary64.
    EdgeTooSmall,
    /// An index at or beyond the 2²¹ cells of an axis.
    IndexOutsideTheFrame,
    /// An offset outside [0, 1).
    OffsetOutsideTheCell,
    /// A drift or a translation that would leave the 2²¹ cells of an axis.
    LeavesTheFrame,
}

/// A reference frame, in which a container places its content, bodies or frames: the edge of its
/// leaf cells, and its place in the frame of its parent, if it has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceFrame {
    leaf_edge_exponent: i32,
    placement: Option<Position>,
}

impl ReferenceFrame {
    /// A frame whose leaf cells have an edge of 2^`leaf_edge_exponent` metres, placed nowhere.
    /// A frame of a galaxy, about 10²¹ m across, needs leaves of about 2⁴⁹ m: it holds its
    /// bodies through nested frames, not directly (CELL-3, which `Bodies::new` enforces).
    pub const fn new(leaf_edge_exponent: i32) -> Result<Self, FrameError> {
        if leaf_edge_exponent > LARGEST_LEAF_EDGE_EXPONENT {
            Err(FrameError::EdgeTooLarge)
        } else if leaf_edge_exponent < SMALLEST_LEAF_EDGE_EXPONENT {
            Err(FrameError::EdgeTooSmall)
        } else {
            Ok(Self {
                leaf_edge_exponent,
                placement: None,
            })
        }
    }

    /// The same frame, its origin at `position` in the frame of its parent. Moving a system by
    /// whole cells of its parent changes only this position, in integers.
    #[must_use]
    pub const fn placed_at(self, position: Position) -> Self {
        Self {
            placement: Some(position),
            ..self
        }
    }

    pub const fn placement(&self) -> Option<Position> {
        self.placement
    }

    pub const fn leaf_edge_exponent(&self) -> i32 {
        self.leaf_edge_exponent
    }

    /// The edge of a leaf cell in metres, exact.
    pub const fn leaf_edge(&self) -> f64 {
        power_of_two(self.leaf_edge_exponent)
    }

    /// The vector from `to` to `from` in edges, as the kernel of gravity reads it: from their keys
    /// first (CELL-2), see `Position::difference`. The placement of the frame does not enter, so a
    /// frame moved in its parent keeps the bits of every separation (METAMORPHIC-1, translation).
    /// The kernel receives this function with the frame, so that a test can replace it with a
    /// path through absolute coordinates, placement included, and show what that path loses.
    pub fn separation(&self, from: Position, to: Position) -> [f64; 3] {
        from.difference(to)
    }

    /// The vector from `to` to `from` in metres: the separation of the kernel, times the edge. The
    /// edge is a power of two, so the product adds no rounding while it stays a normal binary64.
    pub fn difference_in_metres(&self, from: Position, to: Position) -> [f64; 3] {
        self.separation(from, to)
            .map(|edges| edges * self.leaf_edge())
    }
}

/// 2^`exponent`, exact, for the exponent of a normal binary64, from −1022 to 1023: built from its
/// bits, since `powi` promises no particular rounding,
/// <https://doc.rust-lang.org/std/primitive.f64.html#method.powi>.
pub(crate) const fn power_of_two(exponent: i32) -> f64 {
    f64::from_bits(((exponent + 1023) as u64) << 52)
}

/// The key of a leaf cell of an octree of 21 levels: the Morton code of its indices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellKey {
    code: u64,
}

impl CellKey {
    /// The key of the cell of these indices, each below 2²¹.
    pub const fn from_indices(indices: [u32; 3]) -> Result<Self, FrameError> {
        if indices[0] >= CELLS_PER_AXIS
            || indices[1] >= CELLS_PER_AXIS
            || indices[2] >= CELLS_PER_AXIS
        {
            return Err(FrameError::IndexOutsideTheFrame);
        }
        Ok(Self {
            code: spread(indices[0]) | spread(indices[1]) << 1 | spread(indices[2]) << 2,
        })
    }

    pub const fn indices(self) -> [u32; 3] {
        [
            compact(self.code),
            compact(self.code >> 1),
            compact(self.code >> 2),
        ]
    }

    pub const fn code(self) -> u64 {
        self.code
    }

    /// The node of the octree that holds the cell at `level`, from 0, the root, to 21, the cell
    /// itself: the prefix of 3 × `level` bits of its key.
    pub const fn node(self, level: u32) -> u64 {
        self.code >> (3 * (LEVELS - level))
    }
}

/// The 21 low bits of `index`, each moved to every third bit: Baert, 2013, Morton
/// encoding/decoding through bit interleaving, the method of magic bits,
/// <https://www.forceflow.be/2013/10/07/morton-encodingdecoding-through-bit-interleaving-implementations/>.
const fn spread(index: u32) -> u64 {
    let x = index as u64 & 0x1F_FFFF;
    let x = (x | x << 32) & 0x001F_0000_0000_FFFF;
    let x = (x | x << 16) & 0x001F_0000_FF00_00FF;
    let x = (x | x << 8) & 0x100F_00F0_0F00_F00F;
    let x = (x | x << 4) & 0x10C3_0C30_C30C_30C3;
    (x | x << 2) & 0x1249_2492_4924_9249
}

/// The inverse of `spread`: every third bit of `code`, from the lowest, gathered into 21 bits.
const fn compact(code: u64) -> u32 {
    let x = code & 0x1249_2492_4924_9249;
    let x = (x ^ x >> 2) & 0x10C3_0C30_C30C_30C3;
    let x = (x ^ x >> 4) & 0x100F_00F0_0F00_F00F;
    let x = (x ^ x >> 8) & 0x001F_0000_FF00_00FF;
    let x = (x ^ x >> 16) & 0x001F_0000_0000_FFFF;
    ((x ^ x >> 32) & 0x1F_FFFF) as u32
}

/// A position in a frame: the key of its leaf cell, and its offset in the cell on each axis, in
/// units of the edge (CELL-1).
///
/// The type holds its invariant: a key of at most 63 bits and every offset in [0, 1), −0 counted
/// as 0. Its fields are private to this module, and the functions that build one check both:
/// `new` its offsets, `translated` and `drifted_with` their key through `CellKey::from_indices`,
/// which refuses an index of 2²¹ or more, and `drifted_with` its offsets, which it carries into
/// the next cell when they round to 1, and refuses when not finite; `translated` keeps an offset
/// already checked; `from_exact` takes both from an `ExactPosition`, whose constructor checks
/// them. `CellKey` keeps its code private, built only by `from_indices` and `from_exact`, so a
/// code holds 3 × 21 bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    key: CellKey,
    offset: [f32; 3],
}

impl Position {
    /// The position at `offset` in the cell of `key`, each offset in [0, 1).
    pub fn new(key: CellKey, offset: [f32; 3]) -> Result<Self, FrameError> {
        if offset.iter().all(|each| (0.0..1.0).contains(each)) {
            Ok(Self { key, offset })
        } else {
            Err(FrameError::OffsetOutsideTheCell)
        }
    }

    pub const fn key(self) -> CellKey {
        self.key
    }

    pub const fn offset(self) -> [f32; 3] {
        self.offset
    }

    /// The position in bits, as an answer of the simulation carries it: in the frame of the
    /// container `frame`, whose leaf edge is 2^`leaf_edge_exponent` m. An exact position becomes a
    /// position again only through `from_exact`, when a universe starts from an exact state that
    /// the simulation itself wrote, a checkpoint: its bits come back as they left. No position
    /// that a reader rounds for display comes back: an exact state takes exact positions only,
    /// and a rounded one never becomes exact again (POSITION-3). An offset of −0, which
    /// `Position::new` accepts as 0, leaves as +0: adding +0 turns −0 into +0 and keeps every
    /// other value, IEEE 754-2019, section 6.3.
    pub fn exact(self, frame: PersistentIdentifier, leaf_edge_exponent: i32) -> ExactPosition {
        let offset_bits = self.offset.map(|each| (each + 0.0).to_bits());
        ExactPosition::new(frame, leaf_edge_exponent, self.key.code(), offset_bits)
            .expect("the invariant of `Position`: a key of 63 bits, offsets in [0, 1)")
    }

    /// The position that `position` gives in bits, in a frame of its leaf edge: the inverse of
    /// `exact`, bit for bit. The kernel type holds the invariant of this one: a cell code of 63
    /// bits, 3 × 21, which is the code of one key, since every pattern of 21 bits is an index of
    /// an axis, and offsets whose bits are those of a binary32 in [0, 1). The caller checks that
    /// the frame and the leaf edge that it names are those of the bodies.
    pub fn from_exact(position: ExactPosition) -> Self {
        Self {
            key: CellKey {
                code: position.cell_code(),
            },
            offset: position.offset_bits().map(f32::from_bits),
        }
    }

    /// The vector from `to` to `self`, in edges of a leaf cell (CELL-2): the indices subtract in
    /// integers, exactly, the offsets in binary64, exactly too for offsets of one binade, and the
    /// two parts add in binary64: one rounding, or two for offsets of two binades. A kernel in
    /// binary32 converts this difference, never the two positions: their absolute coordinates
    /// would lose the bits that the subtraction keeps (Ishiyama, Fukushige and Makino, 2009, <https://arxiv.org/abs/0910.0121>).
    pub fn difference(self, to: Self) -> [f64; 3] {
        let (from_indices, to_indices) = (self.key.indices(), to.key.indices());
        std::array::from_fn(|axis| {
            let cells = i64::from(from_indices[axis]) - i64::from(to_indices[axis]);
            cells as f64 + (f64::from(self.offset[axis]) - f64::from(to.offset[axis]))
        })
    }

    /// The same offset, `cells` whole cells away on each axis, in integers.
    pub fn translated(self, cells: [i64; 3]) -> Result<Self, FrameError> {
        let indices = self.key.indices();
        let mut moved = [0; 3];
        for axis in 0..3 {
            moved[axis] = i64::from(indices[axis])
                .checked_add(cells[axis])
                .and_then(|index| u32::try_from(index).ok())
                .ok_or(FrameError::LeavesTheFrame)?;
        }
        Ok(Self {
            key: CellKey::from_indices(moved).map_err(|_outside| FrameError::LeavesTheFrame)?,
            offset: self.offset,
        })
    }

    /// The position after a displacement of `displacement` edges, its offsets rounded
    /// stochastically with the words `draws`, one per axis (ROUNDING-2).
    pub fn drifted(self, displacement: [f64; 3], draws: [u32; 3]) -> Result<Self, FrameError> {
        self.drifted_with(displacement, draws, round_stochastically)
    }

    /// The drift with the rounding `round` from binary64 to binary32: on each axis, the offset
    /// and the displacement add in binary64 (ROUNDING-3), the whole cells of the sum move the key
    /// in integers, and the remainder rounds into the offset (CELL-4). A remainder that rounds to
    /// 1 carries one cell more, with an offset of 0: the test is on the rounded binary32, so the
    /// offset always stays in [0, 1).
    ///
    /// The remainder of a sum at or above 0 is exact, since the fraction of a binary64 is a
    /// binary64 (Goldberg, 1991, section on the guard digit,
    /// <https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html>). Below 0 it may round
    /// in binary64, by at most 2⁻⁵³ of the edge, below the floor of the stochastic rounding.
    pub(crate) fn drifted_with(
        self,
        displacement: [f64; 3],
        draws: [u32; 3],
        round: impl Fn(f64, u32) -> f32,
    ) -> Result<Self, FrameError> {
        let indices = self.key.indices();
        let (mut moved, mut offset) = ([0; 3], [0.0; 3]);
        for axis in 0..3 {
            let sum = f64::from(self.offset[axis]) + displacement[axis];
            let whole = sum.floor();
            let mut rounded = round(sum - whole, draws[axis]);
            let mut index = f64::from(indices[axis]) + whole;
            if rounded >= 1.0 {
                index += 1.0;
                rounded = 0.0;
            }
            // A sum that is not finite fails this test too.
            if !(0.0..f64::from(CELLS_PER_AXIS)).contains(&index) {
                return Err(FrameError::LeavesTheFrame);
            }
            moved[axis] = index as u32;
            offset[axis] = rounded;
        }
        Ok(Self {
            key: CellKey::from_indices(moved)?,
            offset,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAST: u32 = CELLS_PER_AXIS - 1;

    fn position(indices: [u32; 3], offset: [f32; 3]) -> Position {
        Position::new(CellKey::from_indices(indices).unwrap(), offset).unwrap()
    }

    fn bits(position: Position) -> (u64, [u32; 3]) {
        (position.key.code, position.offset.map(f32::to_bits))
    }

    /// The Morton code, one bit at a time: bit b of the index on axis a goes to bit 3b + a.
    fn interleaved(indices: [u32; 3]) -> u64 {
        (0..LEVELS)
            .flat_map(|bit| (0..3).map(move |axis| (bit, axis)))
            .map(|(bit, axis)| u64::from(indices[axis] >> bit & 1) << (3 * bit + axis as u32))
            .sum()
    }

    #[test]
    fn a_key_is_the_morton_code_of_the_indices_and_gives_them_back() {
        for indices in [
            [0, 0, 0],
            [1, 0, 0],
            [0, 1, 0],
            [0, 0, 1],
            [LAST, LAST, LAST],
            [ORIGIN_INDEX, ORIGIN_INDEX - 1, 0x15_5555],
            [0x0A_BCDE, 0x12_3456, 0x1F_0F0F],
        ] {
            let key = CellKey::from_indices(indices).unwrap();
            assert_eq!(key.code(), interleaved(indices), "{indices:?}");
            assert_eq!(key.indices(), indices);
        }
        assert_eq!(
            CellKey::from_indices([LAST, LAST, LAST]).unwrap().code(),
            (1 << 63) - 1
        );
        assert_eq!(
            CellKey::from_indices([CELLS_PER_AXIS, 0, 0]),
            Err(FrameError::IndexOutsideTheFrame)
        );
    }

    /// The node of a level is the prefix of the key: the cells on either side of the origin lie
    /// in different octants of the root, the cells of one octant share its prefix.
    #[test]
    fn the_nodes_of_the_octree_are_prefixes_of_the_keys() {
        let origin = CellKey::from_indices([ORIGIN_INDEX; 3]).unwrap();
        let below = CellKey::from_indices([ORIGIN_INDEX - 1; 3]).unwrap();
        assert_eq!(origin.node(0), 0);
        assert_eq!(origin.node(1), 0b111);
        assert_eq!(below.node(1), 0);
        assert_eq!(origin.node(LEVELS), origin.code());
        let neighbour = CellKey::from_indices([ORIGIN_INDEX + 1, ORIGIN_INDEX, ORIGIN_INDEX]);
        assert_eq!(neighbour.unwrap().node(LEVELS - 1), origin.node(LEVELS - 1));
    }

    #[test]
    fn a_frame_refuses_a_leaf_edge_beyond_the_range_of_binary64_not_beyond_tolerance() {
        assert_eq!(
            ReferenceFrame::new(LARGEST_LEAF_EDGE_EXPONENT + 1),
            Err(FrameError::EdgeTooLarge)
        );
        // The frame of a galaxy: leaves of 2³⁷ m, and 2²¹ of them stay finite in metres.
        let galaxy = ReferenceFrame::new(37).unwrap();
        assert!(galaxy.leaf_edge().is_normal());
        let widest = ReferenceFrame::new(LARGEST_LEAF_EDGE_EXPONENT).unwrap();
        assert!((widest.leaf_edge() * f64::from(CELLS_PER_AXIS)).is_finite());
        let frame = ReferenceFrame::new(24).unwrap();
        assert_eq!(frame.leaf_edge().to_bits(), 16_777_216.0_f64.to_bits());
        assert_eq!(
            ReferenceFrame::new(-30).unwrap().leaf_edge(),
            2.0_f64.powi(-30)
        );
        assert_eq!(ReferenceFrame::new(-1023), Err(FrameError::EdgeTooSmall));
        for exponent in [-1022, -60, -1, 0, 1, 20, 1023] {
            assert_eq!(power_of_two(exponent), 2.0_f64.powi(exponent), "{exponent}");
        }
        let parent = position([ORIGIN_INDEX + 5, ORIGIN_INDEX, ORIGIN_INDEX - 2], [0.5; 3]);
        assert_eq!(frame.placed_at(parent).placement(), Some(parent));
    }

    /// The exact position keeps the code and the bits of the offsets, −0 as +0.
    #[test]
    fn a_position_leaves_as_its_code_and_the_bits_of_its_offsets() {
        let frame = PersistentIdentifier { number: 3 };
        let start = position([ORIGIN_INDEX, 7, LAST], [-0.0, 0.125, 0.999_999_9]);
        let exact = start.exact(frame, 20);
        assert_eq!(exact.frame(), frame);
        assert_eq!(exact.leaf_edge_exponent(), 20);
        assert_eq!(exact.cell_code(), start.key.code());
        assert_eq!(
            exact.offset_bits(),
            [0.0, 0.125, 0.999_999_9_f32].map(f32::to_bits)
        );
    }

    /// The exact position comes back as the position that gave it, bit for bit, −0 as +0: at the
    /// last cell of every axis, with the smallest subnormal offset, the largest offset below 1,
    /// `0x3F7F_FFFF`, and offsets of 0 and ½.
    #[test]
    fn an_exact_position_comes_back_as_the_position_that_gave_it() {
        let frame = PersistentIdentifier { number: 3 };
        let largest_below_one = f32::from_bits(0x3F7F_FFFF);
        let smallest_subnormal = f32::from_bits(1);
        for (indices, offset, expected) in [
            (
                [ORIGIN_INDEX, 7, LAST],
                [-0.0, 0.125, 0.999_999_9],
                [0.0, 0.125, 0.999_999_9],
            ),
            (
                [LAST; 3],
                [smallest_subnormal, largest_below_one, 0.5],
                [smallest_subnormal, largest_below_one, 0.5],
            ),
            ([0; 3], [0.0; 3], [0.0; 3]),
        ] {
            let start = position(indices, offset);
            let back = Position::from_exact(start.exact(frame, 20));
            assert_eq!(back.key(), start.key());
            assert_eq!(back.key().indices(), indices);
            assert_eq!(
                back.offset().map(f32::to_bits),
                expected.map(f32::to_bits),
                "{indices:?}"
            );
        }
    }

    #[test]
    fn a_position_refuses_an_offset_outside_its_cell() {
        let key = CellKey::default();
        assert!(Position::new(key, [0.0, 0.5, 1.0]).is_err());
        assert!(Position::new(key, [-0.25, 0.5, 0.5]).is_err());
        assert!(Position::new(key, [f32::NAN, 0.5, 0.5]).is_err());
        let below_one = f32::from_bits(1.0_f32.to_bits() - 1);
        assert!(Position::new(key, [0.0, 0.5, below_one]).is_ok());
    }

    /// CRITERION-ARCHITECTURE-18, the return: displacements of whole and half edges leave
    /// remainders that binary32 holds exactly, so the rounding, even with the largest draw, does
    /// not act, and the body comes back to the bits that it left.
    #[test]
    fn criterion_architecture_18_a_body_moved_across_its_cell_and_back_returns_to_the_same_bits() {
        let start = position([ORIGIN_INDEX, 7, LAST - 1], [0.75, 0.125, 0.5]);
        let displacement = [0.5, 2.75, 1.25];
        let draws = [u32::MAX; 3];
        let away = start.drifted(displacement, draws).unwrap();
        assert_eq!(away.key.indices(), [ORIGIN_INDEX + 1, 9, LAST]);
        assert_eq!(away.offset, [0.25, 0.875, 0.75]);
        let back = away.drifted(displacement.map(|each| -each), draws).unwrap();
        assert_eq!(bits(back), bits(start));
    }

    /// CRITERION-ARCHITECTURE-18, the difference: from the keys, it equals the exact difference,
    /// which integers give at a scale of 2²⁷, where every offset here is a whole number. The same
    /// positions converted to binary32 coordinates before the subtraction lose it.
    #[test]
    fn criterion_architecture_18_the_difference_from_the_keys_is_exact_where_a_conversion_first_is_not()
     {
        const SCALE: f64 = 134_217_728.0; // 2²⁷
        let from = position([LAST - 1, ORIGIN_INDEX, 5], [0.3, 0.6, 0.1]);
        let to = position([LAST - 1_002, ORIGIN_INDEX - 1, 4], [0.7, 0.2, 0.9]);
        let frame = ReferenceFrame::new(24).unwrap();
        let difference = from.difference(to);
        let metres = frame.difference_in_metres(from, to);
        let (from_indices, to_indices) = (from.key.indices(), to.key.indices());
        for axis in 0..3 {
            let scaled = |offset: f32| (f64::from(offset) * SCALE) as i64;
            let exact = (i64::from(from_indices[axis]) - i64::from(to_indices[axis]))
                * SCALE as i64
                + scaled(from.offset[axis])
                - scaled(to.offset[axis]);
            assert_eq!(difference[axis] * SCALE, exact as f64, "axis {axis}");
            assert_eq!(metres[axis], difference[axis] * frame.leaf_edge());
        }
        // Absolute binary32 coordinates near the far edge of the frame are 0.125 edge apart.
        let naive =
            (from_indices[0] as f32 + from.offset[0]) - (to_indices[0] as f32 + to.offset[0]);
        let error = (f64::from(naive) - difference[0]).abs();
        println!("difference {}, converted first {naive}", difference[0]);
        assert!(error > 0.01, "the conversion first lost only {error} edge");
    }

    /// CRITERION-ARCHITECTURE-18, the translation: two positions moved by the same whole cells,
    /// from one corner of the frame to near the other, keep the bits of their difference. The
    /// translation of a whole run, CRITERION-UNIVERSE-6, is a test of the integrator:
    /// `criterion_architecture_18_a_run_moved_ten_light_years_by_whole_cells_of_its_parent_keeps_every_bit`.
    #[test]
    fn criterion_architecture_18_a_translation_by_whole_cells_keeps_the_difference_bit_for_bit() {
        let one = position([0, 3, 10], [0.3, 0.999_999_9, 0.0]);
        let other = position([2, 0, 11], [0.7, 0.000_001, 0.123_456_7]);
        let before = one.difference(other).map(f64::to_bits);
        let farthest = i64::from(LAST - 11);
        for step in [1, 1_000, 65_536, farthest / 2, farthest] {
            let cells = [step, step, step];
            let moved = (
                one.translated(cells).unwrap(),
                other.translated(cells).unwrap(),
            );
            assert_eq!(moved.0.difference(moved.1).map(f64::to_bits), before);
        }
        assert_eq!(
            other.translated([0, 0, farthest + 1]),
            Err(FrameError::LeavesTheFrame)
        );
        assert_eq!(one.translated([-1, 0, 0]), Err(FrameError::LeavesTheFrame));
        assert_eq!(
            one.translated([i64::MAX, 0, 0]),
            Err(FrameError::LeavesTheFrame)
        );
    }

    /// The largest binary32 below 1, pushed up by less than its gap, rounds to 1 with the largest
    /// draw: the offset becomes 0 in the next cell, never 1.
    #[test]
    fn an_offset_that_rounds_to_one_carries_into_the_next_cell() {
        let below_one = f32::from_bits(1.0_f32.to_bits() - 1);
        let start = position([4, 4, 4], [below_one, 0.5, 0.5]);
        let up = start
            .drifted([2.0_f64.powi(-30), 0.0, 0.0], [u32::MAX, 0, 0])
            .unwrap();
        assert_eq!(up.key.indices(), [5, 4, 4]);
        assert_eq!(up.offset[0].to_bits(), 0);
        let stays = start
            .drifted([2.0_f64.powi(-30), 0.0, 0.0], [0; 3])
            .unwrap();
        assert_eq!(bits(stays), bits(start));
    }

    #[test]
    fn a_drift_out_of_the_frame_is_refused() {
        let start = position([LAST, 0, 0], [0.5; 3]);
        assert_eq!(
            start.drifted([0.5, 0.0, 0.0], [0; 3]),
            Err(FrameError::LeavesTheFrame)
        );
        assert_eq!(
            start.drifted([0.0, -0.75, 0.0], [0; 3]),
            Err(FrameError::LeavesTheFrame)
        );
        assert_eq!(
            start.drifted([0.0, 0.0, f64::NAN], [0; 3]),
            Err(FrameError::LeavesTheFrame)
        );
        assert!(start.drifted([0.25, 0.0, 0.0], [0; 3]).is_ok());
    }
}
