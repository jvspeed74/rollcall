#![expect(unused_variables, reason = "scaffold")]

use crate::policy::DailyThreshold;
use rollcall_core::calendar::CalendarDate;
use rollcall_detection::observation::ObservationHeader;

/// The number of observations on one date, and how many of them have an office-detected verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DayCounts {
    date: CalendarDate,
    office: u64,
    total: u64,
}

/// How a date's observations measure against the daily threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailyQualification {
    NoObservations,
    /// The date has observations, but fewer office ones than the threshold, possibly none.
    BelowThreshold,
    /// The date has at least as many office observations as the threshold.
    Qualifies,
}

impl DayCounts {
    /// Counts the observations of `date`, given as `headers`.
    ///
    /// # Panics
    ///
    /// Panics if a header's [local date](ObservationHeader::local_date) is not `date`.
    #[must_use]
    pub fn tally(date: CalendarDate, headers: &[ObservationHeader]) -> Self {
        todo!()
    }

    #[must_use]
    pub fn date(self) -> CalendarDate {
        self.date
    }

    /// Returns the number of observations with an office-detected verdict.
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
