#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_core::attendance::policy::{DailyThreshold, ReportingPolicy};
use rollcall_core::calendar::DateRange;
use rollcall_core::time::CalendarDate;
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;

pub(crate) fn quarter_summary(
    store: &mut Store,
    requested: CalendarDate,
    today: CalendarDate,
    policy: ReportingPolicy,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn daily_history(
    store: &mut Store,
    range: DateRange,
    threshold: DailyThreshold,
) -> Result<Report, InvocationError> {
    todo!()
}
