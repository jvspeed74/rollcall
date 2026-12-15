//! The status a date receives from its correction, holiday, and qualification.

#![expect(unused_variables, reason = "scaffold")]

use crate::attendance::qualification::DailyQualification;
use crate::calendar::ManualCorrection;
use crate::time::CalendarDate;

/// The status applied to a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttendanceStatus {
    InPerson,
    Remote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolidayStatus {
    Holiday,
    NotHoliday,
}

#[must_use]
pub fn effective_attendance(
    date: CalendarDate,
    correction: Option<&ManualCorrection>,
    holiday: HolidayStatus,
    qualification: DailyQualification,
) -> AttendanceStatus {
    todo!()
}
