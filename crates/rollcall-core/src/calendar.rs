#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use crate::attendance::effective::AttendanceStatus;
use crate::time::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideReason(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an override reason is empty")]
pub struct EmptyReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualOverride {
    status: AttendanceStatus,
    reason: Option<OverrideReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: CalendarDate,
    last: CalendarDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverrideBounds {
    from: Option<CalendarDate>,
    to: Option<CalendarDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a date of the form YYYY-MM-DD")]
pub struct InvalidDate(pub String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    #[error(transparent)]
    InvalidDate(#[from] InvalidDate),
    #[error("the range from {from} to {to} is inverted")]
    InvertedRange {
        from: CalendarDate,
        to: CalendarDate,
    },
}

pub fn parse_date(text: &str) -> Result<CalendarDate, InvalidDate> {
    todo!()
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
    pub fn new(status: AttendanceStatus, reason: Option<OverrideReason>) -> Self {
        todo!()
    }

    #[must_use]
    pub fn status(&self) -> AttendanceStatus {
        self.status
    }

    #[must_use]
    pub fn reason(&self) -> Option<&OverrideReason> {
        self.reason.as_ref()
    }
}

impl DateRange {
    pub fn new(first: CalendarDate, last: CalendarDate) -> Result<Self, InputError> {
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
}

impl OverrideBounds {
    pub fn new(from: Option<CalendarDate>, to: Option<CalendarDate>) -> Result<Self, InputError> {
        todo!()
    }

    #[must_use]
    pub fn lower(self) -> Option<CalendarDate> {
        self.from
    }

    #[must_use]
    pub fn upper(self) -> Option<CalendarDate> {
        self.to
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

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn day(year: i16, month: i8, day: i8) -> CalendarDate {
        CalendarDate::try_from(date(year, month, day)).unwrap()
    }

    #[test]
    #[ignore = "scaffold"]
    fn date_rejects_outside_0000_9999() {
        for text in ["0000-01-01", "9999-12-31"] {
            assert!(parse_date(text).is_ok(), "input {text:?}");
        }
        for text in ["-000001-12-31", "+010000-01-01", "2026-02-30"] {
            assert!(parse_date(text).is_err(), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn parse_date_accepts_only_yyyy_mm_dd() {
        assert_eq!(parse_date("2026-12-11"), Ok(day(2026, 12, 11)));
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
        ] {
            assert_eq!(
                parse_date(text),
                Err(InvalidDate(text.to_owned())),
                "input {text:?}"
            );
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn date_range_rejects_inverted() {
        assert!(DateRange::new(day(2026, 12, 11), day(2026, 12, 9)).is_err());
        assert!(DateRange::new(day(2026, 12, 9), day(2026, 12, 9)).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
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
}
