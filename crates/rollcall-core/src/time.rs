//! Calendar dates and captured instants.

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use std::fmt;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

/// A civil date from 0000-01-01 to 9999-12-31 (I19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate(Date);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the date {0} is outside 0000-01-01 to 9999-12-31")]
pub struct DateOutOfRange(pub Date);

/// An instant with its offset, whose local date is a [`CalendarDate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedInstant {
    timestamp: Timestamp,
    offset: Offset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZoneName(String);

/// What the shell reads from the clock; `tz_name` is never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockReading {
    instant: RecordedInstant,
    tz_name: Option<TimeZoneName>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the local date of the instant is outside 0000-01-01 to 9999-12-31")]
pub struct InstantOutOfRange;

/// The single local-date rule (D8).
///
/// # Errors
///
/// Returns [`InstantOutOfRange`] if the local date is outside years 0000 to 9999.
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
}

/// ISO 8601, `YYYY-MM-DD`.
impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl RecordedInstant {
    /// Accepts the instant when [`local_date`] does.
    ///
    /// # Errors
    ///
    /// Returns [`InstantOutOfRange`] if the local date is outside years 0000 to 9999.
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
}
