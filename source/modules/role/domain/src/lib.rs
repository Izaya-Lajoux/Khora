//! The domain of the roles: the session that binds a player to a universe, and its pace.

use shared_kernel::Date;

/// The duration of the timeline that elapses per second of wall-clock time, in nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub nanoseconds_per_second: u64,
}

impl Pace {
    /// One day of the timeline per second, the pace at which a session starts.
    pub const ONE_DAY_PER_SECOND: Self = Self {
        nanoseconds_per_second: 86_400 * NANOSECONDS_PER_SECOND,
    };
}

const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;

/// A reading of the monotonic clock of the host: the time elapsed since the clock started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reading {
    pub nanoseconds: u64,
}

/// Why a session refused a reading of its clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockFault {
    /// The reading comes before the previous one, which a monotonic clock never gives.
    Backwards,
}

/// A session of a watcher, the player with no role: its one clock (CLOCK-2), its pause and its
/// pace (PACE-3). It decides the date that the universe owes; the simulation reaches it.
///
/// The date owed follows from the time that the clock measured while the universe ran, times
/// the pace, from the start of the current pace: exact in integers, so that no rounding piles
/// up across readings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    unit_nanoseconds: u64,
    pace: Pace,
    paused: bool,
    /// The last reading of the clock, once one arrived.
    last_reading: Option<Reading>,
    /// The date owed when the current pace started.
    date_at_pace: Date,
    /// The time that the clock measured while the universe ran, since the current pace started.
    running_since_pace: u64,
}

impl Session {
    /// A session on a universe at its date, whose dates count units of that length.
    pub const fn new(date: Date, unit_nanoseconds: u64) -> Self {
        Self {
            unit_nanoseconds,
            pace: Pace::ONE_DAY_PER_SECOND,
            paused: false,
            last_reading: None,
            date_at_pace: date,
            running_since_pace: 0,
        }
    }

    pub const fn pace(&self) -> Pace {
        self.pace
    }

    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    /// Takes a reading of the clock, and tells the date that the universe owes. The time from the
    /// previous reading counts only while the universe runs (PACE-6); the first reading only
    /// sets where the clock stands.
    pub fn read_clock(&mut self, reading: Reading) -> Result<Date, ClockFault> {
        if let Some(last) = self.last_reading {
            let elapsed = reading
                .nanoseconds
                .checked_sub(last.nanoseconds)
                .ok_or(ClockFault::Backwards)?;
            if !self.paused {
                self.running_since_pace += elapsed;
            }
        }
        self.last_reading = Some(reading);
        Ok(self.date_owed())
    }

    /// The date that the time measured while the universe ran makes it owe.
    pub fn date_owed(&self) -> Date {
        let timeline_nanoseconds = u128::from(self.running_since_pace)
            * u128::from(self.pace.nanoseconds_per_second)
            / u128::from(NANOSECONDS_PER_SECOND);
        let units = timeline_nanoseconds / u128::from(self.unit_nanoseconds);
        Date {
            units: self
                .date_at_pace
                .units
                .saturating_add(i64::try_from(units).unwrap_or(i64::MAX)),
        }
    }

    pub const fn pause(&mut self) {
        self.paused = true;
    }

    pub const fn resume(&mut self) {
        self.paused = false;
    }

    /// Changes the pace from the date already owed, which the change leaves as it is.
    pub fn set_pace(&mut self, pace: Pace) {
        self.date_at_pace = self.date_owed();
        self.running_since_pace = 0;
        self.pace = pace;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: u64 = NANOSECONDS_PER_SECOND;

    fn reading(seconds: u64) -> Reading {
        Reading {
            nanoseconds: seconds * SECOND,
        }
    }

    #[test]
    fn the_date_owed_is_the_time_run_times_the_pace() {
        let mut session = Session::new(Date { units: 0 }, SECOND);
        assert_eq!(session.read_clock(reading(5)), Ok(Date { units: 0 }));
        assert_eq!(
            session.read_clock(reading(7)),
            Ok(Date { units: 2 * 86_400 })
        );
        session.pause();
        assert_eq!(
            session.read_clock(reading(9)),
            Ok(Date { units: 2 * 86_400 })
        );
        session.resume();
        assert_eq!(
            session.read_clock(reading(10)),
            Ok(Date { units: 3 * 86_400 })
        );
        session.set_pace(Pace {
            nanoseconds_per_second: SECOND,
        });
        assert_eq!(
            session.read_clock(reading(12)),
            Ok(Date {
                units: 3 * 86_400 + 2
            })
        );
        assert_eq!(session.read_clock(reading(11)), Err(ClockFault::Backwards));
    }
}
