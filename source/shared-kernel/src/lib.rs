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
}
