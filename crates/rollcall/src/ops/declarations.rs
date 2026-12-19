#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_core::calendar::CalendarDate;
use rollcall_declarations::{ManualOverride, OverrideBounds};
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;

pub(crate) fn set_override(
    store: &mut Store,
    date: CalendarDate,
    manual_override: &ManualOverride,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn remove_override(
    store: &mut Store,
    date: CalendarDate,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn list_overrides(
    store: &mut Store,
    bounds: OverrideBounds,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn add_holiday(
    store: &mut Store,
    date: CalendarDate,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn remove_holiday(
    store: &mut Store,
    date: CalendarDate,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn list_holidays(store: &mut Store) -> Result<Report, InvocationError> {
    todo!()
}
