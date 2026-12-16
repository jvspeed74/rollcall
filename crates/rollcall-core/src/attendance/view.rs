#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};

use crate::attendance::effective::HolidayStatus;
use crate::calendar::{DateRange, ManualCorrection};
use crate::observation::ObservationHeader;
use crate::time::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordView {
    range: DateRange,
    headers: Vec<ObservationHeader>,
    corrections: BTreeMap<CalendarDate, ManualCorrection>,
    holidays: BTreeSet<CalendarDate>,
}

impl RecordView {
    #[must_use]
    pub fn new(
        range: DateRange,
        headers: Vec<ObservationHeader>,
        corrections: BTreeMap<CalendarDate, ManualCorrection>,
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
    pub fn correction(&self, date: CalendarDate) -> Option<&ManualCorrection> {
        self.corrections.get(&date)
    }
}
