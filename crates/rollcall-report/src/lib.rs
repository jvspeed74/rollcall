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

/// The result of one diagnose operation: a [`Snapshot`] of network adapters, classified under a
/// [`DetectionProfile`], and a [`ClockReading`].
///
/// [`assemble`](Self::assemble) is the only constructor. [`adapters`](Self::adapters) walks the
/// snapshot's adapters and their suffix candidates with the classification applied, and
/// [`provenance`](Self::provenance) names the match, if any, by index.
///
/// The clock reading is the instant the diagnose operation captured from the host clock, with the
/// timezone name if the host supplies one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnoseReport {
    clock: ClockReading,
    snapshot: Snapshot,
    profile: DetectionProfile,
    classification: Classification,
}

/// One network adapter in a [`DiagnoseReport`], with the exclusion that applies to it, if any, and
/// its suffix candidates.
#[derive(Debug, Clone, Copy)]
pub struct AdapterDiagnosis<'report> {
    adapter: &'report Adapter,
    trace: &'report AdapterTrace,
    profile: &'report DetectionProfile,
    matched_candidate: Option<CandidateIndex>,
}

/// One suffix candidate of an [`AdapterDiagnosis`], with whether the profile admits its source, the
/// office pattern it matches, if any, and whether it decided the verdict.
#[derive(Debug, Clone, Copy)]
pub struct CandidateDiagnosis<'report> {
    candidate: &'report SuffixCandidate,
    admitted: bool,
    matching_pattern: Option<&'report OfficePattern>,
    is_match: bool,
}

impl DiagnoseReport {
    /// Classifies `snapshot` under `profile` and keeps `clock`, `snapshot`, and `profile` beside
    /// the result.
    ///
    /// Classification runs here, once, so every accessor describes the same classification.
    /// [`verdict`](Self::verdict) and [`provenance`](Self::provenance) equal what
    /// [`DetectionProfile::classify`] returns for the same snapshot and profile.
    ///
    /// The classification records each exclusion and each pattern as a position in `profile`. The
    /// report stores that same `profile`. This is the only constructor, and no method replaces the
    /// profile or the classification, so every recorded position stays valid in the stored
    /// profile.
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

    /// Returns the clock reading given to [`assemble`](Self::assemble).
    #[must_use]
    pub fn clock(&self) -> &ClockReading {
        &self.clock
    }

    /// Returns the profile the snapshot was classified under.
    #[must_use]
    pub fn profile(&self) -> &DetectionProfile {
        &self.profile
    }

    /// Returns [`Detected`](OfficeDetectionVerdict::Detected) if [`provenance`](Self::provenance)
    /// returns `Some`, and [`NotDetected`](OfficeDetectionVerdict::NotDetected) if it returns
    /// `None`.
    #[must_use]
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        self.classification.verdict()
    }

    /// Returns the indexes of the adapter, suffix candidate, and office pattern that decided the
    /// verdict, or `None` if the verdict is
    /// [`NotDetected`](OfficeDetectionVerdict::NotDetected).
    ///
    /// The adapter index is a position among [`adapters`](Self::adapters), the candidate index a
    /// position among that adapter's [`candidates`](AdapterDiagnosis::candidates), and the pattern
    /// index a position among the patterns of [`profile`](Self::profile). To find the matching
    /// candidate without indexing, look for the one whose
    /// [`is_match`](CandidateDiagnosis::is_match) returns `true`.
    #[must_use]
    pub fn provenance(&self) -> Option<Provenance> {
        self.classification.provenance()
    }

    /// Returns one [`AdapterDiagnosis`] for each adapter in the snapshot, excluded adapters
    /// included, in snapshot order.
    pub fn adapters(
        &self,
    ) -> impl DoubleEndedIterator<Item = AdapterDiagnosis<'_>> + ExactSizeIterator + '_ {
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
    /// Returns the adapter this diagnosis describes, borrowed from the report's snapshot.
    #[must_use]
    pub fn adapter(self) -> &'report Adapter {
        self.adapter
    }

    /// Returns the first exclusion, in the profile's order, that applies to the adapter, or `None`
    /// if it is not excluded.
    ///
    /// An excluded adapter's candidates are still listed by [`candidates`](Self::candidates), but
    /// none of them decides the verdict.
    ///
    /// # Panics
    ///
    /// Panics if the profile has no exclusion at the position the classification recorded for
    /// this adapter. [`DiagnoseReport::assemble`] classifies with the profile it stores, and
    /// nothing replaces either afterward, so the position always exists.
    #[must_use]
    pub fn excluded_by(self) -> Option<&'report AdapterExclusion> {
        self.trace.excluded_by().map(|index| {
            self.profile
                .admission()
                .exclusion(index)
                .expect("a classification names exclusions of its own profile")
        })
    }

    /// Returns one [`CandidateDiagnosis`] for each suffix candidate of the adapter, in the
    /// adapter's order.
    ///
    /// # Panics
    ///
    /// Panics when the iterator yields a candidate, if the profile has no pattern at the position
    /// the classification recorded for that candidate. [`DiagnoseReport::assemble`] classifies
    /// with the profile it stores, and nothing replaces either afterward, so the position always
    /// exists.
    pub fn candidates(
        self,
    ) -> impl DoubleEndedIterator<Item = CandidateDiagnosis<'report>> + ExactSizeIterator + 'report
    {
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
    /// Returns the suffix candidate this diagnosis describes, borrowed from the report's snapshot.
    #[must_use]
    pub fn candidate(self) -> &'report SuffixCandidate {
        self.candidate
    }

    /// Returns `true` if the profile admits the candidate's source, whether or not its adapter is
    /// excluded.
    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    /// Returns the first of the profile's office patterns that matches the candidate, or `None` if
    /// none does.
    ///
    /// The pattern is reported even when the candidate is not admitted or its adapter is excluded,
    /// so that a candidate which would have matched is visible. Only
    /// [`is_match`](Self::is_match) says whether the candidate decided the verdict.
    #[must_use]
    pub fn matching_pattern(self) -> Option<&'report OfficePattern> {
        self.matching_pattern
    }

    /// Returns `true` for the candidate that decided the verdict: the first one, in adapter order
    /// and then candidate order, that is admitted, belongs to an adapter that is not excluded, and
    /// matches a pattern.
    ///
    /// Across a report, exactly one candidate returns `true` if [`DiagnoseReport::provenance`] is
    /// `Some`, and none does if it is `None`.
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

#[cfg(test)]
mod tests {
    use SuffixSource::{Primary, Search};
    use jiff::Timestamp;
    use jiff::tz::Offset;
    use proptest::prelude::*;
    use rollcall_core::time::OffsetTimestamp;
    use rollcall_detection::profile::PatternIndex;
    use rollcall_detection::snapshot::{AdapterIndex, SuffixSource};
    use rollcall_detection::test_util::{
        self, adapter, candidate, exclusion_text, profile, profile_and_snapshot,
    };

    use super::*;

    fn clock() -> ClockReading {
        let at = OffsetTimestamp::new(Timestamp::UNIX_EPOCH, Offset::UTC).unwrap();
        ClockReading::new(at, Some("UTC".to_owned()))
    }

    fn provenance(adapter: u32, candidate: u32, pattern: u32) -> Provenance {
        Provenance::new(
            AdapterIndex::new(adapter),
            CandidateIndex::new(candidate),
            PatternIndex::new(pattern),
        )
    }

    /// Lists each candidate's `is_admitted`, `matching_pattern` text, and `is_match` as a tuple,
    /// grouped by adapter.
    fn read_candidates(report: &DiagnoseReport) -> Vec<Vec<(bool, Option<&str>, bool)>> {
        report
            .adapters()
            .map(|adapter| {
                adapter
                    .candidates()
                    .map(|candidate| {
                        (
                            candidate.is_admitted(),
                            candidate.matching_pattern().map(OfficePattern::as_str),
                            candidate.is_match(),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn assemble_reports_exclusion_by_name_and_by_description() {
        let profile = profile(
            &["corp.example"],
            &[Primary],
            vec![
                AdapterExclusion::Name(exclusion_text("vethernet (wsl)")),
                AdapterExclusion::Description(exclusion_text("Hyper-V Virtual Switch")),
            ],
        );
        let snapshot = Snapshot::new(vec![
            adapter("Ethernet", "Intel Ethernet", vec![]),
            adapter(
                "vEthernet (WSL)",
                "Hyper-V Virtual Ethernet Adapter",
                vec![],
            ),
            adapter("Ethernet 2", "Hyper-V Virtual Switch", vec![]),
        ]);

        let report = DiagnoseReport::assemble(clock(), snapshot, profile);

        let excluded: Vec<_> = report
            .adapters()
            .map(|adapter| adapter.excluded_by().cloned())
            .collect();
        assert_eq!(
            excluded,
            vec![
                None,
                Some(AdapterExclusion::Name(exclusion_text("vethernet (wsl)"))),
                Some(AdapterExclusion::Description(exclusion_text(
                    "Hyper-V Virtual Switch"
                ))),
            ]
        );
    }

    #[test]
    fn assemble_reports_admission_per_candidate() {
        let profile = profile(&["corp.example"], &[Primary], vec![]);
        let snapshot = Snapshot::new(vec![adapter(
            "Ethernet",
            "Intel Ethernet",
            vec![
                candidate("a.example", Primary),
                candidate("b.example", Search),
                candidate("c.example", Primary),
            ],
        )]);

        let report = DiagnoseReport::assemble(clock(), snapshot, profile);

        let admitted: Vec<_> = report
            .adapters()
            .flat_map(AdapterDiagnosis::candidates)
            .map(CandidateDiagnosis::is_admitted)
            .collect();
        assert_eq!(admitted, [true, false, true]);
    }

    #[test]
    fn assemble_reports_matching_pattern_of_unadmitted_candidate() {
        let profile = profile(
            &["corp.example"],
            &[Primary],
            vec![AdapterExclusion::Name(exclusion_text("Lab"))],
        );
        let snapshot = Snapshot::new(vec![
            adapter(
                "Ethernet",
                "Intel Ethernet",
                vec![
                    candidate("lab.example", Primary),
                    candidate("corp.example", Search),
                ],
            ),
            adapter(
                "Lab",
                "Intel Ethernet #2",
                vec![candidate("corp.example", Primary)],
            ),
        ]);

        let report = DiagnoseReport::assemble(clock(), snapshot, profile);

        assert_eq!(
            read_candidates(&report),
            vec![
                vec![(true, None, false), (false, Some("corp.example"), false)],
                vec![(true, Some("corp.example"), false)],
            ]
        );
        assert_eq!(report.provenance(), None);
        assert_eq!(report.verdict(), OfficeDetectionVerdict::NotDetected);
    }

    #[test]
    fn assemble_marks_first_match_only() {
        let profile = profile(&["corp.example"], &[Primary, Search], vec![]);
        let snapshot = Snapshot::new(vec![
            adapter(
                "Ethernet",
                "Intel Ethernet",
                vec![
                    candidate("x.example", Primary),
                    candidate("corp.example", Primary),
                    candidate("corp.example", Search),
                ],
            ),
            adapter(
                "Wi-Fi",
                "Intel Wireless",
                vec![candidate("corp.example", Primary)],
            ),
        ]);

        let report = DiagnoseReport::assemble(clock(), snapshot, profile);

        assert_eq!(
            read_candidates(&report),
            vec![
                vec![
                    (true, None, false),
                    (true, Some("corp.example"), true),
                    (true, Some("corp.example"), false),
                ],
                vec![(true, Some("corp.example"), false)],
            ]
        );
        assert_eq!(report.provenance(), Some(provenance(0, 1, 0)));
        assert_eq!(report.verdict(), OfficeDetectionVerdict::Detected);
    }

    #[test]
    fn assemble_keeps_snapshot_order_of_adapters_and_candidates() {
        let snapshot = Snapshot::new(vec![
            adapter(
                "Wi-Fi",
                "Intel Wireless",
                vec![
                    candidate("b.example", Search),
                    candidate("a.example", Primary),
                ],
            ),
            adapter("Ethernet", "Intel Ethernet", vec![]),
            adapter(
                "Ethernet 2",
                "Intel Ethernet #2",
                vec![candidate("c.example", Primary)],
            ),
        ]);
        let profile = profile(&["corp.example"], &[Primary, Search], vec![]);

        let report = DiagnoseReport::assemble(clock(), snapshot.clone(), profile);

        let adapters = report.adapters();
        assert_eq!(adapters.len(), snapshot.adapters().len());
        for (diagnosis, expected) in adapters.zip(snapshot.adapters()) {
            assert_eq!(diagnosis.adapter(), expected);
            let candidates = diagnosis.candidates();
            assert_eq!(candidates.len(), expected.candidates().len());
            for (candidate, expected) in candidates.zip(expected.candidates()) {
                assert_eq!(candidate.candidate(), expected);
            }
        }
    }

    #[test]
    fn assemble_keeps_clock_reading() {
        let profile = profile(&["corp.example"], &[Primary], vec![]);

        let report = DiagnoseReport::assemble(clock(), Snapshot::new(vec![]), profile);

        assert_eq!(report.clock(), &clock());
        assert_eq!(report.clock().timezone_name(), Some("UTC"));
    }

    #[test]
    fn assemble_of_empty_snapshot_reports_no_adapters() {
        let profile = profile(&["corp.example"], &[Primary], vec![]);

        let report = DiagnoseReport::assemble(clock(), Snapshot::new(vec![]), profile);

        assert_eq!(report.adapters().len(), 0);
        assert_eq!(report.provenance(), None);
        assert_eq!(report.verdict(), OfficeDetectionVerdict::NotDetected);
    }

    #[test]
    fn adapters_reversed_gives_the_forward_order_backwards() {
        let profile = profile(&["corp.example"], &[Primary, Search], vec![]);
        let snapshot = Snapshot::new(vec![
            adapter(
                "Ethernet",
                "Intel Ethernet",
                vec![
                    candidate("x.example", Primary),
                    candidate("corp.example", Primary),
                    candidate("corp.example", Search),
                ],
            ),
            adapter(
                "Wi-Fi",
                "Intel Wireless",
                vec![candidate("corp.example", Primary)],
            ),
        ]);
        let report = DiagnoseReport::assemble(clock(), snapshot, profile);

        let forward: Vec<Vec<bool>> = report
            .adapters()
            .map(|adapter| {
                adapter
                    .candidates()
                    .map(CandidateDiagnosis::is_match)
                    .collect()
            })
            .collect();
        let mut backward: Vec<Vec<bool>> = report
            .adapters()
            .rev()
            .map(|adapter| {
                let mut flags: Vec<bool> = adapter
                    .candidates()
                    .rev()
                    .map(CandidateDiagnosis::is_match)
                    .collect();
                flags.reverse();
                flags
            })
            .collect();
        backward.reverse();

        assert_eq!(forward, vec![vec![false, true, false], vec![false]]);
        assert_eq!(backward, forward);
    }

    proptest! {
        #![proptest_config(test_util::config())]

        #[test]
        fn assemble_agrees_with_classify_on_verdict_and_provenance(
            (profile, snapshot) in profile_and_snapshot()
        ) {
            let classification = profile.classify(&snapshot);

            let report = DiagnoseReport::assemble(clock(), snapshot, profile);

            prop_assert_eq!(report.verdict(), classification.verdict());
            prop_assert_eq!(report.provenance(), classification.provenance());
        }

        #[test]
        fn assemble_marks_exactly_the_candidate_that_provenance_names(
            (profile, snapshot) in profile_and_snapshot()
        ) {
            let report = DiagnoseReport::assemble(clock(), snapshot, profile);
            let provenance = report.provenance();

            let mut marked = Vec::new();
            for (adapter_position, adapter) in report.adapters().enumerate() {
                for (candidate_position, candidate) in adapter.candidates().enumerate() {
                    if candidate.is_match() {
                        prop_assert!(adapter.excluded_by().is_none());
                        prop_assert!(candidate.is_admitted());
                        prop_assert_eq!(
                            candidate.matching_pattern(),
                            provenance.and_then(|found| report.profile().patterns().get(found.pattern()))
                        );
                        marked.push((adapter_position, candidate_position));
                    }
                }
            }

            let named: Vec<_> = provenance
                .into_iter()
                .map(|found| {
                    (
                        usize::try_from(found.adapter().get()).unwrap(),
                        usize::try_from(found.candidate().get()).unwrap(),
                    )
                })
                .collect();
            prop_assert_eq!(marked, named);
        }
    }
}
