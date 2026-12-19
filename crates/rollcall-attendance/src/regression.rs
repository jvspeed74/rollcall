#![expect(unused_variables, reason = "scaffold")]

use std::collections::BTreeMap;

use crate::view::RecordView;
use rollcall_core::calendar::CalendarDate;
use rollcall_detection::observation::ObservationNumber;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimestampRegressions {
    by_date: BTreeMap<CalendarDate, Vec<ObservationNumber>>,
}

impl TimestampRegressions {
    #[must_use]
    pub fn on(&self, date: CalendarDate) -> &[ObservationNumber] {
        self.by_date.get(&date).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_date.is_empty()
    }
}

#[must_use]
pub fn timestamp_regressions(view: &RecordView) -> TimestampRegressions {
    todo!()
}
