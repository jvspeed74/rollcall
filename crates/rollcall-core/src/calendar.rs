//! Gregorian calendar dates, date ranges, and quarters.
//!
//! [`CalendarDate`] is a date from 0000-01-01 through 9999-12-31, the type that ranges and quarters
//! are made of. A [`DateRange`] is a run of consecutive dates that includes both of its ends. A
//! [`Quarter`] is one of the four calendar quarters of a year: [`Quarter::range`] gives its dates,
//! and [`CalendarDate::quarter`] finds the quarter of a date.
//!
//! [`OffsetTimestamp::local_date`](crate::time::OffsetTimestamp::local_date) turns a timestamp and
//! offset into a `CalendarDate`. Nothing in this module converts a date back to a timestamp.

#![expect(unused_variables, reason = "scaffold")]

mod date;
mod quarter;

pub use date::{CalendarDate, DateOutOfRangeError, ParseDateError};
pub use quarter::{ParseQuarterError, Quarter, QuarterNumber, YearOutOfRangeError};

/// A range of consecutive dates, from [`first`](Self::first) through [`last`](Self::last).
///
/// Both ends are in the range, and `first` is not after `last`, so a range holds at least one date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: CalendarDate,
    last: CalendarDate,
}

/// The two dates that [`DateRange::new`] rejected because `last` is before `first`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the range from {first} to {last} is inverted")]
pub struct InvertedRangeError {
    pub first: CalendarDate,
    pub last: CalendarDate,
}

impl DateRange {
    /// Returns the range from `first` through `last`, including both.
    ///
    /// Equal dates give a range of one date.
    ///
    /// # Errors
    ///
    /// Returns [`InvertedRangeError`] if `last` is before `first`.
    pub fn new(first: CalendarDate, last: CalendarDate) -> Result<Self, InvertedRangeError> {
        if last < first {
            return Err(InvertedRangeError { first, last });
        }
        Ok(Self { first, last })
    }

    #[must_use]
    pub fn first(self) -> CalendarDate {
        self.first
    }

    #[must_use]
    pub fn last(self) -> CalendarDate {
        self.last
    }

    /// Returns every date from [`first`](Self::first) through [`last`](Self::last), in ascending
    /// order.
    ///
    /// Yields one date at a time without allocating.
    pub fn days(self) -> impl Iterator<Item = CalendarDate> {
        std::iter::from_fn(|| -> Option<CalendarDate> { todo!() })
    }

    /// Returns `true` if `date` is in the range, which includes [`first`](Self::first) and
    /// [`last`](Self::last).
    #[must_use]
    pub fn contains(self, date: CalendarDate) -> bool {
        todo!()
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
    fn date_range_rejects_inverted() {
        assert!(DateRange::new(day(2026, 12, 11), day(2026, 12, 9)).is_err());
        assert!(DateRange::new(day(2026, 12, 9), day(2026, 12, 9)).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn days_yields_every_date_ascending_including_the_last_date() {
        let range = DateRange::new(day(9999, 12, 29), CalendarDate::MAX).unwrap();

        assert_eq!(
            range.days().collect::<Vec<_>>(),
            [day(9999, 12, 29), day(9999, 12, 30), CalendarDate::MAX]
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn contains_includes_both_ends() {
        let range = DateRange::new(day(2026, 12, 9), day(2026, 12, 11)).unwrap();

        for inside in [day(2026, 12, 9), day(2026, 12, 11)] {
            assert!(range.contains(inside), "{inside}");
        }
        for outside in [day(2026, 12, 8), day(2026, 12, 12)] {
            assert!(!range.contains(outside), "{outside}");
        }
    }
}
