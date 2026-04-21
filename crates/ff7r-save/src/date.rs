//! Conversion of the two timestamp formats found in save files to calendar dates.
//!
//! * Unix seconds (`u32`) in inventory and materia entries.
//! * .NET-style ticks (`u64`, 100 ns units since 0001-01-01 UTC) for the save date.

use std::fmt;

const TICKS_PER_SECOND: u64 = 10_000_000;
const SECONDS_PER_DAY: u64 = 86_400;
/// Ticks between 0001-01-01 and 1970-01-01.
const UNIX_EPOCH_TICKS: u64 = 621_355_968_000_000_000;

/// A UTC calendar date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTimeUtc {
    /// Year (proleptic Gregorian).
    pub year: u32,
    /// Month, 1..=12.
    pub month: u8,
    /// Day of month, 1..=31.
    pub day: u8,
    /// Hour, 0..=23.
    pub hour: u8,
    /// Minute, 0..=59.
    pub minute: u8,
    /// Second, 0..=59.
    pub second: u8,
    /// Milliseconds, 0..=999.
    pub millis: u16,
}

impl fmt::Display for DateTimeUtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

impl DateTimeUtc {
    /// Converts Unix seconds.
    #[must_use]
    pub fn from_unix_seconds(secs: u32) -> Self {
        Self::from_seconds_since_year_1(
            u64::from(secs).saturating_add(UNIX_EPOCH_TICKS / TICKS_PER_SECOND),
            0,
        )
    }

    /// Converts ticks since 0001-01-01 (100 ns units).
    #[must_use]
    pub fn from_ticks(ticks: u64) -> Self {
        let millis = (ticks % TICKS_PER_SECOND) / 10_000;
        Self::from_seconds_since_year_1(ticks / TICKS_PER_SECOND, millis)
    }

    // Bounds: `secs` is at most u64::MAX / 10^7 (about 1.8e12), so days is at most
    // about 2.2e7 and every intermediate value below stays far from u64 overflow.
    #[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
    fn from_seconds_since_year_1(secs: u64, millis: u64) -> Self {
        let days = secs / SECONDS_PER_DAY;
        let rem = secs % SECONDS_PER_DAY;
        // Hinnant's civil-from-days, shifted so that day 0 is 0000-03-01.
        let z = days + 306;
        let era = z / 146_097;
        let doe = z % 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + u64::from(month <= 2);
        Self {
            year: u32::try_from(year).unwrap_or(u32::MAX),
            month: month as u8,
            day: day as u8,
            hour: (rem / 3600) as u8,
            minute: (rem % 3600 / 60) as u8,
            second: (rem % 60) as u8,
            millis: millis as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_epoch() {
        assert_eq!(
            DateTimeUtc::from_unix_seconds(0).to_string(),
            "1970-01-01 00:00:00"
        );
    }

    #[test]
    fn unix_value_seen_in_samples() {
        assert_eq!(
            DateTimeUtc::from_unix_seconds(1_797_637_169).to_string(),
            "2026-12-18 23:39:29"
        );
    }

    #[test]
    fn leap_day() {
        assert_eq!(
            DateTimeUtc::from_unix_seconds(951_782_400).to_string(),
            "2000-02-29 00:00:00"
        );
        assert_eq!(
            DateTimeUtc::from_unix_seconds(951_868_800).to_string(),
            "2000-03-01 00:00:00"
        );
    }

    #[test]
    fn ticks_with_millis() {
        let ticks = UNIX_EPOCH_TICKS + 1_797_637_169 * TICKS_PER_SECOND + 2_120_000;
        let d = DateTimeUtc::from_ticks(ticks);
        assert_eq!(d.to_string(), "2026-12-18 23:39:29");
        assert_eq!(d.millis, 212);
    }

    #[test]
    fn year_one_and_extremes_do_not_panic() {
        assert_eq!(
            DateTimeUtc::from_ticks(0).to_string(),
            "0001-01-01 00:00:00"
        );
        let _ = DateTimeUtc::from_ticks(u64::MAX);
        let _ = DateTimeUtc::from_unix_seconds(u32::MAX);
    }
}
