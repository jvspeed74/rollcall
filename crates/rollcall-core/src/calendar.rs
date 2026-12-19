#![expect(unused_variables, clippy::missing_errors_doc, reason = "scaffold")]

mod date;
mod quarter;

pub use date::{CalendarDate, DateOutOfRange, ParseDateError};
pub use quarter::{ParseQuarterError, Quarter, QuarterNumber, YearOutOfRange};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: CalendarDate,
    last: CalendarDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the range from {first} to {last} is inverted")]
pub struct InvertedRange {
    pub first: CalendarDate,
    pub last: CalendarDate,
}

impl DateRange {
    pub fn new(first: CalendarDate, last: CalendarDate) -> Result<Self, InvertedRange> {
        todo!()
    }

    #[must_use]
    pub fn first(self) -> CalendarDate {
        self.first
    }

    #[must_use]
    pub fn last(self) -> CalendarDate {
        self.last
    }

    pub fn days(self) -> impl Iterator<Item = CalendarDate> {
        std::iter::from_fn(|| -> Option<CalendarDate> { todo!() })
    }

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
    #[ignore = "scaffold"]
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
