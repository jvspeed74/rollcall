//! Inputs of the calendar operations.

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use jiff::civil::Date;

use crate::attendance::effective::AttendanceStatus;

/// A nonempty free-text reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionReason(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualCorrection {
    status: AttendanceStatus,
    reason: Option<CorrectionReason>,
}

/// An inclusive range of dates that is not inverted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: Date,
    last: Date,
}

/// The optional inclusive bounds of a correction listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorrectionBounds {
    from: Option<Date>,
    to: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    #[error("`{0}` is not a date from 0000-01-01 to 9999-12-31")]
    InvalidDate(String),
    #[error("the range from {from} to {to} is inverted")]
    InvertedRange { from: Date, to: Date },
}

/// Parses an ISO 8601 calendar date (I19).
///
/// # Errors
///
/// Returns [`InputError::InvalidDate`] if `text` is not such a date in years 0000 to 9999.
pub fn parse_date(text: &str) -> Result<Date, InputError> {
    todo!()
}

impl CorrectionReason {
    /// Empty input is an absent reason (D18).
    #[must_use]
    pub fn from_input(text: String) -> Option<Self> {
        todo!()
    }
}

impl ManualCorrection {
    #[must_use]
    pub fn new(status: AttendanceStatus, reason: Option<CorrectionReason>) -> Self {
        todo!()
    }
}

impl DateRange {
    /// # Errors
    ///
    /// Returns [`InputError::InvertedRange`] if `last` is before `first`.
    pub fn new(first: Date, last: Date) -> Result<Self, InputError> {
        todo!()
    }
}

impl CorrectionBounds {
    /// # Errors
    ///
    /// Returns [`InputError::InvertedRange`] if `to` is before `from`.
    pub fn new(from: Option<Date>, to: Option<Date>) -> Result<Self, InputError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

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
    fn date_range_rejects_inverted() {
        assert!(DateRange::new(date(2026, 12, 11), date(2026, 12, 9)).is_err());
        assert!(DateRange::new(date(2026, 12, 9), date(2026, 12, 9)).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn correction_bounds_rejects_inverted() {
        assert!(CorrectionBounds::new(Some(date(2026, 12, 11)), Some(date(2026, 12, 9))).is_err());
        assert!(CorrectionBounds::new(Some(date(2026, 12, 11)), None).is_ok());
        assert!(CorrectionBounds::new(None, None).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn correction_reason_empty_input_is_absent() {
        assert_eq!(CorrectionReason::from_input(String::new()), None);
        assert!(CorrectionReason::from_input("sick".to_owned()).is_some());
    }
}
