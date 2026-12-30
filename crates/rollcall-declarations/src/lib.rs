#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use rollcall_core::calendar::{CalendarDate, DateRange};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideReason(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an override reason is empty")]
pub struct EmptyReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclaredStatus {
    Office,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualOverride {
    status: DeclaredStatus,
    reason: Option<OverrideReason>,
}

/// The optional lower and upper dates that limit a listing of manual overrides.
///
/// Both bounds are inclusive, and `None` leaves that side unbounded. When both are present, the
/// lower bound is not after the upper bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverrideBounds {
    lower: Option<CalendarDate>,
    upper: Option<CalendarDate>,
}

/// The two bounds that [`OverrideBounds::new`] rejected because `upper` is before `lower`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the range from {lower} to {upper} is inverted")]
pub struct InvertedBoundsError {
    pub lower: CalendarDate,
    pub upper: CalendarDate,
}

// FIXME: The crate has no type for a declared holiday. A holiday is a bare `CalendarDate`, held by
// callers in a `BTreeSet<CalendarDate>`, so the type system cannot tell a holiday from any other
// date, and `HolidayStatus::of` takes the declaration as a `bool` beside the date. Add a type for
// a declared holiday, hold holidays as that type instead of bare dates, and delete this comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolidayStatus {
    None,
    Weekday,
    Weekend,
}

impl OverrideReason {
    pub fn new(text: String) -> Result<Self, EmptyReason> {
        todo!()
    }

    #[must_use]
    pub fn from_input(text: String) -> Option<Self> {
        todo!()
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ManualOverride {
    #[must_use]
    pub fn new(status: DeclaredStatus, reason: Option<OverrideReason>) -> Self {
        Self { status, reason }
    }

    #[must_use]
    pub fn status(&self) -> DeclaredStatus {
        self.status
    }

    #[must_use]
    pub fn reason(&self) -> Option<&OverrideReason> {
        self.reason.as_ref()
    }
}

impl OverrideBounds {
    /// Builds bounds from an optional inclusive lower date and an optional inclusive upper date.
    ///
    /// # Errors
    ///
    /// Returns [`InvertedBoundsError`] if both dates are present and `upper` is before `lower`.
    pub fn new(
        lower: Option<CalendarDate>,
        upper: Option<CalendarDate>,
    ) -> Result<Self, InvertedBoundsError> {
        if let (Some(lower), Some(upper)) = (lower, upper)
            && upper < lower
        {
            return Err(InvertedBoundsError { lower, upper });
        }
        Ok(Self { lower, upper })
    }

    #[must_use]
    pub fn lower(self) -> Option<CalendarDate> {
        self.lower
    }

    #[must_use]
    pub fn upper(self) -> Option<CalendarDate> {
        self.upper
    }

    #[must_use]
    pub fn contains(self, date: CalendarDate) -> bool {
        todo!()
    }
}

impl From<DateRange> for OverrideBounds {
    fn from(range: DateRange) -> Self {
        todo!()
    }
}

impl HolidayStatus {
    #[must_use]
    pub fn of(date: CalendarDate, is_holiday: bool) -> Self {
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
    fn override_bounds_rejects_inverted() {
        assert!(OverrideBounds::new(Some(day(2026, 12, 11)), Some(day(2026, 12, 9))).is_err());
        assert!(OverrideBounds::new(Some(day(2026, 12, 11)), None).is_ok());
        assert!(OverrideBounds::new(None, None).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn override_reason_rejects_empty() {
        assert_eq!(OverrideReason::new(String::new()), Err(EmptyReason));
        assert!(OverrideReason::new("sick".to_owned()).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn override_reason_empty_input_is_absent() {
        assert_eq!(OverrideReason::from_input(String::new()), None);
        assert!(OverrideReason::from_input("sick".to_owned()).is_some());
    }

    #[test]
    #[ignore = "scaffold"]
    fn of_splits_holidays_by_weekday() {
        let friday = CalendarDate::try_from(date(2026, 12, 11)).unwrap();
        let saturday = CalendarDate::try_from(date(2026, 12, 12)).unwrap();
        assert_eq!(HolidayStatus::of(friday, true), HolidayStatus::Weekday);
        assert_eq!(HolidayStatus::of(saturday, true), HolidayStatus::Weekend);
        assert_eq!(HolidayStatus::of(friday, false), HolidayStatus::None);
        assert_eq!(HolidayStatus::of(saturday, false), HolidayStatus::None);
    }
}
