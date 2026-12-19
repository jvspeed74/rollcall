use std::fmt;
use std::str::FromStr;

use jiff::civil::{Date, Weekday};

use crate::calendar::Quarter;

/// A Gregorian calendar date from 0000-01-01 through 9999-12-31.
///
/// The range keeps the year at four digits, so the `YYYY-MM-DD` strings that [`fmt::Display`]
/// writes sort in date order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate(Date);

/// A `Date` that [`CalendarDate::try_from`] rejected because it is before 0000-01-01.
///
/// Holds that date. [`OffsetTimestamp::new`](crate::time::OffsetTimestamp::new) starts from a
/// timestamp and reports [`LocalDateOutOfRangeError`](crate::time::LocalDateOutOfRangeError)
/// instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the date {0} is outside 0000-01-01 to 9999-12-31")]
pub struct DateOutOfRangeError(pub Date);

/// The text that failed to parse as a [`CalendarDate`], held unmodified.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not an existing date of the form YYYY-MM-DD, written with ASCII digits")]
pub struct ParseDateError(pub String);

/// Accepts a `Date` from 0000-01-01 onward; an earlier one is returned in [`DateOutOfRangeError`].
impl TryFrom<Date> for CalendarDate {
    type Error = DateOutOfRangeError;

    fn try_from(date: Date) -> Result<Self, Self::Error> {
        // `Date` ends at 9999-12-31, so only the lower bound can be crossed.
        if date < Self::MIN.0 {
            return Err(DateOutOfRangeError(date));
        }
        Ok(Self(date))
    }
}

impl CalendarDate {
    /// 0000-01-01, the earliest `CalendarDate`.
    pub const MIN: Self = Self(Date::constant(0, 1, 1));
    /// 9999-12-31, the latest `CalendarDate`.
    pub const MAX: Self = Self(Date::constant(9999, 12, 31));

    /// Wraps `date` without checking it, so `date` must not be before [`MIN`](Self::MIN).
    pub(crate) fn from_date_in_range(date: Date) -> Self {
        Self(date)
    }

    /// Returns the calendar quarter that contains the date.
    #[must_use]
    pub fn quarter(self) -> Quarter {
        todo!()
    }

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
/// On failure, the [`ParseDateError`] holds `text` unmodified.
impl FromStr for CalendarDate {
    type Err = ParseDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Some(text)
            .filter(|text| has_date_shape(text))
            .and_then(|text| text.parse::<Date>().ok())
            .and_then(|date| Self::try_from(date).ok())
            .ok_or_else(|| ParseDateError(text.to_owned()))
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
///
/// Width, fill, alignment, and precision apply as they do to a `str`.
impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&self.0.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::QuarterNumber::{First, Fourth, Third};
    use jiff::civil::date;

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
                Err(DateOutOfRangeError(outside))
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
                Err(ParseDateError(text.to_owned())),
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
    fn try_from_needs_no_upper_bound_because_of_jiff_date_max() {
        assert_eq!(Date::MAX, CalendarDate::MAX.get());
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

    #[test]
    #[ignore = "scaffold"]
    fn quarter_agrees_with_new() {
        assert_eq!(
            day(2026, 7, 1).quarter(),
            Quarter::new(2026, Third).unwrap()
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn quarter_is_total_at_min_and_max() {
        assert_eq!(CalendarDate::MIN.quarter(), Quarter::new(0, First).unwrap());
        assert_eq!(
            CalendarDate::MAX.quarter(),
            Quarter::new(9999, Fourth).unwrap()
        );
        assert_eq!(CalendarDate::MIN.quarter().first(), CalendarDate::MIN);
        assert_eq!(CalendarDate::MAX.quarter().last(), CalendarDate::MAX);
    }
}
