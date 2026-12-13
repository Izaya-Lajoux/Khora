//! The domain of the presentation: the viewpoint of the player, and how a view writes dates and
//! paces.

use shared_kernel::Date;

/// One step of a pan: the astronomical unit, exact in metres since the IAU 2012 Resolution B2:
/// <https://www.iau.org/static/resolutions/IAU2012_English.pdf>
pub const PAN_STEP_METRES: i64 = 149_597_870_700;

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
