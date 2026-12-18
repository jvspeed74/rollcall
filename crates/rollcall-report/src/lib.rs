#![expect(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rollcall_backup::BackupSequenceNumber;
use rollcall_core::attendance::effective::{AttendanceStatus, HolidayStatus};
use rollcall_core::attendance::policy::{DailyThreshold, QuarterlyQuota, ReportingPolicy};
use rollcall_core::attendance::qualification::{DailyQualification, DayCounts};
use rollcall_core::attendance::quarter::Quarter;
use rollcall_core::attendance::view::RecordView;
use rollcall_core::calendar::ManualOverride;
use rollcall_core::detection::classify::{
    AdapterTrace, Classification, OfficeDetectionVerdict, Provenance,
};
use rollcall_core::detection::profile::{AdapterExclusion, DetectionProfile, OfficePattern};
use rollcall_core::detection::snapshot::{Adapter, Snapshot, SuffixCandidate};
use rollcall_core::observation::{NewObservation, ObservationNumber};
use rollcall_core::time::{CalendarDate, ClockReading};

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
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        todo!()
    }

    #[must_use]
    pub fn matched(&self) -> Option<Provenance> {
        todo!()
    }

    pub fn adapters(&self) -> impl ExactSizeIterator<Item = AdapterDiagnosis<'_>> + '_ {
        // Placeholder that yields nothing until this method is implemented. A lone `todo!()` does
        // not compile as an `impl ExactSizeIterator` body, so the `todo!()` count omits this.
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
        // Placeholder, as in `DiagnoseReport::adapters`.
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
    verdict: OfficeDetectionVerdict,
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

/// Summarizes the quarter that `view` spans, counting the days left from `today`.
///
/// # Panics
///
/// Panics if `view` does not span exactly one calendar quarter.
#[must_use]
pub fn assemble_quarter_summary(
    view: &RecordView,
    today: CalendarDate,
    policy: ReportingPolicy,
) -> QuarterSummary {
    todo!()
}

impl QuarterSummary {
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
    /// [effective attendance](rollcall_core::attendance::effective::effective_attendance) is office. Future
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
    /// [`assemble_quarter_summary`], weekends and holidays included.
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

#[must_use]
pub fn assemble_daily_history(view: &RecordView, threshold: DailyThreshold) -> DailyHistory {
    todo!()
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
