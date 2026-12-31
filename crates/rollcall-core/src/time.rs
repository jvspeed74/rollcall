//! Timestamps paired with the UTC offset that determines their local date.
//!
//! [`OffsetTimestamp`] pairs a timestamp with an offset, and its
//! [`local_date`](OffsetTimestamp::local_date) is a [`CalendarDate`]. [`ClockReading`] adds an
//! optional timezone name to that pair.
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
pub struct OffsetTimestamp {
    timestamp: Timestamp,
    offset: Offset,
}

/// An [`OffsetTimestamp`] with an optional timezone name.
///
/// The name is stored as given: it can be empty, and it is not checked against the offset of
/// [`at`](Self::at).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockReading {
    at: OffsetTimestamp,
    timezone_name: Option<String>,
}

/// A timestamp and offset whose local date is before 0000-01-01.
///
/// [`OffsetTimestamp::new`] returns this error. Converting a `Date` with [`CalendarDate::try_from`]
/// returns [`DateOutOfRangeError`](crate::calendar::DateOutOfRangeError) instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the local date of the instant is outside 0000-01-01 to 9999-12-31")]
pub struct LocalDateOutOfRangeError;

impl OffsetTimestamp {
    /// Pairs `timestamp` with the `offset` at which its local date is read.
    ///
    /// # Errors
    ///
    /// Returns [`LocalDateOutOfRangeError`] if the date of `timestamp` at `offset` is before
    /// 0000-01-01.
    pub fn new(timestamp: Timestamp, offset: Offset) -> Result<Self, LocalDateOutOfRangeError> {
        let candidate = Self { timestamp, offset };
        CalendarDate::try_from(candidate.civil_date()).map_err(|_| LocalDateOutOfRangeError)?;
        Ok(candidate)
    }
}

impl OffsetTimestamp {
    #[must_use]
    pub fn timestamp(self) -> Timestamp {
        self.timestamp
    }

    #[must_use]
    pub fn offset(self) -> Offset {
        self.offset
    }

    /// Returns the date of the timestamp at [`offset`](Self::offset).
    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        // `new` rejects an instant whose local date is out of range.
        CalendarDate::from_date_in_range(self.civil_date())
    }

    fn civil_date(self) -> Date {
        self.offset.to_datetime(self.timestamp).date()
    }
}

impl ClockReading {
    #[must_use]
    pub fn new(at: OffsetTimestamp, timezone_name: Option<String>) -> Self {
        Self { at, timezone_name }
    }

    /// Returns the timestamp read from the clock, with its offset.
    #[must_use]
    pub fn at(&self) -> OffsetTimestamp {
        self.at
    }

    /// Returns the timezone name, or `None` if the host supplied none.
    ///
    /// The name is an IANA identifier.
    // FIXME: Nothing makes the name an IANA identifier: `new` stores any string, even an empty one.
    // Delete that sentence, or make `new` reject every other name.
    #[must_use]
    pub fn timezone_name(&self) -> Option<&str> {
        self.timezone_name.as_deref()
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
        let instant = OffsetTimestamp::new(timestamp, offset(-5)).unwrap();

        assert_eq!(instant.local_date(), day(2026, 12, 10));
    }

    #[test]
    fn local_date_east_of_utc() {
        let timestamp = "2026-12-11T04:30:00Z".parse().unwrap();
        let instant = OffsetTimestamp::new(timestamp, offset(9)).unwrap();

        assert_eq!(instant.local_date(), day(2026, 12, 11));
    }

    #[test]
    fn new_rejects_year_before_0000() {
        let first_instant = "0000-01-01T00:00:00Z".parse().unwrap();

        assert_eq!(
            OffsetTimestamp::new(first_instant, Offset::UTC).map(OffsetTimestamp::local_date),
            Ok(day(0, 1, 1))
        );
        assert_eq!(
            OffsetTimestamp::new(first_instant, offset(-1)),
            Err(LocalDateOutOfRangeError)
        );
    }

    #[test]
    fn new_never_passes_9999_at_the_jiff_limits() {
        assert_eq!(
            OffsetTimestamp::new(Timestamp::MAX, Offset::MAX).map(OffsetTimestamp::local_date),
            Ok(day(9999, 12, 31))
        );
        assert_eq!(
            OffsetTimestamp::new(Timestamp::MIN, Offset::MIN),
            Err(LocalDateOutOfRangeError)
        );
    }
}
