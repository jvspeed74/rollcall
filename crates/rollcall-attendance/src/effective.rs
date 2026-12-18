#![expect(unused_variables, reason = "scaffold")]

use crate::qualification::DailyQualification;
use rollcall_core::calendar::ManualOverride;
use rollcall_core::time::CalendarDate;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolidayStatus {
    None,
    Weekday,
    Weekend,
}

impl HolidayStatus {
    #[must_use]
    pub fn of(date: CalendarDate, is_holiday: bool) -> Self {
        todo!()
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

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
