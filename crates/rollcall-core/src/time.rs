//! Captured instants. The Diagnose slice adds the local-date rule.

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use jiff::Timestamp;
use jiff::tz::Offset;

/// An instant with its offset, whose local date lies in 0000-01-01 to 9999-12-31.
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

impl RecordedInstant {
    /// # Errors
    ///
    /// Returns [`InstantOutOfRange`] if the local date is outside years 0000 to 9999.
    pub fn new(timestamp: Timestamp, offset: Offset) -> Result<Self, InstantOutOfRange> {
        todo!()
    }
}

impl TimeZoneName {
    #[must_use]
    pub fn new(name: String) -> Self {
        todo!()
    }
}

impl ClockReading {
    #[must_use]
    pub fn new(instant: RecordedInstant, tz_name: Option<TimeZoneName>) -> Self {
        todo!()
    }
}
