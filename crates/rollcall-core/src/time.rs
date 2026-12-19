//! Calendar dates with four-digit years, and timestamps paired with a UTC offset.
//!
//! [`CalendarDate`] is a date from 0000-01-01 through 9999-12-31. [`RecordedInstant`] pairs a
//! timestamp with the offset that determines its date, and [`ClockReading`] adds a timezone name to
//! that pair. [`local_date`] derives the date of a timestamp at an offset.
//!
//! Nothing in this module reads the host clock or timezone: every value is built from arguments.

use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use jiff::civil::{Date, Weekday};
use jiff::tz::Offset;

/// A Gregorian calendar date from 0000-01-01 through 9999-12-31.
///
/// The range keeps the year at four digits, so the `YYYY-MM-DD` strings that [`fmt::Display`]
/// writes sort in date order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate(Date);

/// A `Date` that [`CalendarDate::try_from`] rejected because it is before 0000-01-01.
///
/// Holds that date. [`local_date`] and [`RecordedInstant::new`] start from a timestamp and report
/// [`LocalDateOutOfRange`] instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the date {0} is outside 0000-01-01 to 9999-12-31")]
pub struct DateOutOfRange(pub Date);

/// The text that failed to parse as a [`CalendarDate`], held unmodified.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not an existing date of the form YYYY-MM-DD, written with ASCII digits")]
pub struct InvalidDate(pub String);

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
/// [`CalendarDate::try_from`] returns [`DateOutOfRange`] instead.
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

/// Accepts a `Date` from 0000-01-01 onward; an earlier one is returned in [`DateOutOfRange`].
impl TryFrom<Date> for CalendarDate {
    type Error = DateOutOfRange;

    fn try_from(date: Date) -> Result<Self, Self::Error> {
        // `Date` ends at 9999-12-31, so only the lower bound can be crossed.
        if date.year() < 0 {
            return Err(DateOutOfRange(date));
        }
        Ok(Self(date))
    }
}

impl CalendarDate {
    #[must_use]
    pub fn get(self) -> Date {
        self.0
    }

    /// Returns `true` if the date is a Saturday or a Sunday.
    #[must_use]
    pub fn is_weekend(self) -> bool {
        matches!(self.0.weekday(), Weekday::Saturday | Weekday::Sunday)
    }
}

/// Parses a date written `YYYY-MM-DD`, such as `2026-12-11`.
///
/// The year is exactly four ASCII digits, from `0000` to `9999`, and the month and the day are
/// exactly two ASCII digits each. The date must exist, and no sign, space, time, or time zone is
/// accepted.
///
/// On failure, the [`InvalidDate`] holds `text` unmodified.
impl FromStr for CalendarDate {
    type Err = InvalidDate;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Some(text)
            .filter(|text| has_date_shape(text))
            .and_then(|text| text.parse::<Date>().ok())
            .and_then(|date| Self::try_from(date).ok())
            .ok_or_else(|| InvalidDate(text.to_owned()))
    }
}

// `Date`'s parser also accepts other forms, such as `20261211` and `2026-12-11T00:00`, so the shape
// is checked before parsing.
fn has_date_shape(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(index, byte)| match index {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

/// Writes the date as `YYYY-MM-DD`, the form that [`FromStr`] reads, such as `0001-02-03`.
impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&self.0.to_string())
    }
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
        CalendarDate(civil_date(self.timestamp, self.offset))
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
    fn calendar_date_try_from_rejects_outside_0000_9999() {
        for inside in [date(0, 1, 1), date(9999, 12, 31)] {
            assert_eq!(
                CalendarDate::try_from(inside).map(CalendarDate::get),
                Ok(inside)
            );
        }
        for outside in [date(-1, 12, 31), Date::MIN] {
            assert_eq!(
                CalendarDate::try_from(outside),
                Err(DateOutOfRange(outside))
            );
        }
    }

    #[test]
    fn from_str_accepts_only_yyyy_mm_dd() {
        for (text, expected) in [
            ("2026-12-11", day(2026, 12, 11)),
            ("0000-01-01", day(0, 1, 1)),
            ("9999-12-31", day(9999, 12, 31)),
        ] {
            assert_eq!(text.parse(), Ok(expected), "input {text:?}");
        }
        for text in [
            "",
            " 2026-12-11",
            "2026-1-1",
            "26-12-11",
            "20261211",
            "+002026-12-11",
            "2026-12-11T00:00",
            "2026-12-11T23:30:00-05:00",
            "2026-12-11 12:00",
            "2026-12-11[Europe/Paris]",
            "-000001-12-31",
            "+010000-01-01",
            "2026-02-30",
            "\u{FF12}\u{FF10}\u{FF12}\u{FF16}-\u{FF11}\u{FF12}-\u{FF11}\u{FF11}",
        ] {
            assert_eq!(
                text.parse::<CalendarDate>(),
                Err(InvalidDate(text.to_owned())),
                "input {text:?}"
            );
        }
    }

    #[test]
    fn display_writes_yyyy_mm_dd() {
        for (calendar_date, expected) in [
            (day(2026, 12, 11), "2026-12-11"),
            (day(1, 2, 3), "0001-02-03"),
            (day(0, 1, 1), "0000-01-01"),
            (day(9999, 12, 31), "9999-12-31"),
        ] {
            assert_eq!(calendar_date.to_string(), expected);
        }
    }

    #[test]
    fn display_pads_to_the_requested_width() {
        let calendar_date = day(2026, 12, 11);

        assert_eq!(format!("[{calendar_date:>12}]"), "[  2026-12-11]");
        assert_eq!(format!("[{calendar_date:-<12}]"), "[2026-12-11--]");
    }

    #[test]
    fn display_round_trips_through_from_str() {
        for calendar_date in [
            day(0, 1, 1),
            day(1, 2, 3),
            day(2024, 2, 29),
            day(9999, 12, 31),
        ] {
            assert_eq!(calendar_date.to_string().parse(), Ok(calendar_date));
        }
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
    fn try_from_needs_no_upper_bound_because_of_jiff_date_max() {
        assert_eq!(Date::MAX, date(9999, 12, 31));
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

    #[test]
    fn is_weekend_is_true_only_for_saturday_and_sunday() {
        // 2026-12-11 is a Friday.
        for (day_of_month, expected) in [
            (11, false),
            (12, true),
            (13, true),
            (14, false),
            (15, false),
            (16, false),
            (17, false),
        ] {
            assert_eq!(
                day(2026, 12, day_of_month).is_weekend(),
                expected,
                "December {day_of_month}"
            );
        }
    }
}
