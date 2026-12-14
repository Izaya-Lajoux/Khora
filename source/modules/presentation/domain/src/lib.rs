//! The domain of the presentation: the viewpoint of the player, how a view writes dates, paces and
//! masses, and how a mass in kilograms becomes a mass parameter.
//!
//! The simulation and the role carry the mass of a body as its mass parameter μ = G m, and this
//! domain alone holds G, so that the uncertainty of G reaches what a player reads and never an
//! orbit: GRAVITY-3 and ADR 0038.

use shared_kernel::{Date, MassParameter};

/// The astronomical unit, exact in metres since the IAU 2012 Resolution B2:
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>
pub const ASTRONOMICAL_UNIT_METRES: i64 = 149_597_870_700;

/// One step of a pan: the astronomical unit.
pub const PAN_STEP_METRES: i64 = ASTRONOMICAL_UNIT_METRES;

/// The Newtonian constant of gravitation G, in m³ kg⁻¹ s⁻², CODATA 2022:
/// <https://physics.nist.gov/cgi-bin/cuu/Value?bg>. The only value of G in the code of the
/// repository (ADR 0038).
pub const NEWTONIAN_CONSTANT_OF_GRAVITATION: f64 = 6.674_30e-11;

/// The relative standard uncertainty of G, CODATA 2022, on the same page.
pub const NEWTONIAN_CONSTANT_OF_GRAVITATION_RELATIVE_STANDARD_UNCERTAINTY: f64 = 2.2e-5;

/// A direction on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Where the player observes from, in the plane of the view, relative to the origin of the
/// universe. A change of viewpoint grants nothing (VIEWPOINT-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Viewpoint {
    pub east_metres: i64,
    pub north_metres: i64,
}

impl Viewpoint {
    /// The viewpoint one step away in the direction.
    pub const fn panned(self, direction: Direction) -> Self {
        let (east, north) = match direction {
            Direction::Left => (-PAN_STEP_METRES, 0),
            Direction::Right => (PAN_STEP_METRES, 0),
            Direction::Up => (0, PAN_STEP_METRES),
            Direction::Down => (0, -PAN_STEP_METRES),
        };
        Self {
            east_metres: self.east_metres.saturating_add(east),
            north_metres: self.north_metres.saturating_add(north),
        }
    }
}

const SECONDS_PER_DAY: u128 = 86_400;
const NANOSECONDS_PER_SECOND: u128 = 1_000_000_000;

/// A date as days and a time of day since the epoch of the universe, to the second:
/// `day 3, 04:05:06`. A date before the epoch counts back with a minus sign.
pub fn written_date(date: Date, unit_nanoseconds: u64) -> String {
    let nanoseconds = u128::from(date.units.unsigned_abs()) * u128::from(unit_nanoseconds);
    let seconds = nanoseconds / NANOSECONDS_PER_SECOND;
    let sign = if date.units < 0 { "-" } else { "" };
    format!(
        "day {sign}{}, {:02}:{:02}:{:02}",
        seconds / SECONDS_PER_DAY,
        seconds % SECONDS_PER_DAY / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    )
}

/// A pace in the largest unit that keeps it whole: `1 day per second`, `90 seconds per second`.
pub fn written_pace(nanoseconds_per_second: u64) -> String {
    let units: [(u64, &str); 4] = [
        (86_400_000_000_000, "day"),
        (3_600_000_000_000, "hour"),
        (60_000_000_000, "minute"),
        (1_000_000_000, "second"),
    ];
    let (count, name) = units
        .into_iter()
        .find(|(length, _)| nanoseconds_per_second.is_multiple_of(*length))
        .map_or((nanoseconds_per_second, "nanosecond"), |(length, name)| {
            (nanoseconds_per_second / length, name)
        });
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {name}{plural} per second")
}

/// The mass parameter of a mass entered in kilograms, or `None` for a mass that `MassParameter`
/// refuses, such as a negative mass, or one whose mass parameter would round to a subnormal
/// number, to zero or to infinity.
pub fn mass_parameter_from_kilograms(kilograms: f64) -> Option<MassParameter> {
    mass_parameter_with(kilograms, NEWTONIAN_CONSTANT_OF_GRAVITATION)
}

/// μ = G m in binary64, rounded to nearest binary32. The cast rounds to nearest, ties to even, and
/// overflows to infinity: <https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast>.
/// A mass entered is no update of the state, so the stochastic rounding of ROUNDING-2 does not
/// apply to it. A mass that is not zero but whose mass parameter rounds to zero is refused: it
/// would otherwise enter as a body that pulls nothing.
fn mass_parameter_with(
    kilograms: f64,
    newtonian_constant_of_gravitation: f64,
) -> Option<MassParameter> {
    let rounded = (newtonian_constant_of_gravitation * kilograms) as f32;
    if rounded == 0.0 && kilograms != 0.0 {
        return None;
    }
    MassParameter::new(rounded)
}

/// A mass in kilograms, μ / G, with the standard uncertainty that G gives it, in the concise
/// notation of the GUM, section 7.2.2: the value, then the uncertainty in units of its last
/// digits, in parentheses, with two significant digits (section 7.2.6), as CODATA writes G:
/// `5.97217(13) × 10²⁴ kg`. A mass parameter of zero writes `0 kg`. JCGM 100:2008, Guide to the
/// expression of uncertainty in measurement:
/// <https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf>.
pub fn written_mass(mass_parameter: MassParameter) -> String {
    let kilograms = f64::from(mass_parameter.cubic_metres_per_square_second())
        / NEWTONIAN_CONSTANT_OF_GRAVITATION;
    if kilograms == 0.0 {
        return "0 kg".to_owned();
    }
    // μ is exact, so the relative standard uncertainty of μ / G is that of G: GUM, section 5.1.6.
    let uncertainty = kilograms * NEWTONIAN_CONSTANT_OF_GRAVITATION_RELATIVE_STANDARD_UNCERTAINTY;
    // A precision makes the formatting of Rust round the exact binary64 value to that many
    // decimals: <https://doc.rust-lang.org/std/fmt/index.html#precision>.
    let (uncertainty_digits, uncertainty_exponent) = scientific(&format!("{uncertainty:.1e}"));
    let last_place = uncertainty_exponent - 1;
    let (_, exponent) = scientific(&format!("{kilograms:e}"));
    let decimals = usize::try_from(exponent - last_place).unwrap_or_default();
    let (mut digits, written_exponent) = scientific(&format!("{kilograms:.decimals$e}"));
    if written_exponent > exponent {
        // The rounding carried into the next power of ten, 9.999 996 into 1.000 00: one decimal
        // more keeps the last digit at the place of the uncertainty.
        digits.push('0');
    }
    let (first, rest) = digits.split_at(1);
    let power = if written_exponent == 0 {
        String::new()
    } else {
        format!(" × 10{}", superscript(written_exponent))
    };
    format!("{first}.{rest}({uncertainty_digits}){power} kg")
}

/// The digits and the decimal exponent of a number that Rust writes in scientific notation, such
/// as `5.97217e24`: `("597217", 24)`.
fn scientific(written: &str) -> (String, i32) {
    let (mantissa, exponent) = written
        .split_once('e')
        .unwrap_or_else(|| unreachable!("`{written}` is not in scientific notation"));
    let exponent = exponent
        .parse()
        .unwrap_or_else(|_| unreachable!("`{written}` has no integer exponent"));
    (mantissa.replace('.', ""), exponent)
}

/// An integer in superscript digits, as an exponent: `-27` becomes `⁻²⁷`.
fn superscript(exponent: i32) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    exponent
        .to_string()
        .chars()
        .map(|character| {
            character
                .to_digit(10)
                .map_or('⁻', |digit| DIGITS[digit as usize])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_reads_as_days_and_a_time_of_day() {
        let date = Date {
            units: 3 * 86_400 + 4 * 3_600 + 5 * 60 + 6,
        };
        assert_eq!(written_date(date, 1_000_000_000), "day 3, 04:05:06");
        assert_eq!(
            written_date(Date { units: -60 }, 1_000_000_000),
            "day -0, 00:01:00"
        );
    }

    #[test]
    fn a_pace_reads_in_the_largest_whole_unit() {
        assert_eq!(written_pace(86_400_000_000_000), "1 day per second");
        assert_eq!(written_pace(90_000_000_000), "90 seconds per second");
        assert_eq!(written_pace(1_500), "1500 nanoseconds per second");
    }

    /// The nominal mass parameters of the Sun and of the Earth, in m³ s⁻², exact: IAU 2015
    /// Resolution B3,
    /// <https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf>.
    const NOMINAL_SOLAR_MASS_PARAMETER: f64 = 1.327_124_4e20;
    const NOMINAL_TERRESTRIAL_MASS_PARAMETER: f64 = 3.986_004e14;

    /// The Earth, by its nominal mass parameter rounded to binary32, reads with the uncertainty of
    /// G in its last two digits; a mass of 1 kg needs no power of ten; and a rounding that carries
    /// into the next power of ten keeps the last digit at the place of the uncertainty.
    #[test]
    fn a_mass_reads_in_kilograms_with_the_uncertainty_of_g() {
        let earth = MassParameter::new(NOMINAL_TERRESTRIAL_MASS_PARAMETER as f32).unwrap();
        assert_eq!(written_mass(earth), "5.97217(13) × 10²⁴ kg");
        assert_eq!(written_mass(MassParameter::ZERO), "0 kg");
        let written = |kilograms| written_mass(mass_parameter_from_kilograms(kilograms).unwrap());
        assert_eq!(written(1.0), "1.000000(22) kg");
        // 9 999.997 kg stays below 10⁴ kg after the rounding of its mass parameter, by at most
        // 2⁻²⁴ relative, so only the writing to five decimals carries it into 10⁴.
        assert_eq!(written(9_999.997), "1.000000(22) × 10⁴ kg");
        assert_eq!(written(1.673_5e-27), "1.673500(37) × 10⁻²⁷ kg");
    }

    /// The hydrogen atom, 1.673 5 × 10⁻²⁷ kg, has a normal mass parameter, the electron,
    /// 9.109 × 10⁻³¹ kg, a subnormal one (ADR 0038), and 10⁻⁴⁰ kg one that rounds to zero.
    #[test]
    fn a_mass_in_kilograms_becomes_a_mass_parameter_that_the_invariant_accepts() {
        assert_eq!(
            mass_parameter_from_kilograms(0.0),
            Some(MassParameter::ZERO)
        );
        assert!(mass_parameter_from_kilograms(1.673_5e-27).is_some());
        let refused = [9.109e-31, 1e-40, 1e49, -1.0, -0.0, f64::NAN, f64::INFINITY];
        for kilograms in refused {
            assert_eq!(
                mass_parameter_from_kilograms(kilograms),
                None,
                "{kilograms:e}"
            );
        }
    }

    /// CRITERION-GRAVITY-8 (b): the masses of the Sun and of the Earth in kilograms, (GM) / G with
    /// the G of the notation page, become mass parameters with that G, then with G raised by its
    /// relative standard uncertainty, 2.2 × 10⁻⁵. The two sums of mass parameters part by
    /// 2.2 × 10⁻⁵, and the two periods of `sun-earth` that the two-body formula
    /// T = 2π √(a³ / (μ☉ + μ⊕)) gives from them, at a = 1 au, by half as much, 1.1 × 10⁻⁵: beyond
    /// TOLERANCE-PERIOD, 10⁻⁵. A mass in kilograms inside the simulation would carry that shift
    /// into every orbit with each new value of G; the simulation carries μ instead (GRAVITY-3).
    /// The bands, declared before the run: each within 1 % of 2.2 × 10⁻⁵ and of 1.1 × 10⁻⁵, which
    /// leaves room for the rounding of each mass parameter to binary32, at most 2⁻²⁴ ≈ 6 × 10⁻⁸
    /// relative.
    #[test]
    fn criterion_gravity_8_the_uncertainty_of_g_moves_the_period_of_sun_earth_beyond_its_tolerance()
    {
        const TOLERANCE_PERIOD: f64 = 1e-5;
        let raised = NEWTONIAN_CONSTANT_OF_GRAVITATION
            * (1.0 + NEWTONIAN_CONSTANT_OF_GRAVITATION_RELATIVE_STANDARD_UNCERTAINTY);
        let kilograms = [
            NOMINAL_SOLAR_MASS_PARAMETER,
            NOMINAL_TERRESTRIAL_MASS_PARAMETER,
        ]
        .map(|mass_parameter| mass_parameter / NEWTONIAN_CONSTANT_OF_GRAVITATION);
        let sum = |newtonian_constant_of_gravitation| -> f64 {
            kilograms
                .iter()
                .map(|&mass| {
                    let mass_parameter =
                        mass_parameter_with(mass, newtonian_constant_of_gravitation);
                    f64::from(mass_parameter.unwrap().cubic_metres_per_square_second())
                })
                .sum()
        };
        // An integer below 2⁵³, so exact in binary64.
        let astronomical_unit = ASTRONOMICAL_UNIT_METRES as f64;
        let period = |sum: f64| std::f64::consts::TAU * (astronomical_unit.powi(3) / sum).sqrt();
        let (first, second) = (sum(NEWTONIAN_CONSTANT_OF_GRAVITATION), sum(raised));
        let sum_shift = (second - first) / first;
        let period_shift = (period(first) - period(second)) / period(first);
        println!(
            "sums {first:.9e} and {second:.9e} m³/s², relative shift {sum_shift:.6e}; periods \
             {:.6} and {:.6} days, relative shift {period_shift:.6e}",
            period(first) / 86_400.0,
            period(second) / 86_400.0,
        );
        let within_one_percent =
            |shift: f64, expected: f64| (shift - expected).abs() <= 0.01 * expected;
        assert!(within_one_percent(sum_shift, 2.2e-5), "{sum_shift:e}");
        assert!(within_one_percent(period_shift, 1.1e-5), "{period_shift:e}");
        assert!(period_shift > TOLERANCE_PERIOD, "{period_shift:e}");
    }

    #[test]
    fn four_pans_round_the_square_come_back() {
        let viewpoint = Viewpoint::default()
            .panned(Direction::Left)
            .panned(Direction::Up)
            .panned(Direction::Right)
            .panned(Direction::Down);
        assert_eq!(viewpoint, Viewpoint::default());
    }
}
