#![expect(unused_variables, clippy::missing_errors_doc, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};

use rollcall_core::calendar::CalendarDate;
use rollcall_declarations::{ManualOverride, OverrideBounds};

use crate::error::StoreError;
use crate::store::Store;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Removed,
    Absent,
}

impl Store {
    pub fn set_override(
        &mut self,
        date: CalendarDate,
        manual_override: &ManualOverride,
    ) -> Result<(), StoreError> {
        todo!()
    }

    pub fn remove_override(&mut self, date: CalendarDate) -> Result<Removal, StoreError> {
        todo!()
    }

    pub fn list_overrides(
        &mut self,
        bounds: OverrideBounds,
    ) -> Result<BTreeMap<CalendarDate, ManualOverride>, StoreError> {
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
