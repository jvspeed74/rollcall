#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate(Date);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the date {0} is outside 0000-01-01 to 9999-12-31")]
pub struct DateOutOfRange(pub Date);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a date of the form YYYY-MM-DD, written with ASCII digits")]
pub struct InvalidDate(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedInstant {
    timestamp: Timestamp,
    offset: Offset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZoneName(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockReading {
    instant: RecordedInstant,
    tz_name: Option<TimeZoneName>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the local date of the instant is outside 0000-01-01 to 9999-12-31")]
pub struct InstantOutOfRange;

pub fn local_date(timestamp: Timestamp, offset: Offset) -> Result<CalendarDate, InstantOutOfRange> {
    todo!()
}

impl TryFrom<Date> for CalendarDate {
    type Error = DateOutOfRange;

    fn try_from(date: Date) -> Result<Self, Self::Error> {
        todo!()
    }
}

impl CalendarDate {
    #[must_use]
    pub fn get(self) -> Date {
        self.0
    }

    #[must_use]
    pub fn is_weekend(self) -> bool {
        todo!()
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
        todo!()
    }
}

/// Writes the date as `YYYY-MM-DD`, the form that [`FromStr`] reads, such as `0001-02-03`.
impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl RecordedInstant {
    pub fn new(timestamp: Timestamp, offset: Offset) -> Result<Self, InstantOutOfRange> {
        todo!()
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

    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        todo!()
    }
}

impl TimeZoneName {
    #[must_use]
    pub fn new(name: String) -> Option<Self> {
        todo!()
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TimeZoneName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl ClockReading {
    #[must_use]
    pub fn new(instant: RecordedInstant, tz_name: Option<TimeZoneName>) -> Self {
        todo!()
    }

    #[must_use]
    pub fn instant(&self) -> RecordedInstant {
        self.instant
    }

    #[must_use]
    pub fn tz_name(&self) -> Option<&TimeZoneName> {
        self.tz_name.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn day(year: i16, month: i8, day: i8) -> CalendarDate {
        CalendarDate::try_from(date(year, month, day)).unwrap()
    }

    #[test]
    #[ignore = "scaffold"]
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
    #[ignore = "scaffold"]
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
    #[ignore = "scaffold"]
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
    #[ignore = "scaffold"]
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
}
