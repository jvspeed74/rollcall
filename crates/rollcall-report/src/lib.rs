#![expect(unused_variables, reason = "scaffold")]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rollcall_attendance::effective::AttendanceStatus;
use rollcall_attendance::policy::{DailyThreshold, QuarterlyQuota, ReportingPolicy};
use rollcall_attendance::qualification::{DailyQualification, DayCounts};
use rollcall_attendance::view::RecordView;
use rollcall_backup::BackupSequenceNumber;
use rollcall_core::calendar::{CalendarDate, Quarter};
use rollcall_core::time::ClockReading;
use rollcall_declarations::{HolidayStatus, ManualOverride};
use rollcall_detection::classify::{
    AdapterTrace, Classification, OfficeDetectionVerdict, Provenance,
};
use rollcall_detection::observation::{NewObservation, ObservationNumber};
use rollcall_detection::profile::{AdapterExclusion, DetectionProfile, OfficePattern};
use rollcall_detection::snapshot::{Adapter, CandidateIndex, Snapshot, SuffixCandidate};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideList {
    overrides: BTreeMap<CalendarDate, ManualOverride>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolidayList {
    dates: BTreeSet<CalendarDate>,
}

impl From<BTreeMap<CalendarDate, ManualOverride>> for OverrideList {
    fn from(overrides: BTreeMap<CalendarDate, ManualOverride>) -> Self {
        todo!()
    }
}

impl From<BTreeSet<CalendarDate>> for HolidayList {
    fn from(dates: BTreeSet<CalendarDate>) -> Self {
        todo!()
    }
}

impl OverrideList {
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = (CalendarDate, &ManualOverride)> + ExactSizeIterator + '_
    {
        self.overrides
            .iter()
            .map(|(date, manual_override)| (*date, manual_override))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.overrides.is_empty()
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

/// One adapter of a [`DiagnoseReport`]: the exclusion that applies to it, if any, and an account of
/// each of its suffix candidates.
#[derive(Debug, Clone, Copy)]
pub struct AdapterDiagnosis<'report> {
    adapter: &'report Adapter,
    trace: &'report AdapterTrace,
    profile: &'report DetectionProfile,
    matched_candidate: Option<CandidateIndex>,
}

/// One suffix candidate of an [`AdapterDiagnosis`]: whether the profile admitted its source, the
/// pattern it matches, and whether it is the candidate that decided the verdict.
#[derive(Debug, Clone, Copy)]
pub struct CandidateDiagnosis<'report> {
    candidate: &'report SuffixCandidate,
    admitted: bool,
    matching_pattern: Option<&'report OfficePattern>,
    is_match: bool,
}

impl DiagnoseReport {
    /// Classifies `snapshot` under `profile` and keeps all three beside the result.
    ///
    /// Classification runs here, once, so every accessor describes the same classification. For
    /// the same snapshot and profile, [`verdict`](Self::verdict) and
    /// [`provenance`](Self::provenance) equal what [`DetectionProfile::classify`] returns for
    /// them.
    #[must_use]
    pub fn assemble(clock: ClockReading, snapshot: Snapshot, profile: DetectionProfile) -> Self {
        let classification = profile.classify(&snapshot);
        Self {
            clock,
            snapshot,
            profile,
            classification,
        }
    }

    #[must_use]
    pub fn clock(&self) -> &ClockReading {
        &self.clock
    }

    #[must_use]
    pub fn profile(&self) -> &DetectionProfile {
        &self.profile
    }

    /// Returns [`Detected`](OfficeDetectionVerdict::Detected) exactly when
    /// [`provenance`](Self::provenance) returns `Some`.
    #[must_use]
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        self.classification.verdict()
    }

    /// Returns the indexes of the adapter, suffix candidate, and office pattern that form the
    /// match, or `None` if nothing matched.
    ///
    /// The adapter index refers to the position among the [`adapters`](Self::adapters) of this
    /// report, and the other two to the positions among that adapter's candidates and this
    /// report's [`profile`](Self::profile) patterns.
    #[must_use]
    pub fn provenance(&self) -> Option<Provenance> {
        self.classification.provenance()
    }

    /// Returns every adapter of the snapshot, including excluded ones, in snapshot order.
    pub fn adapters(&self) -> impl ExactSizeIterator<Item = AdapterDiagnosis<'_>> + '_ {
        let provenance = self.classification.provenance();
        self.snapshot
            .adapters()
            .iter()
            .zip(self.classification.traces())
            .enumerate()
            .map(move |(position, (adapter, trace))| AdapterDiagnosis {
                adapter,
                trace,
                profile: &self.profile,
                matched_candidate: provenance
                    .filter(|provenance| {
                        usize::try_from(provenance.adapter().get()) == Ok(position)
                    })
                    .map(Provenance::candidate),
            })
    }
}

impl<'report> AdapterDiagnosis<'report> {
    /// Returns the adapter as the snapshot holds it.
    #[must_use]
    pub fn adapter(self) -> &'report Adapter {
        self.adapter
    }

    /// Returns the exclusion that applies to the adapter, or `None` if it is not excluded.
    ///
    /// An excluded adapter cannot form the match, though its candidates are still reported.
    ///
    /// # Panics
    ///
    /// Panics if the classification names an exclusion that the profile does not hold. A report
    /// from [`DiagnoseReport::assemble`] never does.
    #[must_use]
    pub fn excluded_by(self) -> Option<&'report AdapterExclusion> {
        self.trace.excluded_by().map(|index| {
            self.profile
                .admission()
                .exclusion(index)
                .expect("a classification names exclusions of its own profile")
        })
    }

    /// Returns every suffix candidate of the adapter, in the adapter's order.
    ///
    /// # Panics
    ///
    /// Panics if the classification names a pattern that the profile does not hold, when the
    /// iterator reaches the candidate that matches it. A report from [`DiagnoseReport::assemble`]
    /// never does.
    pub fn candidates(
        self,
    ) -> impl ExactSizeIterator<Item = CandidateDiagnosis<'report>> + 'report {
        self.adapter
            .candidates()
            .iter()
            .zip(self.trace.candidate_traces())
            .enumerate()
            .map(move |(position, (candidate, trace))| CandidateDiagnosis {
                candidate,
                admitted: trace.is_admitted(),
                matching_pattern: trace.pattern_match().map(|index| {
                    self.profile
                        .patterns()
                        .get(index)
                        .expect("a classification names patterns of its own profile")
                }),
                is_match: self
                    .matched_candidate
                    .is_some_and(|matched| usize::try_from(matched.get()) == Ok(position)),
            })
    }
}

impl<'report> CandidateDiagnosis<'report> {
    /// Returns the candidate as the adapter holds it.
    #[must_use]
    pub fn candidate(self) -> &'report SuffixCandidate {
        self.candidate
    }

    /// Returns `true` if the profile admits candidates from this candidate's source.
    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    /// Returns the first office pattern, in the profile's order, that the candidate matches, or
    /// `None` if it matches none.
    ///
    /// The pattern is reported even when the candidate is not admitted or its adapter is excluded,
    /// so a would-be match shows. Only [`is_match`](Self::is_match) says whether the candidate
    /// decided the verdict.
    #[must_use]
    pub fn matching_pattern(self) -> Option<&'report OfficePattern> {
        self.matching_pattern
    }

    /// Returns `true` for the one candidate that decided the verdict: the first admitted
    /// candidate of an adapter that is not excluded that matches a pattern.
    ///
    /// No candidate is the match when [`DiagnoseReport::provenance`] is `None`.
    #[must_use]
    pub fn is_match(self) -> bool {
        self.is_match
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleReport {
    verdict: OfficeDetectionVerdict,
    counts: DayCounts,
    qualification: DailyQualification,
}

impl SampleReport {
    #[must_use]
    pub fn assemble(
        observation: &NewObservation,
        counts: DayCounts,
        threshold: DailyThreshold,
    ) -> Self {
        todo!()
    }

    #[must_use]
    pub fn verdict(self) -> OfficeDetectionVerdict {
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

/// Progress toward the office-day quota for one calendar quarter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarterSummary {
    quarter: Quarter,
    office_days: u8,
    quota: QuarterlyQuota,
    days_still_required: u8,
    days_left: u8,
    weekday_holidays: Vec<CalendarDate>,
}

impl QuarterSummary {
    /// Summarizes the quarter that `view` spans, counting the days left from `today`.
    ///
    /// # Panics
    ///
    /// Panics if `view` does not span exactly one calendar quarter.
    #[must_use]
    pub fn assemble(view: &RecordView, today: CalendarDate, policy: ReportingPolicy) -> Self {
        todo!()
    }

    #[must_use]
    pub fn quarter(&self) -> Quarter {
        self.quarter
    }

    #[must_use]
    pub fn first(&self) -> CalendarDate {
        self.quarter.first()
    }

    #[must_use]
    pub fn last(&self) -> CalendarDate {
        self.quarter.last()
    }

    /// Returns the number of office days in the quarter.
    ///
    /// A date counts once if its
    /// [effective attendance](rollcall_attendance::effective::effective_attendance) is office. Future
    /// dates count too, through a weekday holiday or a manual override to office.
    #[must_use]
    pub fn office_days(&self) -> u8 {
        self.office_days
    }

    #[must_use]
    pub fn quota(&self) -> QuarterlyQuota {
        self.quota
    }

    /// Returns the quota minus [`office_days`](Self::office_days), or 0 if that is negative.
    #[must_use]
    pub fn days_still_required(&self) -> u8 {
        self.days_still_required
    }

    /// Returns the number of dates in the quarter on or after the `today` given to
    /// [`assemble`](Self::assemble), weekends and holidays included.
    ///
    /// This is the whole quarter if it lies in the future, and 0 if it lies in the past.
    #[must_use]
    pub fn days_left(&self) -> u8 {
        self.days_left
    }

    pub fn weekday_holidays(
        &self,
    ) -> impl DoubleEndedIterator<Item = CalendarDate> + ExactSizeIterator + '_ {
        self.weekday_holidays.iter().copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayEntry {
    date: CalendarDate,
    attendance: AttendanceStatus,
    holiday: HolidayStatus,
    manual_override: Option<ManualOverride>,
    regressions: Vec<ObservationNumber>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyHistory {
    days: Vec<DayEntry>,
}

impl DailyHistory {
    #[must_use]
    pub fn assemble(view: &RecordView, threshold: DailyThreshold) -> Self {
        todo!()
    }
}

impl DayEntry {
    #[must_use]
    pub fn date(&self) -> CalendarDate {
        self.date
    }

    #[must_use]
    pub fn attendance(&self) -> AttendanceStatus {
        self.attendance
    }

    #[must_use]
    pub fn holiday(&self) -> HolidayStatus {
        self.holiday
    }

    #[must_use]
    pub fn manual_override(&self) -> Option<&ManualOverride> {
        self.manual_override.as_ref()
    }

    #[must_use]
    pub fn regressions(&self) -> &[ObservationNumber] {
        &self.regressions
    }
}

impl DailyHistory {
    pub fn days(&self) -> impl DoubleEndedIterator<Item = &DayEntry> + ExactSizeIterator + '_ {
        self.days.iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReport {
    path: PathBuf,
    sequence: BackupSequenceNumber,
}

impl BackupReport {
    #[must_use]
    pub fn new(path: PathBuf, sequence: BackupSequenceNumber) -> Self {
        Self { path, sequence }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn sequence(&self) -> BackupSequenceNumber {
        self.sequence
    }
}
