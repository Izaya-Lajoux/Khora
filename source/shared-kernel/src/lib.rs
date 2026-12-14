//! The types that the three modules of the product carry with one meaning:
//! documentation/reference/architecture/modules.md, shared kernel. It holds types only, and
//! depends on nothing (DEPENDENCY-6).

/// An instant of the timeline: a count of the unit that the universe declares, from the epoch
/// of that universe (TIMELINE-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub units: i64,
}

/// A span of the timeline, in the unit that the universe declares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    pub units: i64,
}

/// The identifier of a revision: a complete state of a universe, published at a date.
/// Each commit publishes the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision {
    pub number: u64,
}

/// The identifier that names one entity for the whole history of a universe (IDENTITY-1): the key
/// of the subject of its draws (ROUNDING-2). A generated member will take the key that
/// POPULATION-5 gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersistentIdentifier {
    pub number: u64,
}

/// The mass parameter μ = G m of a body, in m³ s⁻²: the one mass that the simulation and the role
/// carry (GRAVITY-3, ADR 0038). It holds a binary32 number, the width of the column of masses of
/// ADR 0030, and keeps the invariant of ADR 0038: zero, for a body that pulls nothing, or a normal
/// binary32 number greater than zero. Its field stays private so that no value breaks it; the
/// check belongs to the meaning of the type, as a value object guards its own invariant (Evans,
/// 2015, Domain-Driven Design Reference, value objects,
/// <https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf>), and decides
/// no rule of a module (DEPENDENCY-6).
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct MassParameter {
    cubic_metres_per_square_second: f32,
}

impl MassParameter {
    /// The mass parameter of a body that pulls nothing.
    pub const ZERO: Self = Self {
        cubic_metres_per_square_second: 0.0,
    };

    /// The mass parameter of `cubic_metres_per_square_second`, or `None` for a value that the
    /// invariant refuses: a NaN, an infinity, a negative or subnormal number, and −0, whose sign
    /// bit would give zero a second pattern of bits, and two bodies of one mass parameter two
    /// columns of bits that differ (ADR 0028). `f32::is_normal` excludes zero, the subnormal
    /// numbers, the infinities and the NaNs: <https://doc.rust-lang.org/std/primitive.f32.html>.
    pub const fn new(cubic_metres_per_square_second: f32) -> Option<Self> {
        let value = cubic_metres_per_square_second;
        if value.to_bits() == 0 || (value.is_normal() && value.is_sign_positive()) {
            Some(Self {
                cubic_metres_per_square_second: value,
            })
        } else {
            None
        }
    }

    pub const fn cubic_metres_per_square_second(self) -> f32 {
        self.cubic_metres_per_square_second
    }
}

/// A position as the simulation stores it, in bits (CELL-1, ADR 0030): the key of a leaf cell,
/// the offset in that cell on each axis, and the frame that holds it. It carries no float, so no
/// reader can round it on the way, and a position rounded for display cannot pass for it
/// (POSITION-3).
///
/// The frame is named by the persistent identifier of its container (POSITION-1), with the
/// exponent of its leaf edge, so that a reader converts without calling back: the cell code
/// interleaves the indices of the cell on the three axes into a Morton code of 63 bits, x in the
/// lowest bit of each triple; the origin of the frame lies at the lower corner of the cell of
/// index 2²⁰ on each axis; and each offset is a binary32 number in [0, 1) of the edge. The
/// coordinate on an axis is then (index − 2²⁰ + offset) × 2^`leaf_edge_exponent` metres from the
/// origin of the frame. The fields stay private so that no value breaks the layout; the check
/// belongs to the meaning of the type, as for `MassParameter`, and decides no rule of a module
/// (DEPENDENCY-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExactPosition {
    frame: PersistentIdentifier,
    leaf_edge_exponent: i32,
    cell_code: u64,
    offset_bits: [u32; 3],
}

impl ExactPosition {
    /// The pattern of bits of the binary32 number 1, the first offset outside a cell. The bits of
    /// a binary32 number at or above +0 order as the numbers do, and those of a negative number
    /// or of a NaN lie above it: IEEE 754-2019, section 3.4, and
    /// <https://doc.rust-lang.org/std/primitive.f32.html#method.to_bits>.
    const ONE_BITS: u32 = 0x3F80_0000;

    /// The position of the raw parts, or `None` for a cell code beyond 63 bits or an offset whose
    /// bits are not those of a binary32 number in [0, 1): a negative number, −0 included, one or
    /// more, an infinity or a NaN.
    pub const fn new(
        frame: PersistentIdentifier,
        leaf_edge_exponent: i32,
        cell_code: u64,
        offset_bits: [u32; 3],
    ) -> Option<Self> {
        if cell_code >> 63 != 0
            || offset_bits[0] >= Self::ONE_BITS
            || offset_bits[1] >= Self::ONE_BITS
            || offset_bits[2] >= Self::ONE_BITS
        {
            return None;
        }
        Some(Self {
            frame,
            leaf_edge_exponent,
            cell_code,
            offset_bits,
        })
    }

    /// The container whose frame holds the position.
    pub const fn frame(self) -> PersistentIdentifier {
        self.frame
    }

    /// The leaf edge of the frame is 2^`leaf_edge_exponent` metres.
    pub const fn leaf_edge_exponent(self) -> i32 {
        self.leaf_edge_exponent
    }

    /// The Morton code of the indices of the leaf cell.
    pub const fn cell_code(self) -> u64 {
        self.cell_code
    }

    /// The bits of the binary32 offset on each axis, x, y then z.
    pub const fn offset_bits(self) -> [u32; 3] {
        self.offset_bits
    }
}

/// An answer of the simulation, sealed with the revision that it reads, the date of that
/// revision, the length of the unit of that date in nanoseconds, and its scope: the container
/// whose content it covers. Its payload leaves only with its date, so a view cannot show the
/// data without the date of the data (OBSERVATION-1).
///
/// ```no_run
/// use shared_kernel::{Date, PersistentIdentifier, Revision, Sealed};
///
/// let answer = Sealed::new(
///     Revision { number: 3 },
///     Date { units: 86_400 },
///     1_000_000_000,
///     PersistentIdentifier { number: 7 },
///     "two bodies",
/// );
/// assert_eq!(answer.revision(), Revision { number: 3 });
/// assert_eq!(answer.unit_nanoseconds(), 1_000_000_000);
/// assert_eq!(answer.scope(), PersistentIdentifier { number: 7 });
/// let (date, payload) = answer.into_parts();
/// assert_eq!((date, payload), (Date { units: 86_400 }, "two bodies"));
/// ```
// The example is `no_run`: compiled for every target, never linked. Rustdoc reads RUSTDOCFLAGS,
// not the RUSTFLAGS that bring libpthread to the Windows target in nix/development.nix
// (<https://doc.rust-lang.org/cargo/reference/environment-variables.html>), so a linked doc test
// fails there; the unit test `a_sealed_answer_gives_its_payload_only_with_its_date` runs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sealed<T> {
    revision: Revision,
    date: Date,
    unit_nanoseconds: u64,
    scope: PersistentIdentifier,
    payload: T,
}

impl<T> Sealed<T> {
    pub const fn new(
        revision: Revision,
        date: Date,
        unit_nanoseconds: u64,
        scope: PersistentIdentifier,
        payload: T,
    ) -> Self {
        Self {
            revision,
            date,
            unit_nanoseconds,
            scope,
            payload,
        }
    }

    pub const fn revision(&self) -> Revision {
        self.revision
    }

    pub const fn date(&self) -> Date {
        self.date
    }

    /// The length of the unit of the date, in nanoseconds.
    pub const fn unit_nanoseconds(&self) -> u64 {
        self.unit_nanoseconds
    }

    /// The container whose content the answer covers.
    pub const fn scope(&self) -> PersistentIdentifier {
        self.scope
    }

    /// The payload, with the date of the data: the only way out of the seal.
    pub fn into_parts(self) -> (Date, T) {
        (self.date, self.payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepted(value: f32) -> bool {
        MassParameter::new(value)
            .is_some_and(|mass| mass.cubic_metres_per_square_second().to_bits() == value.to_bits())
    }

    #[test]
    fn a_mass_parameter_is_zero_or_a_normal_number_greater_than_zero() {
        assert!(accepted(0.0));
        assert!(accepted(f32::MIN_POSITIVE));
        assert!(accepted(3.986_004e14));
        assert!(accepted(f32::MAX));
        assert_eq!(MassParameter::new(0.0), Some(MassParameter::ZERO));
        assert_eq!(MassParameter::default(), MassParameter::ZERO);
    }

    #[test]
    fn a_mass_parameter_refuses_subnormals_negatives_infinities_and_nan() {
        let largest_subnormal = f32::from_bits(f32::MIN_POSITIVE.to_bits() - 1);
        assert!(largest_subnormal.is_subnormal());
        let refused = [
            largest_subnormal,
            f32::from_bits(1),
            -0.0,
            -f32::MIN_POSITIVE,
            -1.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for value in refused {
            assert_eq!(MassParameter::new(value), None, "{value:e}");
        }
    }

    #[test]
    fn a_sealed_answer_gives_its_payload_only_with_its_date() {
        let answer = Sealed::new(
            Revision { number: 3 },
            Date { units: 86_400 },
            1_000_000_000,
            PersistentIdentifier { number: 7 },
            "two bodies",
        );
        assert_eq!(answer.revision(), Revision { number: 3 });
        assert_eq!(answer.date(), Date { units: 86_400 });
        assert_eq!(answer.unit_nanoseconds(), 1_000_000_000);
        assert_eq!(answer.scope(), PersistentIdentifier { number: 7 });
        assert_eq!(answer.into_parts(), (Date { units: 86_400 }, "two bodies"));
    }

    #[test]
    fn an_exact_position_holds_a_code_of_63_bits_and_offsets_in_the_cell() {
        let frame = PersistentIdentifier { number: 1 };
        let below_one = f32::from_bits(1.0_f32.to_bits() - 1);
        let offsets = [0.0_f32, 0.5, below_one].map(f32::to_bits);
        let position = ExactPosition::new(frame, 20, (1 << 63) - 1, offsets).unwrap();
        assert_eq!(
            (
                position.frame(),
                position.leaf_edge_exponent(),
                position.cell_code(),
                position.offset_bits()
            ),
            (frame, 20, (1 << 63) - 1, offsets)
        );
        assert_eq!(ExactPosition::new(frame, 20, 1 << 63, [0; 3]), None);
        for refused in [1.0, -0.0, -0.5, f32::INFINITY, f32::NAN] {
            let bits = [0, 0, f32::to_bits(refused)];
            assert_eq!(ExactPosition::new(frame, 20, 0, bits), None, "{refused}");
        }
    }
}
