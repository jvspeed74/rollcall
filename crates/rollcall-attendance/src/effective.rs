#![expect(unused_variables, reason = "scaffold")]

use crate::qualification::DailyQualification;
use rollcall_declarations::{HolidayStatus, ManualOverride};

/// The attendance status of a date, distinct from the verdict of one observation.
///
/// An office-not-detected
/// [`OfficeDetectionVerdict`] does not by
/// itself make a date remote.
///
/// [`OfficeDetectionVerdict`]: rollcall_core::detection::classify::OfficeDetectionVerdict
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttendanceStatus {
    Office,
    Remote,
}

/// Returns a date's attendance status from its override, holiday status, and observations.
///
/// The first rule that applies decides:
///
/// 1. `manual_override`, if present, gives its status.
/// 2. A [`HolidayStatus::Weekday`] holiday is [`AttendanceStatus::Office`].
/// 3. A date whose `qualification` is [`DailyQualification::Qualifies`] is
///    [`AttendanceStatus::Office`].
///
/// Every other date is [`AttendanceStatus::Remote`], so a weekend holiday earns no credit of
/// its own.
#[must_use]
pub fn effective_attendance(
    manual_override: Option<&ManualOverride>,
    holiday: HolidayStatus,
    qualification: DailyQualification,
) -> AttendanceStatus {
    todo!()
}
