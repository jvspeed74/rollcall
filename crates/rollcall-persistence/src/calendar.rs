#![expect(unused_variables, clippy::missing_errors_doc, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};

use rollcall_core::calendar::{CorrectionBounds, ManualCorrection};
use rollcall_core::time::CalendarDate;

use crate::error::StoreError;
use crate::store::Store;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Removed,
    Absent,
}

impl Store {
    pub fn set_correction(
        &mut self,
        date: CalendarDate,
        correction: &ManualCorrection,
    ) -> Result<(), StoreError> {
        todo!()
    }

    pub fn remove_correction(&mut self, date: CalendarDate) -> Result<Removal, StoreError> {
        todo!()
    }

    pub fn list_corrections(
        &mut self,
        bounds: CorrectionBounds,
    ) -> Result<BTreeMap<CalendarDate, ManualCorrection>, StoreError> {
        todo!()
    }

    pub fn add_holiday(&mut self, date: CalendarDate) -> Result<(), StoreError> {
        todo!()
    }

    pub fn remove_holiday(&mut self, date: CalendarDate) -> Result<Removal, StoreError> {
        todo!()
    }

    pub fn list_holidays(&mut self) -> Result<BTreeSet<CalendarDate>, StoreError> {
        todo!()
    }
}
