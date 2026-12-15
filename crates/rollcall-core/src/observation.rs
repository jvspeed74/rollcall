#![expect(
    unused_variables,
    clippy::needless_pass_by_value,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::num::NonZeroU64;

use crate::detection::classify::{Provenance, Verdict};
use crate::detection::profile::DetectionProfile;
use crate::detection::snapshot::{Inspection, InspectionFailure, Snapshot};
use crate::time::{CalendarDate, RecordedInstant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservationNumber(NonZeroU64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidObservationNumber {
    #[error("an observation number is at least 1, got 0")]
    Zero,
    #[error("an observation number is at most 9223372036854775807, got {0}")]
    AboveMaximum(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    Completed {
        snapshot: Snapshot,
        matched: Option<Provenance>,
    },
    Failed(InspectionFailure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewObservation {
    at: RecordedInstant,
    profile: DetectionProfile,
    evidence: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationHeader {
    number: ObservationNumber,
    at: RecordedInstant,
    local_date: CalendarDate,
    verdict: Verdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the stored local date {stored} differs from the local date {computed} of the instant")]
pub struct LocalDateMismatch {
    pub stored: CalendarDate,
    pub computed: CalendarDate,
}

impl ObservationNumber {
    pub fn new(value: u64) -> Result<Self, InvalidObservationNumber> {
        todo!()
    }

    #[must_use]
    pub fn get(self) -> u64 {
        self.0.get()
    }
}

impl Evidence {
    #[must_use]
    pub fn matched(&self) -> Option<Provenance> {
        match self {
            Self::Completed { matched, .. } => *matched,
            Self::Failed(_) => None,
        }
    }
}

impl NewObservation {
    #[must_use]
    pub fn new(at: RecordedInstant, profile: DetectionProfile, inspection: Inspection) -> Self {
        todo!()
    }

    #[must_use]
    pub fn at(&self) -> RecordedInstant {
        self.at
    }

    #[must_use]
    pub fn local_date(&self) -> CalendarDate {
        todo!()
    }

    #[must_use]
    pub fn profile(&self) -> &DetectionProfile {
        &self.profile
    }

    #[must_use]
    pub fn evidence(&self) -> &Evidence {
        &self.evidence
    }

    #[must_use]
    pub fn verdict(&self) -> Verdict {
        todo!()
    }
}

impl ObservationHeader {
    pub fn new(
        number: ObservationNumber,
        at: RecordedInstant,
        local_date: CalendarDate,
        verdict: Verdict,
    ) -> Result<Self, LocalDateMismatch> {
        todo!()
    }

    #[must_use]
    pub fn number(self) -> ObservationNumber {
        self.number
    }

    #[must_use]
    pub fn at(self) -> RecordedInstant {
        self.at
    }

    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        self.local_date
    }

    #[must_use]
    pub fn verdict(self) -> Verdict {
        self.verdict
    }
}
