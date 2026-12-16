#![expect(unused_variables, reason = "scaffold")]

use crate::config::DailyThreshold;
use crate::observation::ObservationHeader;
use crate::time::CalendarDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DayCounts {
    date: CalendarDate,
    office: u64,
    total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailyQualification {
    NoObservations,
    BelowThreshold,
    Qualifies,
}

impl DayCounts {
    #[must_use]
    pub fn tally(date: CalendarDate, headers: &[ObservationHeader]) -> Self {
        todo!()
    }

    #[must_use]
    pub fn date(self) -> CalendarDate {
        self.date
    }

    #[must_use]
    pub fn office(self) -> u64 {
        self.office
    }

    #[must_use]
    pub fn total(self) -> u64 {
        self.total
    }
}

#[must_use]
pub fn qualify(counts: DayCounts, threshold: DailyThreshold) -> DailyQualification {
    todo!()
}
