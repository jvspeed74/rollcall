#![expect(unused_variables, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};

use crate::calendar::ManualCorrection;
use crate::time::CalendarDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionList {
    corrections: BTreeMap<CalendarDate, ManualCorrection>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolidayList {
    dates: BTreeSet<CalendarDate>,
}

impl From<BTreeMap<CalendarDate, ManualCorrection>> for CorrectionList {
    fn from(corrections: BTreeMap<CalendarDate, ManualCorrection>) -> Self {
        todo!()
    }
}

impl From<BTreeSet<CalendarDate>> for HolidayList {
    fn from(dates: BTreeSet<CalendarDate>) -> Self {
        todo!()
    }
}

impl CorrectionList {
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = (CalendarDate, &ManualCorrection)> + ExactSizeIterator + '_
    {
        self.corrections
            .iter()
            .map(|(date, correction)| (*date, correction))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.corrections.is_empty()
    }
}

impl HolidayList {
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = CalendarDate> + ExactSizeIterator + '_ {
        self.dates.iter().copied()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.dates.is_empty()
    }
}
