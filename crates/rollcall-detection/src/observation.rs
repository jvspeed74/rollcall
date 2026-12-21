#![expect(
    unused_variables,
    clippy::needless_pass_by_value,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::num::NonZeroU64;

use crate::classify::{OfficeDetectionVerdict, Provenance};
use crate::profile::DetectionProfile;
use crate::snapshot::{Inspection, InspectionFailure, Snapshot};
use rollcall_core::calendar::CalendarDate;
use rollcall_core::time::OffsetTimestamp;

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
        provenance: Option<Provenance>,
    },
    Failed(InspectionFailure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewObservation {
    at: OffsetTimestamp,
    profile: DetectionProfile,
    evidence: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationHeader {
    number: ObservationNumber,
    at: OffsetTimestamp,
    local_date: CalendarDate,
    verdict: OfficeDetectionVerdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the stored local date {stored} differs from the local date {computed} of the instant")]
pub struct LocalDateMismatch {
    pub stored: CalendarDate,
    pub computed: CalendarDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObservation {
    header: ObservationHeader,
    profile: DetectionProfile,
    evidence: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidStoredObservation {
    #[error("the verdict disagrees with the matched positions")]
    VerdictMismatch,
    #[error("a matched position is outside the snapshot or the profile")]
    ProvenanceOutOfRange,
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
    /// Returns the match recorded for a completed inspection, or `None` if the inspection failed or
    /// nothing matched.
    #[must_use]
    pub fn provenance(&self) -> Option<Provenance> {
        match self {
            Self::Completed { provenance, .. } => *provenance,
            Self::Failed(_) => None,
        }
    }
}

impl NewObservation {
    /// Builds an observation from one `inspection` made at `at`, classified with `profile`.
    ///
    /// A failed inspection is kept as the observation's evidence, and its verdict is
    /// [`OfficeDetectionVerdict::NotDetected`].
    #[must_use]
    pub fn new(at: OffsetTimestamp, profile: DetectionProfile, inspection: Inspection) -> Self {
        todo!()
    }

    /// Returns the captured timestamp, with its offset.
    #[must_use]
    pub fn at(&self) -> OffsetTimestamp {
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
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        todo!()
    }
}

impl ObservationHeader {
    /// Builds a header from the stored attributes of one observation.
    ///
    /// # Errors
    ///
    /// Returns [`LocalDateMismatch`] if `local_date` differs from `at.local_date()`.
    pub fn new(
        number: ObservationNumber,
        at: OffsetTimestamp,
        local_date: CalendarDate,
        verdict: OfficeDetectionVerdict,
    ) -> Result<Self, LocalDateMismatch> {
        todo!()
    }

    #[must_use]
    pub fn number(self) -> ObservationNumber {
        self.number
    }

    /// Returns the captured timestamp, with its offset.
    #[must_use]
    pub fn at(self) -> OffsetTimestamp {
        self.at
    }

    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        self.local_date
    }

    #[must_use]
    pub fn verdict(self) -> OfficeDetectionVerdict {
        self.verdict
    }
}

impl StoredObservation {
    pub fn new(
        header: ObservationHeader,
        profile: DetectionProfile,
        evidence: Evidence,
    ) -> Result<Self, InvalidStoredObservation> {
        todo!()
    }

    #[must_use]
    pub fn header(&self) -> ObservationHeader {
        self.header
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
    pub fn reproduces(&self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::DetectionSettings;
    use crate::rules::RulesVersion;
    use crate::snapshot::SuffixSource;

    use jiff::Timestamp;
    use jiff::tz::Offset;

    #[test]
    #[ignore = "scaffold"]
    fn new_rejects_a_verdict_that_disagrees_with_the_evidence() {
        let at = OffsetTimestamp::new(Timestamp::UNIX_EPOCH, Offset::UTC).unwrap();
        let number = ObservationNumber::new(1).unwrap();
        let header = ObservationHeader::new(
            number,
            at,
            at.local_date(),
            OfficeDetectionVerdict::Detected,
        )
        .unwrap();
        let settings = DetectionSettings {
            patterns: vec!["corp.example".to_owned()],
            sources: vec![SuffixSource::Primary],
            exclusions: Vec::new(),
        };
        let profile = DetectionProfile::parse(RulesVersion::CURRENT, settings).unwrap();
        let evidence = Evidence::Completed {
            snapshot: Snapshot::new(Vec::new()),
            provenance: None,
        };
        assert_eq!(
            StoredObservation::new(header, profile, evidence),
            Err(InvalidStoredObservation::VerdictMismatch)
        );
    }
}
