//! Calendar dates with four-digit years, and timestamps paired with a UTC offset.
//!
//! [`CalendarDate`] is a date from 0000-01-01 through 9999-12-31. [`RecordedInstant`] pairs a
//! timestamp with the offset that determines its date, and [`ClockReading`] adds a timezone name to
//! that pair. [`local_date`] derives the date of a timestamp at an offset.
//!
//! Nothing in this module reads the host clock or timezone: every value is built from arguments.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

use crate::calendar::CalendarDate;

/// A timestamp with the UTC offset that determines its local date.
///
/// The date at that offset is from 0000-01-01 through 9999-12-31, so
/// [`local_date`](Self::local_date) cannot fail.
///
/// `==` compares the offset as well as the timestamp, so one moment recorded at two offsets gives
/// two unequal values. To compare moments, compare [`timestamp`](Self::timestamp) values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedInstant {
    timestamp: Timestamp,
    offset: Offset,
}

/// A [`RecordedInstant`] with an optional timezone name.
///
/// The name is stored as given: it can be empty, and it is not checked against the offset of the
/// instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockReading {
    instant: RecordedInstant,
    tz_name: Option<String>,
}

/// A timestamp and offset whose local date is before 0000-01-01.
///
/// [`local_date`] and [`RecordedInstant::new`] return this error. Converting a `Date` with
/// [`CalendarDate::try_from`] returns [`DateOutOfRange`](crate::calendar::DateOutOfRange)
/// instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the local date of the instant is outside 0000-01-01 to 9999-12-31")]
pub struct LocalDateOutOfRange;

/// Returns the calendar date of `timestamp` at `offset`.
///
/// # Errors
///
/// Returns [`LocalDateOutOfRange`] if that date is before 0000-01-01.
pub fn local_date(
    timestamp: Timestamp,
    offset: Offset,
) -> Result<CalendarDate, LocalDateOutOfRange> {
    CalendarDate::try_from(civil_date(timestamp, offset)).map_err(|_| LocalDateOutOfRange)
}

fn civil_date(timestamp: Timestamp, offset: Offset) -> Date {
    offset.to_datetime(timestamp).date()
}

impl RecordedInstant {
    /// Pairs `timestamp` with the `offset` at which its local date is read.
    ///
    /// # Errors
    ///
    /// Returns [`LocalDateOutOfRange`] if the date of `timestamp` at `offset` is before 0000-01-01.
    pub fn new(timestamp: Timestamp, offset: Offset) -> Result<Self, LocalDateOutOfRange> {
        local_date(timestamp, offset)?;
        Ok(Self { timestamp, offset })
    }
}

impl RecordedInstant {
    #[must_use]
    pub fn timestamp(self) -> Timestamp {
        self.timestamp
    }

    #[must_use]
    pub fn offset(self) -> Offset {
        self.offset
    }

    /// Returns the date of the timestamp at the recorded offset.
    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        // `new` rejects an instant whose local date is out of range.
        CalendarDate::from_date_in_range(civil_date(self.timestamp, self.offset))
    }
}

impl ClockReading {
    #[must_use]
    pub fn new(instant: RecordedInstant, tz_name: Option<String>) -> Self {
        Self { instant, tz_name }
    }

    #[must_use]
    pub fn instant(&self) -> RecordedInstant {
        self.instant
    }

    #[must_use]
    pub fn tz_name(&self) -> Option<&str> {
        self.tz_name.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use jiff::tz::offset;

    fn day(year: i16, month: i8, day: i8) -> CalendarDate {
        CalendarDate::try_from(date(year, month, day)).unwrap()
    }

    #[test]
    fn local_date_west_of_utc_crosses_midnight() {
        let timestamp = "2026-12-11T04:30:00Z".parse().unwrap();

        assert_eq!(local_date(timestamp, offset(-5)), Ok(day(2026, 12, 10)));
    }

    #[test]
    fn local_date_east_of_utc() {
        let timestamp = "2026-12-11T04:30:00Z".parse().unwrap();

        assert_eq!(local_date(timestamp, offset(9)), Ok(day(2026, 12, 11)));
    }

    #[test]
    fn local_date_rejects_year_before_0000() {
        let first_instant = "0000-01-01T00:00:00Z".parse().unwrap();

        assert_eq!(local_date(first_instant, Offset::UTC), Ok(day(0, 1, 1)));
        assert_eq!(
            local_date(first_instant, offset(-1)),
            Err(LocalDateOutOfRange)
        );
    }

    #[test]
    fn recorded_instant_local_date_uses_the_recorded_offset() {
        let timestamp = "2026-12-11T04:30:00Z".parse().unwrap();

        for (recorded_offset, expected) in [
            (offset(-5), day(2026, 12, 10)),
            (offset(9), day(2026, 12, 11)),
        ] {
            let instant = RecordedInstant::new(timestamp, recorded_offset).unwrap();

            assert_eq!(instant.local_date(), expected, "offset {recorded_offset}");
        }
    }

    #[test]
    fn local_date_never_passes_9999_at_the_jiff_limits() {
        assert_eq!(
            local_date(Timestamp::MAX, Offset::MAX),
            Ok(day(9999, 12, 31))
        );
        assert_eq!(
            local_date(Timestamp::MIN, Offset::MIN),
            Err(LocalDateOutOfRange)
        );
    }
}
