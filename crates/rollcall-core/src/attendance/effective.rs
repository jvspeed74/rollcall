#![expect(unused_variables, reason = "scaffold")]

use crate::attendance::qualification::DailyQualification;
use crate::calendar::ManualCorrection;
use crate::time::CalendarDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttendanceStatus {
    InPerson,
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

#[must_use]
pub fn effective_attendance(
    correction: Option<&ManualCorrection>,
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
