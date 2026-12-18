#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};

use crate::effective::HolidayStatus;
use rollcall_core::calendar::{DateRange, ManualOverride};
use rollcall_core::observation::ObservationHeader;
use rollcall_core::time::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordView {
    range: DateRange,
    headers: Vec<ObservationHeader>,
    overrides: BTreeMap<CalendarDate, ManualOverride>,
    holidays: BTreeSet<CalendarDate>,
}

impl RecordView {
    #[must_use]
    pub fn new(
        range: DateRange,
        headers: Vec<ObservationHeader>,
        overrides: BTreeMap<CalendarDate, ManualOverride>,
        holidays: BTreeSet<CalendarDate>,
    ) -> Self {
        todo!()
    }

    #[must_use]
    pub fn range(&self) -> DateRange {
        self.range
    }

    #[must_use]
    pub fn day(&self, date: CalendarDate) -> &[ObservationHeader] {
        todo!()
    }

    #[must_use]
    pub fn holiday(&self, date: CalendarDate) -> HolidayStatus {
        todo!()
    }

    #[must_use]
    pub fn manual_override(&self, date: CalendarDate) -> Option<&ManualOverride> {
        self.overrides.get(&date)
    }
}
