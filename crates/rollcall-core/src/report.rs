#![expect(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::collections::{BTreeMap, BTreeSet};

use crate::attendance::qualification::{DailyQualification, DayCounts};
use crate::calendar::ManualCorrection;
use crate::config::DailyThreshold;
use crate::detection::classify::{AdapterTrace, Classification, Provenance, Verdict};
use crate::detection::profile::{AdapterExclusion, DetectionProfile, OfficePattern};
use crate::detection::snapshot::{Adapter, Snapshot, SuffixCandidate};
use crate::observation::NewObservation;
use crate::time::{CalendarDate, ClockReading};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnoseReport {
    clock: ClockReading,
    snapshot: Snapshot,
    profile: DetectionProfile,
    classification: Classification,
}

#[derive(Debug, Clone, Copy)]
pub struct AdapterDiagnosis<'report> {
    adapter: &'report Adapter,
    trace: &'report AdapterTrace,
    profile: &'report DetectionProfile,
}

#[derive(Debug, Clone, Copy)]
pub struct CandidateDiagnosis<'report> {
    candidate: &'report SuffixCandidate,
    admitted: bool,
    pattern_match: Option<&'report OfficePattern>,
}

#[must_use]
pub fn assemble_diagnose(
    clock: ClockReading,
    snapshot: Snapshot,
    profile: DetectionProfile,
) -> DiagnoseReport {
    todo!()
}

impl DiagnoseReport {
    #[must_use]
    pub fn clock(&self) -> &ClockReading {
        &self.clock
    }

    #[must_use]
    pub fn profile(&self) -> &DetectionProfile {
        &self.profile
    }

    #[must_use]
    pub fn verdict(&self) -> Verdict {
        todo!()
    }

    #[must_use]
    pub fn matched(&self) -> Option<Provenance> {
        todo!()
    }

    pub fn adapters(&self) -> impl ExactSizeIterator<Item = AdapterDiagnosis<'_>> + '_ {
        std::iter::empty()
    }
}

impl<'report> AdapterDiagnosis<'report> {
    #[must_use]
    pub fn adapter(self) -> &'report Adapter {
        self.adapter
    }

    #[must_use]
    pub fn excluded_by(self) -> Option<&'report AdapterExclusion> {
        todo!()
    }

    pub fn candidates(
        self,
    ) -> impl ExactSizeIterator<Item = CandidateDiagnosis<'report>> + 'report {
        std::iter::empty()
    }
}

impl<'report> CandidateDiagnosis<'report> {
    #[must_use]
    pub fn candidate(self) -> &'report SuffixCandidate {
        self.candidate
    }

    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    #[must_use]
    pub fn pattern_match(self) -> Option<&'report OfficePattern> {
        self.pattern_match
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleReport {
    verdict: Verdict,
    counts: DayCounts,
    qualification: DailyQualification,
}

#[must_use]
pub fn assemble_sample(
    observation: &NewObservation,
    counts: DayCounts,
    threshold: DailyThreshold,
) -> SampleReport {
    todo!()
}

impl SampleReport {
    #[must_use]
    pub fn verdict(self) -> Verdict {
        self.verdict
    }

    #[must_use]
    pub fn local_date(self) -> CalendarDate {
        self.counts.date()
    }

    #[must_use]
    pub fn counts(self) -> DayCounts {
        self.counts
    }

    #[must_use]
    pub fn qualification(self) -> DailyQualification {
        self.qualification
    }
}
