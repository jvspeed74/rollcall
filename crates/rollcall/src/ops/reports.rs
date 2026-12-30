#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_attendance::policy::{DailyThreshold, ReportingPolicy};
use rollcall_core::calendar::{CalendarDate, DateRange};
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;

// FIXME: `requested` and `today` are both `CalendarDate`, so a call that swaps them compiles. Take
// the requested quarter as a `Quarter`, and delete this comment.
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
