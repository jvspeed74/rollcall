use super::profile::{ExclusionIndex, PatternIndex};
use super::snapshot::{AdapterIndex, CandidateIndex};

/// The result of classifying a snapshot: a trace of every adapter, in snapshot order, and the
/// *match*, if there is one.
///
/// The match is the first admitted suffix candidate, of an adapter that is not excluded, that
/// matches an office pattern, together with the first pattern it matches. [`Provenance`] holds its
/// indexes. [`DetectionProfile::classify`](super::profile::DetectionProfile::classify) returns
/// this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    traces: Vec<AdapterTrace>,
    provenance: Option<Provenance>,
}

/// What classification found for one adapter: the exclusion that applies to it, if any, and a
/// trace for each of its suffix candidates, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterTrace {
    excluded_by: Option<ExclusionIndex>,
    candidate_traces: Vec<CandidateTrace>,
}

/// What classification found for one suffix candidate: whether its source is admitted, and the
/// first pattern it matches.
///
/// The pattern is recorded even when the candidate is not admitted or its adapter is excluded, so
/// that a would-be match can be shown. Only an admitted candidate of an adapter that is not
/// excluded can form the match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateTrace {
    admitted: bool,
    pattern_match: Option<PatternIndex>,
}

/// The indexes of the adapter, suffix candidate, and office pattern that form a match.
///
/// The adapter index refers to [`Snapshot::adapters`](super::snapshot::Snapshot::adapters),
/// the candidate index to that adapter's
/// [`candidates`](super::snapshot::Adapter::candidates), and the pattern index to
/// [`PatternList::as_slice`](super::profile::PatternList::as_slice) on the profile's pattern list.
/// Excluded adapters and unadmitted candidates keep their places in these lists.
///
/// [`Provenance::new`] accepts any indexes. Whether they refer to an adapter, candidate, and pattern
/// is known only beside a particular snapshot and profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Provenance {
    adapter: AdapterIndex,
    candidate: CandidateIndex,
    pattern: PatternIndex,
}

/// The outcome of one inspection: whether it matched an office pattern.
///
/// A verdict describes one observation, not a date. A
/// [`NotDetected`](Self::NotDetected) verdict does not by itself make its date
/// `Remote`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeDetectionVerdict {
    /// An [`OfficePattern`](super::profile::OfficePattern) matched an admitted DNS suffix of an
    /// adapter that is not excluded.
    Detected,
    /// No pattern matched, or the inspection failed.
    NotDetected,
}

impl Classification {
    pub(crate) fn new(traces: Vec<AdapterTrace>, provenance: Option<Provenance>) -> Self {
        Self { traces, provenance }
    }

    /// Returns one trace per adapter in the snapshot, in snapshot order.
    #[must_use]
    pub fn traces(&self) -> &[AdapterTrace] {
        &self.traces
    }

    /// Returns the first match, or `None` if nothing matched.
    #[must_use]
    pub fn provenance(&self) -> Option<Provenance> {
        self.provenance
    }

    /// Returns [`OfficeDetectionVerdict::Detected`] exactly when
    /// [`provenance`](Self::provenance) returns `Some`.
    #[must_use]
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        match self.provenance {
            Some(_) => OfficeDetectionVerdict::Detected,
            None => OfficeDetectionVerdict::NotDetected,
        }
    }
}

impl AdapterTrace {
    pub(crate) fn new(
        excluded_by: Option<ExclusionIndex>,
        candidate_traces: Vec<CandidateTrace>,
    ) -> Self {
        Self {
            excluded_by,
            candidate_traces,
        }
    }

    /// Returns the index of the exclusion that applies to the adapter, or `None` if it is not
    /// excluded.
    #[must_use]
    pub fn excluded_by(&self) -> Option<ExclusionIndex> {
        self.excluded_by
    }

    #[must_use]
    pub fn is_excluded(&self) -> bool {
        self.excluded_by.is_some()
    }

    #[must_use]
    pub fn candidate_traces(&self) -> &[CandidateTrace] {
        &self.candidate_traces
    }
}

impl CandidateTrace {
    pub(crate) fn new(admitted: bool, pattern_match: Option<PatternIndex>) -> Self {
        Self {
            admitted,
            pattern_match,
        }
    }

    /// Returns `true` if the profile admits the candidate's source, whether or not its adapter is
    /// excluded.
    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    /// Returns the index of the first pattern that the candidate matches, whether or not it could
    /// form the match.
    #[must_use]
    pub fn pattern_match(self) -> Option<PatternIndex> {
        self.pattern_match
    }
}

impl Provenance {
    #[must_use]
    pub fn new(adapter: AdapterIndex, candidate: CandidateIndex, pattern: PatternIndex) -> Self {
        Self {
            adapter,
            candidate,
            pattern,
        }
    }

    #[must_use]
    pub fn adapter(self) -> AdapterIndex {
        self.adapter
    }

    #[must_use]
    pub fn candidate(self) -> CandidateIndex {
        self.candidate
    }

    #[must_use]
    pub fn pattern(self) -> PatternIndex {
        self.pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{AdapterExclusion, AdmittedSources, DetectionProfile, DetectionSettings};
    use crate::rules::RulesVersion;
    use crate::snapshot::{Adapter, OsText, Snapshot, SuffixCandidate, SuffixSource};
    use crate::test_util::{self, adapter, candidate, exclusion_text, profile};
    use SuffixSource::{Primary, Search};

    /// A candidate trace read through its accessors: admitted, and the pattern it matches.
    type CandidateRead = (bool, Option<PatternIndex>);
    use proptest::prelude::*;

    fn provenance(adapter: u32, candidate: u32, pattern: u32) -> Provenance {
        Provenance::new(
            AdapterIndex::new(adapter),
            CandidateIndex::new(candidate),
            PatternIndex::new(pattern),
        )
    }

    fn both() -> [SuffixSource; 2] {
        [Primary, Search]
    }

    #[test]
    fn classify_first_adapter_wins() {
        let profile = profile(&["corp.example"], &both(), Vec::new());
        let snapshot = Snapshot::new(vec![
            adapter("Ethernet", "", vec![candidate("corp.example", Primary)]),
            adapter("Wi-Fi", "", vec![candidate("corp.example", Primary)]),
        ]);

        assert_eq!(
            profile.classify(&snapshot).provenance(),
            Some(provenance(0, 0, 0))
        );
    }

    #[test]
    fn classify_first_candidate_within_adapter_wins() {
        // The second candidate matches an earlier pattern, but candidates come before patterns.
        let profile = profile(&["b.example", "a.example"], &both(), Vec::new());
        let snapshot = Snapshot::new(vec![adapter(
            "Ethernet",
            "",
            vec![
                candidate("other.example", Primary),
                candidate("a.example", Search),
                candidate("b.example", Search),
            ],
        )]);

        assert_eq!(
            profile.classify(&snapshot).provenance(),
            Some(provenance(0, 1, 1))
        );
    }

    #[test]
    fn classify_first_pattern_in_list_order_wins() {
        let profile = profile(
            &["other.example", "host.corp.example", "*.corp.example"],
            &both(),
            Vec::new(),
        );
        let snapshot = Snapshot::new(vec![adapter(
            "Ethernet",
            "",
            vec![candidate("host.corp.example", Primary)],
        )]);

        assert_eq!(
            profile.classify(&snapshot).provenance(),
            Some(provenance(0, 0, 1))
        );
    }

    #[test]
    fn classify_skips_excluded_adapter_by_name() {
        let profile = profile(
            &["corp.example"],
            &both(),
            vec![AdapterExclusion::Name(exclusion_text("VPN"))],
        );
        let snapshot = Snapshot::new(vec![
            adapter("VPN", "", vec![candidate("corp.example", Primary)]),
            adapter("Ethernet", "", vec![candidate("corp.example", Primary)]),
        ]);

        let classification = profile.classify(&snapshot);

        assert_eq!(classification.provenance(), Some(provenance(1, 0, 0)));
        assert!(classification.traces()[0].is_excluded());
        assert_eq!(
            classification.traces()[0].excluded_by(),
            Some(ExclusionIndex::new(0))
        );
    }

    #[test]
    fn classify_ignores_unadmitted_source() {
        for (admitted, other) in [(Primary, Search), (Search, Primary)] {
            let profile = profile(&["corp.example"], &[admitted], Vec::new());
            let snapshot = Snapshot::new(vec![adapter(
                "Ethernet",
                "",
                vec![candidate("corp.example", other)],
            )]);

            let classification = profile.classify(&snapshot);

            assert_eq!(classification.provenance(), None, "{admitted:?}");
            assert_eq!(
                classification.verdict(),
                OfficeDetectionVerdict::NotDetected
            );
        }
    }

    #[test]
    fn classify_empty_snapshot_is_office_not_detected() {
        let profile = profile(&["corp.example"], &both(), Vec::new());

        let classification = profile.classify(&Snapshot::new(Vec::new()));

        assert_eq!(
            classification.verdict(),
            OfficeDetectionVerdict::NotDetected
        );
        assert_eq!(classification.provenance(), None);
        assert_eq!(classification.traces(), []);
    }

    #[test]
    fn classification_trace_lists_every_adapter_and_candidate() {
        let profile = profile(
            &["corp.example"],
            &[Primary],
            vec![AdapterExclusion::Description(exclusion_text("Tunnel"))],
        );
        let snapshot = Snapshot::new(vec![
            adapter("VPN", "Tunnel", vec![candidate("corp.example", Primary)]),
            adapter("Wi-Fi", "", Vec::new()),
            adapter(
                "Ethernet",
                "",
                vec![
                    candidate("corp.example", Search),
                    candidate("", Primary),
                    candidate("CORP.example.", Primary),
                ],
            ),
        ]);

        let classification = profile.classify(&snapshot);

        let matched = Some(PatternIndex::new(0));
        assert_eq!(
            classification,
            Classification::new(
                vec![
                    AdapterTrace::new(
                        Some(ExclusionIndex::new(0)),
                        vec![CandidateTrace::new(true, matched)],
                    ),
                    AdapterTrace::new(None, Vec::new()),
                    AdapterTrace::new(
                        None,
                        vec![
                            CandidateTrace::new(false, matched),
                            CandidateTrace::new(true, None),
                            CandidateTrace::new(true, matched),
                        ],
                    ),
                ],
                Some(provenance(2, 2, 0)),
            )
        );
        assert_eq!(classification.verdict(), OfficeDetectionVerdict::Detected);

        // The same trace, read through the public accessors.
        let read: Vec<(bool, Vec<CandidateRead>)> = classification
            .traces()
            .iter()
            .map(|trace| {
                let candidates = trace
                    .candidate_traces()
                    .iter()
                    .map(|candidate| (candidate.is_admitted(), candidate.pattern_match()))
                    .collect();
                (trace.is_excluded(), candidates)
            })
            .collect();
        assert_eq!(
            read,
            [
                (true, vec![(true, matched)]),
                (false, Vec::new()),
                (false, vec![(false, matched), (true, None), (true, matched)]),
            ]
        );
    }

    #[test]
    fn classify_exclusion_matches_whole_text_not_prefix() {
        let profile = profile(
            &["corp.example"],
            &both(),
            vec![AdapterExclusion::Description(exclusion_text(
                "Microsoft Hyper-V Network Adapter",
            ))],
        );
        let snapshot = Snapshot::new(vec![adapter(
            "Ethernet",
            "Microsoft Hyper-V Network Adapter #3",
            vec![candidate("corp.example", Primary)],
        )]);

        let classification = profile.classify(&snapshot);

        assert!(!classification.traces()[0].is_excluded());
        assert_eq!(classification.provenance(), Some(provenance(0, 0, 0)));
    }

    #[test]
    fn classify_exclusion_folds_only_ascii_case() {
        let profile = profile(
            &["corp.example"],
            &both(),
            vec![
                AdapterExclusion::Name(exclusion_text("vpn")),
                AdapterExclusion::Name(exclusion_text("ß")),
            ],
        );
        let snapshot = Snapshot::new(vec![
            adapter("VPN", "", vec![candidate("corp.example", Primary)]),
            adapter("SS", "", vec![candidate("corp.example", Primary)]),
        ]);

        let classification = profile.classify(&snapshot);

        assert_eq!(
            classification.traces()[0].excluded_by(),
            Some(ExclusionIndex::new(0))
        );
        assert!(!classification.traces()[1].is_excluded());
        assert_eq!(classification.provenance(), Some(provenance(1, 0, 0)));
    }

    #[test]
    fn classify_accepts_4096_unit_candidate() {
        let profile = profile(&["corp.example"], &both(), Vec::new());
        for unit in [u16::from(b'a'), 0xD800] {
            let snapshot = Snapshot::new(vec![Adapter::new(
                "Ethernet".into(),
                "".into(),
                vec![SuffixCandidate::new(OsText::new(vec![unit; 4096]), Primary)],
                Vec::new(),
            )]);

            let classification = profile.classify(&snapshot);

            assert_eq!(
                classification.verdict(),
                OfficeDetectionVerdict::NotDetected,
                "{unit:#x}"
            );
        }
    }

    /// The oracle's own reading of the matching rules, written without the code under test.
    mod oracle {
        use super::*;

        fn fold(text: &str) -> String {
            text.to_ascii_lowercase()
        }

        pub(super) fn excluded(profile: &DetectionProfile, adapter: &Adapter) -> bool {
            profile.admission().exclusions().iter().any(|exclusion| {
                let (text, field) = match exclusion {
                    AdapterExclusion::Name(text) => (text, adapter.name()),
                    AdapterExclusion::Description(text) => (text, adapter.description()),
                };
                field
                    .to_utf8()
                    .is_some_and(|field| fold(&field) == fold(text.as_str()))
            })
        }

        pub(super) fn admitted(profile: &DetectionProfile, source: SuffixSource) -> bool {
            let sources = profile.admission().sources();
            sources == AdmittedSources::Both
                || (sources == AdmittedSources::PrimaryOnly) == (source == Primary)
        }

        pub(super) fn matches(pattern: &str, suffix: &OsText) -> bool {
            let Some(text) = suffix.to_utf8() else {
                return false;
            };
            let name = text.strip_suffix('.').unwrap_or(&text);
            let valid = name.split('.').all(|label| !label.is_empty())
                && !name.chars().any(char::is_whitespace);
            let (name, pattern) = (fold(name), fold(pattern));
            valid
                && match pattern.strip_prefix("*.") {
                    Some(base) => name.ends_with(&format!(".{base}")),
                    None => name == pattern,
                }
        }

        /// Tries every adapter, candidate, and pattern in order and returns the first adapter,
        /// candidate, and pattern that match.
        pub(super) fn first_match(
            profile: &DetectionProfile,
            snapshot: &Snapshot,
        ) -> Option<Provenance> {
            for (a, adapter) in (0..).zip(snapshot.adapters()) {
                if excluded(profile, adapter) {
                    continue;
                }
                for (c, candidate) in (0..).zip(adapter.candidates()) {
                    if !admitted(profile, candidate.source()) {
                        continue;
                    }
                    for (p, pattern) in (0..).zip(profile.patterns().as_slice()) {
                        if matches(pattern.as_str(), candidate.value()) {
                            return Some(provenance(a, c, p));
                        }
                    }
                }
            }
            None
        }
    }

    fn settings_of(profile: &DetectionProfile) -> DetectionSettings {
        let sources = match profile.admission().sources() {
            AdmittedSources::PrimaryOnly => vec![Primary],
            AdmittedSources::SearchOnly => vec![Search],
            AdmittedSources::Both => vec![Primary, Search],
        };
        DetectionSettings {
            patterns: profile
                .patterns()
                .as_slice()
                .iter()
                .map(|pattern| pattern.as_str().to_owned())
                .collect(),
            sources,
            exclusions: profile.admission().exclusions().to_vec(),
        }
    }

    proptest! {
        #![proptest_config(test_util::config())]

        #[test]
        fn classification_is_first_admissible_match(
            (profile, snapshot) in test_util::profile_and_snapshot()
        ) {
            let classification = profile.classify(&snapshot);
            let expected = oracle::first_match(&profile, &snapshot);
            prop_assert_eq!(classification.provenance(), expected);
            prop_assert_eq!(classification.traces().len(), snapshot.adapters().len());

            let Some(found) = expected else {
                return Ok(());
            };

            // Appending adapters changes nothing.
            let mut adapters = snapshot.adapters().to_vec();
            adapters.extend_from_slice(snapshot.adapters());
            prop_assert_eq!(
                profile.classify(&Snapshot::new(adapters)).provenance(),
                Some(found)
            );

            // Appending patterns changes nothing.
            let mut settings = settings_of(&profile);
            let extra: Vec<String> = settings.patterns.iter().rev().cloned().collect();
            settings.patterns.extend(extra);
            let longer = DetectionProfile::parse(RulesVersion::CURRENT, settings).unwrap();
            prop_assert_eq!(longer.classify(&snapshot).provenance(), Some(found));

            // Prepending an excluded adapter shifts the adapter position by 1.
            if let Some(exclusion) = profile.admission().exclusions().first() {
                let excluded = match exclusion {
                    AdapterExclusion::Name(text) => {
                        adapter(text.as_str(), "", vec![candidate("x", Primary)])
                    }
                    AdapterExclusion::Description(text) => {
                        adapter("", text.as_str(), vec![candidate("x", Primary)])
                    }
                };
                let mut adapters = vec![excluded];
                adapters.extend_from_slice(snapshot.adapters());
                let shifted = Provenance::new(
                    AdapterIndex::new(found.adapter().get() + 1),
                    found.candidate(),
                    found.pattern(),
                );
                prop_assert_eq!(
                    profile.classify(&Snapshot::new(adapters)).provenance(),
                    Some(shifted)
                );
            }
        }
    }
}
