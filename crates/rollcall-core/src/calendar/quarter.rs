#![expect(unused_variables, reason = "scaffold")]

use std::fmt;
use std::str::FromStr;

use crate::calendar::{CalendarDate, DateRange};

/// One of the four calendar quarters of a year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QuarterNumber {
    /// January through March.
    First,
    /// April through June.
    Second,
    /// July through September.
    Third,
    /// October through December.
    Fourth,
}

/// The text that failed to parse as a [`Quarter`], held unmodified.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a quarter of the form Q<n>::<YYYY>, written with ASCII digits, such as Q3::2026"
)]
pub struct ParseQuarterError(pub String);

/// A year that [`Quarter::new`] rejected because it is outside 0 to 9999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the year {0} is outside 0000 to 9999")]
pub struct YearOutOfRangeError(pub i16);

/// One calendar quarter of a year from 0000 to 9999.
///
/// Quarters order chronologically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quarter {
    year: i16,
    number: QuarterNumber,
}

impl Quarter {
    /// Returns the quarter of `year` with the given `number`.
    ///
    /// # Errors
    ///
    /// Returns [`YearOutOfRangeError`] if `year` is not from 0 to 9999.
    pub fn new(year: i16, number: QuarterNumber) -> Result<Self, YearOutOfRangeError> {
        if !(0..=9999).contains(&year) {
            return Err(YearOutOfRangeError(year));
        }
        Ok(Self { year, number })
    }

    #[must_use]
    pub fn year(self) -> i16 {
        self.year
    }

    #[must_use]
    pub fn number(self) -> QuarterNumber {
        self.number
    }

    /// Returns the first date of the quarter.
    #[must_use]
    pub fn first(self) -> CalendarDate {
        todo!()
    }

    /// Returns the last date of the quarter.
    #[must_use]
    pub fn last(self) -> CalendarDate {
        todo!()
    }

    /// Returns the dates of the quarter, from [`first`](Self::first) through [`last`](Self::last).
    #[must_use]
    pub fn range(self) -> DateRange {
        todo!()
    }

    /// Returns the number of dates in the quarter that are on or after `date`.
    ///
    /// `date` counts if it is in the quarter. If `date` is before the quarter, every date in the
    /// quarter counts, and if `date` is after the quarter, the result is 0.
    #[must_use]
    pub fn days_on_or_after(self, date: CalendarDate) -> u8 {
        todo!()
    }
}

/// Parses a quarter written as `Q<n>::<YYYY>`, such as `Q3::2026`.
///
/// `n` is one digit from 1 to 4, and the year is exactly four ASCII digits, from `0000` to
/// `9999`. The `Q` is uppercase, and no sign, space, or other text is accepted.
///
/// On failure, the [`ParseQuarterError`] holds `text` unmodified.
impl FromStr for Quarter {
    type Err = ParseQuarterError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.strip_prefix('Q')
            .and_then(|rest| rest.split_once("::"))
            .and_then(|(number, year)| {
                let number = match number {
                    "1" => QuarterNumber::First,
                    "2" => QuarterNumber::Second,
                    "3" => QuarterNumber::Third,
                    "4" => QuarterNumber::Fourth,
                    _ => return None,
                };
                // Integer parsing alone would also accept `+202` and `26`.
                let is_four_digits = year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit());
                let year = year.parse().ok().filter(|_| is_four_digits)?;
                Self::new(year, number).ok()
            })
            .ok_or_else(|| ParseQuarterError(text.to_owned()))
    }
}

/// Writes the quarter as `Q<n>::<YYYY>`, the form that [`FromStr`] reads, such as `Q1::0012`.
impl fmt::Display for Quarter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use QuarterNumber::{First, Fourth, Second, Third};

    fn quarter(year: i16, number: QuarterNumber) -> Quarter {
        Quarter::new(year, number).unwrap()
    }

    #[test]
    fn new_accepts_only_years_0000_to_9999() {
        for year in [0, 2026, 9999] {
            assert!(Quarter::new(year, First).is_ok(), "year {year}");
        }
        for year in [-1, 10_000, i16::MIN, i16::MAX] {
            assert_eq!(
                Quarter::new(year, First),
                Err(YearOutOfRangeError(year)),
                "year {year}"
            );
        }
    }

    #[test]
    fn from_str_accepts_the_number_and_a_four_digit_year() {
        for (text, expected) in [
            ("Q3::2026", quarter(2026, Third)),
            ("Q2::2012", quarter(2012, Second)),
            ("Q1::0000", quarter(0, First)),
            ("Q4::9999", quarter(9999, Fourth)),
        ] {
            assert_eq!(text.parse(), Ok(expected), "input {text:?}");
        }
    }

    #[test]
    fn from_str_rejects_every_other_form() {
        for text in [
            "",
            "Q0::2028",
            "Q-1::2027",
            "Q5::2021",
            "Q4::20222",
            "Q3::202",
            "Q3::26",
            "Q03::2026",
            "Q::2026",
            "q3::2026",
            "Q3:2026",
            "Q3::+2026",
            "Q3::2026 ",
            " Q3::2026",
            "Q3::\u{FF12}\u{FF10}\u{FF12}\u{FF16}",
        ] {
            assert_eq!(
                text.parse::<Quarter>(),
                Err(ParseQuarterError(text.to_owned())),
                "input {text:?}"
            );
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn display_writes_the_form_that_from_str_reads() {
        assert_eq!(quarter(2026, Third).to_string(), "Q3::2026");
        assert_eq!(quarter(12, First).to_string(), "Q1::0012");
        assert_eq!(quarter(0, Fourth).to_string(), "Q4::0000");
    }

    #[test]
    #[ignore = "scaffold"]
    fn display_round_trips_through_from_str_for_every_quarter() {
        for year in 0..=9999 {
            for number in [First, Second, Third, Fourth] {
                let original = quarter(year, number);
                assert_eq!(original.to_string().parse(), Ok(original), "{original:?}");
            }
        }
    }
}
