//! The domain of the presentation: the viewpoint of the player, how a view writes dates, paces,
//! masses and distances, how a mass in kilograms becomes a mass parameter, the universes that a
//! player starts, how an exact position becomes metres for display, how a trail joins its points,
//! and how a view frames them for the graphics card.
//!
//! The simulation and the role carry the mass of a body as its mass parameter μ = G m, and this
//! domain alone holds G, so that the uncertainty of G reaches what a player reads and never an
//! orbit: GRAVITY-3 and ADR 0038.

use shared_kernel::{Date, ExactPosition, MassParameter, PersistentIdentifier};
use std::collections::BTreeMap;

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

/// The nominal mass parameters of the Sun and of the Earth, in m³ s⁻², exact: IAU 2015
/// Resolution B3,
/// <https://www.iau.org/common/Uploaded%20files/IAUGA2015-Resolution-B3-recommended-nominal-conversion.pdf>.
pub const NOMINAL_SOLAR_MASS_PARAMETER: f64 = 1.327_124_4e20;
pub const NOMINAL_TERRESTRIAL_MASS_PARAMETER: f64 = 3.986_004e14;

/// A universe of two bodies, as the player asks for it: the recipe in exact numbers, so that no
/// value that the presentation rounds enters the simulation (POSITION-3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoBody {
    pub primary: MassParameter,
    pub secondary: MassParameter,
    pub semi_major_axis_metres: u64,
    pub eccentricity_millionths: u32,
    pub seed: u64,
}

/// `two-body-eccentric` of documentation/reference/test-strategy/fixtures.md: the Sun and the
/// Earth by their nominal mass parameters, each rounded to nearest binary32, on an orbit of
/// semi-major axis 1 au and eccentricity 0.6, with the seed of the fixtures, 137.
pub const fn two_body_eccentric() -> TwoBody {
    TWO_BODY_ECCENTRIC
}

/// The recipe of `two_body_eccentric`, evaluated when the crate compiles: a nominal mass
/// parameter that the kernel refused would stop the build, never the program.
const TWO_BODY_ECCENTRIC: TwoBody = TwoBody {
    primary: nominal(NOMINAL_SOLAR_MASS_PARAMETER),
    secondary: nominal(NOMINAL_TERRESTRIAL_MASS_PARAMETER),
    semi_major_axis_metres: ASTRONOMICAL_UNIT_METRES.unsigned_abs(),
    eccentricity_millionths: 600_000,
    seed: 137,
};

/// The nominal mass parameter `value` in m³ s⁻², rounded to nearest binary32: `as` rounds to
/// nearest, ties to even, <https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast>.
const fn nominal(value: f64) -> MassParameter {
    match MassParameter::new(value as f32) {
        Some(mass_parameter) => mass_parameter,
        None => panic!("a nominal mass parameter rounds to a normal binary32"),
    }
}

/// A position for display: metres from an anchor, along the axes of their frame. It rounds the
/// exact position once, here, and never goes back: it has no constructor but `to_metres`, and
/// nothing turns it into an exact position, so no value of a view enters a computation of the
/// simulation (POSITION-3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayPosition {
    metres: [f64; 3],
}

impl DisplayPosition {
    /// The metres from the anchor, on each axis of the frame.
    pub const fn metres(self) -> [f64; 3] {
        self.metres
    }

    /// The distance from the anchor, in metres.
    pub fn distance_metres(self) -> f64 {
        let [x, y, z] = self.metres;
        x.hypot(y).hypot(z)
    }
}

/// The levels of the octree of a frame: 21 bits of index on each of three axes.
const LEVELS: u32 = 21;

/// The index on one axis of a cell code: every third bit of `code`, from the lowest, gathered
/// into 21 bits, as the simulation interleaves them, x in the lowest bit, then y, then z (Baert,
/// 2013, Morton encoding/decoding through bit interleaving,
/// <https://www.forceflow.be/2013/10/07/morton-encodingdecoding-through-bit-interleaving-implementations/>).
fn cell_index(code: u64, axis: u32) -> i64 {
    (0..LEVELS)
        .map(|level| ((code >> (3 * level + axis)) & 1) << level)
        .sum::<u64>() as i64
}

/// The position `position` in metres from `anchor`, or `None` when the two lie in different
/// frames, or in frames of different leaf edges: the presentation does not yet chain frames.
///
/// The cells part in integers, exactly, and the offsets part in binary64, exactly, since both
/// offsets are binary32 in [0, 1); their sum rounds once, and the power of two of the leaf edge
/// scales it exactly. The difference comes first, so the distance between two bodies far from
/// the origin keeps the bits that their coordinates would lose (Ishiyama, Fukushige and Makino,
/// 2009, <https://arxiv.org/abs/0910.0121>).
pub fn to_metres(position: ExactPosition, anchor: ExactPosition) -> Option<DisplayPosition> {
    if position.frame() != anchor.frame()
        || position.leaf_edge_exponent() != anchor.leaf_edge_exponent()
    {
        return None;
    }
    // 2^exponent from its bits, for the exponents of a normal binary64.
    let exponent = position.leaf_edge_exponent();
    let edge = (-1022..=1023)
        .contains(&exponent)
        .then(|| f64::from_bits(((exponent + 1023) as u64) << 52))?;
    let (to, from) = (position.offset_bits(), anchor.offset_bits());
    let metres = std::array::from_fn(|axis| {
        let cells = cell_index(position.cell_code(), axis as u32)
            - cell_index(anchor.cell_code(), axis as u32);
        let offsets = f64::from(f32::from_bits(to[axis])) - f64::from(f32::from_bits(from[axis]));
        (cells as f64 + offsets) * edge
    });
    Some(DisplayPosition { metres })
}

/// One body in one row of the trail, at its exact position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailPoint {
    pub identifier: PersistentIdentifier,
    pub position: ExactPosition,
    /// Two points of a body join only within one segment (OBSERVATION-8).
    pub segment: u64,
}

/// One line of the trail: the points of one body in one segment, in metres from the anchor, from
/// the oldest.
#[derive(Clone, Debug, PartialEq)]
pub struct TrailLine {
    pub identifier: PersistentIdentifier,
    pub points: Vec<DisplayPosition>,
}

/// The lines that join the points of a trail, given row after row from the oldest: one line for
/// each run of points of one body in one segment, in metres from `anchor`. A point that `to_metres`
/// cannot place, in another frame than the anchor, ends the line of its body there, so that no
/// line crosses what the presentation cannot place; a line of fewer than two points draws nothing
/// and is left out.
pub fn trail_lines(points: &[TrailPoint], anchor: ExactPosition) -> Vec<TrailLine> {
    // The lines of each body and segment, in the sequence of the identifiers, then of the
    // segments, which grow at each event (OBSERVATION-8).
    let mut lines: BTreeMap<(PersistentIdentifier, u64), Vec<Vec<DisplayPosition>>> =
        BTreeMap::new();
    for point in points {
        let runs = lines
            .entry((point.identifier, point.segment))
            .or_insert_with(|| vec![Vec::new()]);
        match (to_metres(point.position, anchor), runs.last_mut()) {
            (Some(display), Some(run)) => run.push(display),
            (None, Some(run)) if !run.is_empty() => runs.push(Vec::new()),
            (Some(_) | None, _) => {}
        }
    }
    lines
        .into_iter()
        .flat_map(|((identifier, _), runs)| {
            runs.into_iter()
                .filter(|points| points.len() >= 2)
                .map(move |points| TrailLine { identifier, points })
        })
        .collect()
}

/// How far from the centre a framed scene reaches: its farthest point lies at 0.9 of the half side
/// of the view, so that a body drawn there stays whole.
const FRAMING_REACH: f64 = 0.9;

/// The framing of a view: the plane of the frame, east along its first axis and north along its
/// second, seen from its third, centred on the anchor of the positions and scaled so that every
/// position framed lies in the square [-1, 1]² of the view. Orthographic: the third axis of a
/// position draws nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Framing {
    metres_per_unit: f64,
}

impl Framing {
    /// The framing that fits every position of `positions` within its reach. With no position, or
    /// with every position on the anchor, the half side of the view spans one astronomical unit.
    pub fn fitting(positions: impl IntoIterator<Item = DisplayPosition>) -> Self {
        let extent = positions
            .into_iter()
            .flat_map(|position| {
                let [east, north, _] = position.metres();
                [east.abs(), north.abs()]
            })
            .filter(|metres| metres.is_finite())
            .fold(0.0, f64::max);
        let half_side = if extent > 0.0 {
            extent / FRAMING_REACH
        } else {
            ASTRONOMICAL_UNIT_METRES as f64
        };
        Self {
            metres_per_unit: half_side,
        }
    }

    /// The metres that one unit of the view spans: the half side of the view.
    pub const fn metres_per_unit(self) -> f64 {
        self.metres_per_unit
    }

    /// The position in the space of the view, east then north, in binary32 for the graphics card.
    /// The division and the rounding to nearest binary32 are the only roundings of the position
    /// after `to_metres`, and nothing turns the result back into a position (POSITION-3). The cast
    /// rounds to nearest, ties to even:
    /// <https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast>.
    pub fn place(self, position: DisplayPosition) -> [f32; 2] {
        let [east, north, _] = position.metres();
        [
            (east / self.metres_per_unit) as f32,
            (north / self.metres_per_unit) as f32,
        ]
    }
}

/// A distance for the player: in astronomical units from a thousandth of one, to six decimals,
/// `0.400000 au`; in kilometres below, to three, `1234.567 km`.
pub fn written_distance(metres: f64) -> String {
    let astronomical_units = metres / ASTRONOMICAL_UNIT_METRES as f64;
    if astronomical_units >= 1e-3 {
        format!("{astronomical_units:.6} au")
    } else {
        format!("{:.3} km", metres / 1_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_kernel::PersistentIdentifier;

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

    fn exact(code: u64, offsets: [f32; 3]) -> ExactPosition {
        let frame = PersistentIdentifier { number: 3 };
        ExactPosition::new(frame, 20, code, offsets.map(f32::to_bits)).unwrap()
    }

    /// The Morton code of indices (x, y, z): x in every third bit from bit 0, y from bit 1, z
    /// from bit 2.
    fn code([x, y, z]: [u64; 3]) -> u64 {
        (0..21)
            .map(|level| {
                ((x >> level) & 1) << (3 * level)
                    | ((y >> level) & 1) << (3 * level + 1)
                    | ((z >> level) & 1) << (3 * level + 2)
            })
            .sum()
    }

    /// A body 3 cells and a half east, 1 cell north and 2 cells below its anchor, in a frame of
    /// leaf edge 2²⁰ m, lies (3.5, 1, −2) × 2²⁰ m from it, exactly, near the last cell of an axis,
    /// where the high bits of the code count.
    #[test]
    fn an_exact_position_becomes_metres_from_its_anchor() {
        let anchor = exact(code([2_097_147, 10, 12]), [0.25, 0.0, 0.5]);
        let body = exact(code([2_097_150, 11, 10]), [0.75, 0.0, 0.5]);
        let edge = f64::from(1 << 20);
        let metres = to_metres(body, anchor).unwrap().metres();
        assert_eq!(metres, [3.5 * edge, edge, -2.0 * edge]);
        let shifted = to_metres(anchor, anchor).unwrap();
        assert_eq!(shifted.distance_metres(), 0.0);
    }

    /// Two frames, or two leaf edges, give no distance: the presentation does not chain frames.
    #[test]
    fn positions_in_different_frames_give_no_metres() {
        let anchor = exact(0, [0.0; 3]);
        let elsewhere =
            ExactPosition::new(PersistentIdentifier { number: 4 }, 20, 0, [0; 3]).unwrap();
        let coarser =
            ExactPosition::new(PersistentIdentifier { number: 3 }, 21, 0, [0; 3]).unwrap();
        assert_eq!(to_metres(elsewhere, anchor), None);
        assert_eq!(to_metres(coarser, anchor), None);
    }

    fn trail_point(number: u64, segment: u64, position: ExactPosition) -> TrailPoint {
        TrailPoint {
            identifier: PersistentIdentifier { number },
            position,
            segment,
        }
    }

    /// OBSERVATION-8: three rows of two bodies, given row after row. Body 2 joins its three points
    /// into one line; body 5 changes segment at the third row, so its line ends at the second, and
    /// its lone point of the new segment draws nothing; body 7, in another frame at its second
    /// row, has no line across that row. Each point lies in metres from the anchor.
    #[test]
    fn a_trail_joins_the_points_of_a_body_within_one_segment() {
        let anchor = exact(code([100, 100, 100]), [0.0; 3]);
        let edge = f64::from(1 << 20);
        let at = |x: u64| exact(code([100 + x, 100, 100]), [0.0; 3]);
        let elsewhere = ExactPosition::new(PersistentIdentifier { number: 4 }, 20, 0, [0; 3]);
        let points = [
            trail_point(5, 0, at(10)),
            trail_point(2, 0, at(1)),
            trail_point(7, 0, at(20)),
            trail_point(2, 0, at(2)),
            trail_point(5, 0, at(11)),
            trail_point(7, 0, elsewhere.unwrap()),
            trail_point(2, 0, at(3)),
            trail_point(5, 1, at(12)),
            trail_point(7, 0, at(22)),
        ];
        let lines: Vec<(u64, Vec<f64>)> = trail_lines(&points, anchor)
            .into_iter()
            .map(|line| {
                let east = line.points.iter().map(|point| point.metres()[0] / edge);
                (line.identifier.number, east.collect())
            })
            .collect();
        assert_eq!(
            lines,
            [(2, vec![1.0, 2.0, 3.0]), (5, vec![10.0, 11.0])],
            "body 7 keeps no line of a single point on either side of its other frame"
        );
    }

    /// The farthest position, on either axis of the plane, lies at 0.9 of the half side of the
    /// view; the third axis does not count; a scene with every body on its anchor spans 1 au.
    #[test]
    fn a_framing_fits_the_farthest_position_within_its_margin() {
        let anchor = exact(code([1_000, 1_000, 1_000]), [0.0; 3]);
        let edge = f64::from(1 << 20);
        let east = to_metres(exact(code([1_009, 1_000, 1_000]), [0.0; 3]), anchor).unwrap();
        let south = to_metres(exact(code([1_000, 997, 1_000]), [0.0; 3]), anchor).unwrap();
        let above = to_metres(exact(code([1_000, 1_000, 1_500]), [0.0; 3]), anchor).unwrap();
        let framing = Framing::fitting([east, south, above]);
        assert_eq!(framing.metres_per_unit(), 9.0 * edge / 0.9);
        assert_eq!(framing.place(east), [0.9, 0.0]);
        assert_eq!(framing.place(south), [0.0, -0.3]);
        assert_eq!(framing.place(above), [0.0, 0.0]);
        let alone = to_metres(anchor, anchor).unwrap();
        assert_eq!(
            Framing::fitting([alone]).metres_per_unit(),
            ASTRONOMICAL_UNIT_METRES as f64
        );
    }

    #[test]
    fn a_distance_reads_in_astronomical_units_or_below_in_kilometres() {
        assert_eq!(written_distance(0.4 * 149_597_870_700.0), "0.400000 au");
        assert_eq!(written_distance(1_234_567.0), "1234.567 km");
    }

    /// The recipe of `two-body-eccentric` holds the numbers of the fixture.
    #[test]
    fn two_body_eccentric_holds_the_numbers_of_its_fixture() {
        let recipe = two_body_eccentric();
        assert_eq!(recipe.semi_major_axis_metres, 149_597_870_700);
        assert_eq!(recipe.eccentricity_millionths, 600_000);
        assert_eq!(
            recipe.secondary.cubic_metres_per_square_second(),
            3.986_004e14_f32
        );
    }
}
