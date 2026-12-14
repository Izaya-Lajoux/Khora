//! Stochastic rounding from binary64 to binary32, on the integer bits of the two formats:
//! ROUNDING-2 and ADR 0031.
//!
//! A binary64 value between two neighbouring binary32 values rounds up with the probability of
//! its distance from the lower one, in units of their gap, and down otherwise, so that the
//! expected result is the value itself: mode 1 of Connolly, Higham and Mary, 2021, Stochastic
//! rounding and its probabilistic backward error analysis, <https://doi.org/10.1137/20M1334796>.
//! The rounding adds a random integer to the bits that binary32 discards and keeps the bits above
//! them, the carry rounding up: algorithm 2 of Mikaitis, 2020, Stochastic rounding: algorithms and
//! hardware accelerator, <https://arxiv.org/abs/2001.01501>. It takes no floating-point
//! operation, so a shader on the graphics card reproduces it bit for bit.
//!
//! The draw holds 29 bits, as many as binary32 discards from a binary64 of the same binade, so the
//! probability of rounding up is exactly the discarded bits over 2²⁹. An increment below 2⁻²⁹ of
//! the gap between two binary32 values never moves the value: random numbers of limited precision
//! set that floor to stochastic rounding, Stagnation in floating-point summation, 2026,
//! <https://arxiv.org/abs/2610.10819>.

/// The bits of the fraction of binary64 that binary32 discards: 52 − 23.
const DISCARDED: u32 = 29;
const FRACTION_BITS: u32 = 52;
const FRACTION_MASK: u64 = (1 << FRACTION_BITS) - 1;
const SIGN: u64 = 1 << 63;
/// The largest biased exponent of binary64, that of the infinities and the NaNs.
const LARGEST_EXPONENT: u64 = 0x7FF;
/// The biased exponent of binary64 of 2⁻¹²⁶, the smallest normal binary32: 1023 − 126.
const SMALLEST_NORMAL_EXPONENT: u64 = 897;
/// The biased exponent of binary64 of binary32's own bias: 1023 − 127. Subtracting it from the
/// field of the exponent turns a binary64 exponent into a binary32 one.
const REBIAS: u64 = 896 << 23;
/// The bits of a binary32 at or above 2¹²⁸, once rebiased: the infinities.
const OVERFLOW: u64 = (896 + 255) << 23;
const INFINITY: u32 = 0x7F80_0000;
const QUIET_NAN: u32 = 0x7FC0_0000;

/// `value` rounded stochastically to binary32 with the 29 low bits of `random`.
///
/// - A value that binary32 holds exactly stays unchanged, whatever the draw.
/// - A carry out of the fraction rounds up into the next binade, and out of the largest one to an
///   infinity, as rounding up from beyond the largest finite binary32 does in IEEE 754.
/// - In the subnormal range of binary32, more than 29 bits are discarded: the draw covers the 29
///   that lie just below the last kept bit, and the bits below them are dropped, a bias toward
///   zero below 2⁻²⁹ of the gap, the floor that the draw sets everywhere. A subnormal binary64,
///   below 2⁻¹⁰²², becomes a zero of its sign.
/// - Zeros keep their sign, infinities stay infinite, and a NaN becomes the quiet NaN of its sign.
///
/// The offsets of positions lie in [0, 1), where only the first and the last of these cases
/// arise; the others are defined so that no input escapes the rule.
pub const fn round_stochastically(value: f64, random: u32) -> f32 {
    f32::from_bits(round_bits(value.to_bits(), random))
}

/// The bits of the binary32 that the bits of a binary64 round to: see `round_stochastically`.
const fn round_bits(bits: u64, random: u32) -> u32 {
    let sign = (bits >> 32) as u32 & 0x8000_0000;
    let magnitude = bits & !SIGN;
    let exponent = magnitude >> FRACTION_BITS;
    if exponent == LARGEST_EXPONENT && magnitude & FRACTION_MASK != 0 {
        return sign | QUIET_NAN;
    }
    let kept = if exponent >= SMALLEST_NORMAL_EXPONENT {
        // The exponent and the fraction are one integer that grows with the magnitude, so the
        // carry out of the fraction raises the exponent: the kept bits are those of a binary32
        // with the exponent of binary64.
        let kept = add_and_truncate(magnitude, random as u64, DISCARDED);
        if kept >= OVERFLOW {
            return sign | INFINITY;
        }
        kept - REBIAS
    } else if exponent == 0 {
        0
    } else {
        // The value is the significand times 2^(exponent − 1075), and the step of the subnormal
        // binary32 is 2⁻¹⁴⁹: the significand loses 29 bits more than the shift below.
        let significand = magnitude & FRACTION_MASK | 1 << FRACTION_BITS;
        let truncated = match significand.checked_shr((SMALLEST_NORMAL_EXPONENT - exponent) as u32)
        {
            Some(truncated) => truncated,
            None => 0,
        };
        // At most 2²³ once rounded up: the bits of the smallest normal binary32.
        add_and_truncate(truncated, random as u64, DISCARDED)
    };
    sign | kept as u32
}

/// The bits of `value` above its `discarded` low bits, after adding as many low bits of `random`
/// to it: the carry rounds up exactly when the sum of the two low parts reaches
/// 2^`discarded`, so with a uniform draw, with the probability of the low part of `value` over
/// 2^`discarded`. `discarded` stays below 64.
const fn add_and_truncate(value: u64, random: u64, discarded: u32) -> u64 {
    (value + (random & ((1 << discarded) - 1))) >> discarded
}

#[cfg(test)]
mod tests {
    use super::*;

    const LARGEST_DRAW: u32 = u32::MAX;

    fn rounded(value: f64, random: u32) -> u32 {
        round_stochastically(value, random).to_bits()
    }

    #[test]
    fn exact_values_stay_unchanged_whatever_the_draw() {
        for value in [0.5, 0.25, 0.75, 1.0, 1.5, 2.0_f64.powi(-126), -0.75] {
            for random in [0, 1 << 28, LARGEST_DRAW] {
                assert_eq!(
                    round_stochastically(value, random).to_bits(),
                    (value as f32).to_bits(),
                    "{value} with {random:#x}"
                );
            }
        }
        assert_eq!(rounded(0.0, LARGEST_DRAW), 0);
        assert_eq!(rounded(-0.0, LARGEST_DRAW), 0x8000_0000);
    }

    #[test]
    fn the_largest_binary64_below_one_rounds_to_either_neighbour() {
        let below_one = f64::from_bits(1.0_f64.to_bits() - 1);
        // The largest binary32 below 1, 1 − 2⁻²⁴, and 1 itself.
        assert_eq!(rounded(below_one, 0), 0x3F7F_FFFF);
        assert_eq!(rounded(below_one, LARGEST_DRAW), 0x3F80_0000);
    }

    /// One third discards the 29 bits 0x15555555: it rounds up from the draw 2²⁹ − 0x15555555,
    /// to 0x3EAAAAAB, the nearest binary32.
    #[test]
    fn a_third_rounds_up_from_its_threshold() {
        let third = 1.0_f64 / 3.0;
        assert_eq!(third.to_bits() & ((1 << DISCARDED) - 1), 0x1555_5555);
        assert_eq!(rounded(third, 0x0AAA_AAAA), 0x3EAA_AAAA);
        assert_eq!(rounded(third, 0x0AAA_AAAB), 0x3EAA_AAAB);
        // Only the 29 low bits of the draw count.
        assert_eq!(rounded(third, 0xE000_0000 | 0x0AAA_AAAA), 0x3EAA_AAAA);
        assert_eq!(rounded(-third, 0x0AAA_AAAB), 0xBEAA_AAAB);
    }

    #[test]
    fn near_the_smallest_normal_binary32_the_carry_crosses_into_the_normal_range() {
        let below = f64::from_bits(2.0_f64.powi(-126).to_bits() - 1);
        // The largest subnormal binary32, and the smallest normal one.
        assert_eq!(rounded(below, 0), 0x007F_FFFF);
        assert_eq!(rounded(below, LARGEST_DRAW), 0x0080_0000);
        // 1.5 times the smallest subnormal: half of its 29 bits below the last kept bit.
        let one_and_a_half = 1.5 * 2.0_f64.powi(-149);
        assert_eq!(rounded(one_and_a_half, (1 << 28) - 1), 1);
        assert_eq!(rounded(one_and_a_half, 1 << 28), 2);
        // Far below the smallest subnormal, and below binary64's own normal range.
        assert_eq!(rounded(2.0_f64.powi(-200), LARGEST_DRAW), 0);
        assert_eq!(rounded(-f64::from_bits(1), LARGEST_DRAW), 0x8000_0000);
    }

    #[test]
    fn beyond_the_largest_binary32_the_rounding_overflows_to_an_infinity() {
        let largest = f64::from(f32::MAX);
        let halfway = f64::from_bits(largest.to_bits() + (1 << (DISCARDED - 1)));
        assert_eq!(rounded(halfway, 0), f32::MAX.to_bits());
        assert_eq!(rounded(halfway, LARGEST_DRAW), INFINITY);
        assert_eq!(rounded(f64::MAX, 0), INFINITY);
        assert_eq!(rounded(f64::NEG_INFINITY, 0), 0x8000_0000 | INFINITY);
        assert_eq!(rounded(f64::NAN, 0), QUIET_NAN);
    }

    /// Every low part of a value and every draw, in a format that discards 6 bits: the value
    /// rounds up for exactly as many draws as its low part counts, so with the probability of its
    /// distance from the lower neighbour, and never beyond the upper one. The rounding of binary32
    /// is the same routine with 29 bits.
    #[test]
    fn the_rounding_is_unbiased_over_every_draw_of_a_reduced_format() {
        const REDUCED: u32 = 6;
        let draws = 1_u64 << REDUCED;
        for high in [0_u64, 1, 0b10_1101, (1 << 20) - 1] {
            for low in 0..draws {
                let value = high << REDUCED | low;
                let ups = (0..draws)
                    .map(|random| add_and_truncate(value, random, REDUCED))
                    .filter(|kept| {
                        assert!(*kept == high || *kept == high + 1);
                        *kept == high + 1
                    })
                    .count() as u64;
                assert_eq!(ups, low, "{value:#b}");
            }
        }
    }
}
