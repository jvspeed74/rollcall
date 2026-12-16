#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_core::calendar::{CorrectionBounds, ManualCorrection};
use rollcall_core::time::CalendarDate;
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;

pub(crate) fn set_correction(
    store: &mut Store,
    date: CalendarDate,
    correction: &ManualCorrection,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn remove_correction(
    store: &mut Store,
    date: CalendarDate,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn list_corrections(
    store: &mut Store,
    bounds: CorrectionBounds,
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
