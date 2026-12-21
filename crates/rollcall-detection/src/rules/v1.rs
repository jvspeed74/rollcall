//! The functions that version 1 of the matching rules introduces.
//!
//! Once a release stores observations under version 1, the behavior of these functions must not
//! change, because a stored verdict is explained by them. Put a changed rule in a new version.

use crate::classify::{AdapterTrace, CandidateTrace, Classification, Provenance};
use crate::profile::{
    AdapterExclusion, AdmissionPolicy, AdmittedSources, DetectionProfile, ExclusionIndex,
    ExclusionText, OfficePattern, PatternDefect, PatternIndex, PatternList,
};
use crate::snapshot::{Adapter, AdapterIndex, CandidateIndex, OsText, Snapshot, SuffixSource};

/// A DNS suffix in the form that [`matches`](Self::matches) compares: a domain name with its one
/// trailing dot, if it had one, removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedSuffix(String);

impl NormalizedSuffix {
    /// Returns `suffix` normalized, or `None` if it can match no pattern.
    ///
    /// Such a suffix is empty, is ill formed, or is not a domain name once one trailing dot is
    /// removed.
    fn new(suffix: &OsText) -> Option<Self> {
        let text = suffix.to_utf8()?;
        let name = text.strip_suffix('.').unwrap_or(&text);
        is_domain_name(name).then(|| Self(name.to_owned()))
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "for a later version that keeps this normalization"
        )
    )]
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns `true` if the suffix matches `pattern`, treating only the ASCII letters `A` to `Z`
    /// as equal to `a` to `z`.
    ///
    /// A subdomain pattern `*.base` matches a suffix that ends in `.base` after at least one more
    /// label; the base name alone does not match.
    fn matches(&self, pattern: &OfficePattern) -> bool {
        let suffix = self.0.as_bytes();
        match pattern.as_str().strip_prefix('*') {
            // `dot_base` is `.` followed by the base name, so a match ends on a label boundary.
            Some(dot_base) => {
                let dot_base = dot_base.as_bytes();
                suffix.len() > dot_base.len()
                    && suffix[suffix.len() - dot_base.len()..].eq_ignore_ascii_case(dot_base)
            }
            None => suffix.eq_ignore_ascii_case(pattern.as_str().as_bytes()),
        }
    }
}

/// Returns `true` if `text` is one or more nonempty labels separated by single dots, with no
/// character that has the Unicode `White_Space` property.
fn is_domain_name(text: &str) -> bool {
    !text.split('.').any(str::is_empty) && !text.chars().any(char::is_whitespace)
}

/// Returns why `text` is not a valid office pattern, or `None` if it is one.
///
/// Reports one defect for a text that has several; which one is unspecified.
pub(crate) fn pattern_defect(text: &str) -> Option<PatternDefect> {
    if text.is_empty() {
        Some(PatternDefect::Empty)
    } else if text.chars().any(char::is_whitespace) {
        Some(PatternDefect::Whitespace)
    } else if text.ends_with('.') {
        Some(PatternDefect::TrailingDot)
    } else if text.split('.').any(str::is_empty) {
        Some(PatternDefect::EmptyLabel)
    } else if text.strip_prefix("*.").unwrap_or(text).contains('*') {
        Some(PatternDefect::MisplacedStar)
    } else {
        None
    }
}

/// Classifies `snapshot` in the version 1 order: adapters in snapshot order, then each adapter's
/// candidates in order, then the patterns in list order.
///
/// It applies the other areas of the rules through the methods of `profile`, not through this
/// module's functions, so that a later version can keep this order and change another area.
pub(crate) fn classify(profile: &DetectionProfile, snapshot: &Snapshot) -> Classification {
    let mut provenance = None;
    let traces = snapshot
        .adapters()
        .iter()
        .zip((0..=u32::MAX).map(AdapterIndex::new))
        .map(|(adapter, adapter_index)| {
            let excluded_by = profile.exclusion_for(adapter);
            let candidate_traces = adapter
                .candidates()
                .iter()
                .zip((0..=u32::MAX).map(CandidateIndex::new))
                .map(|(candidate, candidate_index)| {
                    let admitted = profile.admits(candidate.source());
                    let pattern_match = profile.pattern_match(candidate.value());
                    // Record only the first admissible match; later candidates are still traced.
                    if let (None, true, Some(pattern), None) =
                        (excluded_by, admitted, pattern_match, provenance)
                    {
                        provenance = Some(Provenance::new(adapter_index, candidate_index, pattern));
                    }
                    CandidateTrace::new(admitted, pattern_match)
                })
                .collect();
            AdapterTrace::new(excluded_by, candidate_traces)
        })
        .collect();
    Classification::new(traces, provenance)
}

/// Returns `true` if `policy` admits suffix candidates from `source`.
pub(crate) fn admits(policy: &AdmissionPolicy, source: SuffixSource) -> bool {
    match (policy.sources(), source) {
        (AdmittedSources::Both, _)
        | (AdmittedSources::PrimaryOnly, SuffixSource::Primary)
        | (AdmittedSources::SearchOnly, SuffixSource::Search) => true,
        (AdmittedSources::PrimaryOnly, SuffixSource::Search)
        | (AdmittedSources::SearchOnly, SuffixSource::Primary) => false,
    }
}

/// Returns the index of the first exclusion in `policy` whose text equals the adapter's whole name
/// (for `Name`) or description (for `Description`), or `None` if none does.
///
/// The comparison treats the ASCII letters `A` to `Z` as equal to `a` to `z` and every other
/// character as equal only to itself, so an ill-formed name or description equals no exclusion.
pub(crate) fn exclusion_for(policy: &AdmissionPolicy, adapter: &Adapter) -> Option<ExclusionIndex> {
    policy
        .exclusions()
        .iter()
        .zip(0..=u32::MAX)
        .find(|(exclusion, _)| match exclusion {
            AdapterExclusion::Name(text) => equals_ignoring_ascii_case(adapter.name(), text),
            AdapterExclusion::Description(text) => {
                equals_ignoring_ascii_case(adapter.description(), text)
            }
        })
        .map(|(_, index)| ExclusionIndex::new(index))
}

/// Returns the index of the first pattern in `patterns` that matches `suffix`, or `None` if none
/// does or `suffix` is empty or malformed.
pub(crate) fn pattern_match(patterns: &PatternList, suffix: &OsText) -> Option<PatternIndex> {
    let suffix = NormalizedSuffix::new(suffix)?;
    patterns
        .as_slice()
        .iter()
        .zip(0..=u32::MAX)
        .find(|(pattern, _)| suffix.matches(pattern))
        .map(|(_, index)| PatternIndex::new(index))
}

fn equals_ignoring_ascii_case(text: &OsText, exclusion: &ExclusionText) -> bool {
    let fold = |unit: u16| {
        if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
            unit + 32
        } else {
            unit
        }
    };
    text.units()
        .iter()
        .copied()
        .map(fold)
        .eq(exclusion.as_str().encode_utf16().map(fold))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::DetectionSettings;
    use crate::rules::RulesVersion;

    fn profile(
        patterns: &[&str],
        sources: &[SuffixSource],
        exclusions: Vec<AdapterExclusion>,
    ) -> DetectionProfile {
        let settings = DetectionSettings {
            patterns: patterns.iter().map(|text| (*text).to_owned()).collect(),
            sources: sources.to_vec(),
            exclusions,
        };
        DetectionProfile::parse(RulesVersion::V1, settings).unwrap()
    }

    fn patterns(texts: &[&str]) -> PatternList {
        profile(texts, &[SuffixSource::Primary], Vec::new())
            .patterns()
            .clone()
    }

    fn adapter(name: &str, description: &str) -> Adapter {
        Adapter::new(name.into(), description.into(), Vec::new(), Vec::new())
    }

    fn exclusion_text(text: &str) -> ExclusionText {
        ExclusionText::new(text.to_owned()).unwrap()
    }

    #[test]
    fn pattern_match_follows_the_matching_rules_table() {
        let lone_surrogate = OsText::new(vec![0xD800]);
        for (pattern, suffix, matches) in [
            ("corp.example", OsText::from("CORP.Example"), true),
            ("corp.example", OsText::from("corp.example."), true),
            ("corp.example", OsText::from("corp.example.."), false),
            ("*.corp.example", OsText::from("a.b.corp.example"), true),
            ("*.corp.example", OsText::from("corp.example"), false),
            ("*.corp.example", OsText::from("evil-corp.example"), false),
            ("corp.example", OsText::from(""), false),
            ("corp.example", lone_surrogate.clone(), false),
            ("ß.example", OsText::from("SS.example"), false),
            ("*.corp.example", OsText::from("a b.corp.example"), false),
            ("corp.example", OsText::from("corp.example\u{3000}"), false),
        ] {
            let expected = matches.then(|| PatternIndex::new(0));
            assert_eq!(
                pattern_match(&patterns(&[pattern]), &suffix),
                expected,
                "{pattern} against {suffix:?}"
            );
        }
    }

    #[test]
    fn pattern_match_returns_the_first_matching_pattern() {
        let list = patterns(&["other.example", "*.corp.example", "host.corp.example"]);
        assert_eq!(
            pattern_match(&list, &OsText::from("host.corp.example")),
            Some(PatternIndex::new(1))
        );
        assert_eq!(pattern_match(&list, &OsText::from("corp.example")), None);
    }

    #[test]
    fn normalized_suffix_new_removes_one_trailing_dot_and_rejects_malformed_text() {
        for (suffix, expected) in [
            (OsText::from("Corp.Example."), Some("Corp.Example")),
            (OsText::from("corp"), Some("corp")),
            // A label may hold any character but a White_Space one, `*` included.
            (OsText::from("*.corp.example"), Some("*.corp.example")),
            (OsText::from(""), None),
            (OsText::from("."), None),
            (OsText::from("corp.example.."), None),
            (OsText::from(".corp.example"), None),
            (OsText::from("corp\u{a0}.example"), None),
            (OsText::new(vec![0x0061, 0xDC00]), None),
        ] {
            assert_eq!(
                NormalizedSuffix::new(&suffix)
                    .as_ref()
                    .map(NormalizedSuffix::as_str),
                expected,
                "{suffix:?}"
            );
        }
    }

    #[test]
    fn admits_follows_each_source_setting() {
        use SuffixSource::{Primary, Search};

        for (sources, primary, search) in [
            (vec![Primary], true, false),
            (vec![Search], false, true),
            (vec![Primary, Search], true, true),
        ] {
            let profile = profile(&["corp.example"], &sources, Vec::new());
            assert_eq!(admits(profile.admission(), Primary), primary, "{sources:?}");
            assert_eq!(admits(profile.admission(), Search), search, "{sources:?}");
        }
    }

    #[test]
    fn exclusion_for_compares_the_selected_text_and_returns_the_first_index() {
        let profile = profile(
            &["corp.example"],
            &[SuffixSource::Primary],
            vec![
                AdapterExclusion::Description(exclusion_text("VPN")),
                AdapterExclusion::Name(exclusion_text("VPN")),
                AdapterExclusion::Name(exclusion_text("vpn")),
            ],
        );
        let policy = profile.admission();

        assert_eq!(
            exclusion_for(policy, &adapter("VPN", "Ethernet")),
            Some(ExclusionIndex::new(1))
        );
        assert_eq!(
            exclusion_for(policy, &adapter("Ethernet", "vpn")),
            Some(ExclusionIndex::new(0))
        );
        assert_eq!(
            exclusion_for(policy, &adapter("Ethernet", "Ethernet")),
            None
        );
        let ill_formed = Adapter::new(
            OsText::new(vec![0x0056, 0x0050, 0x004E, 0xD800]),
            "Ethernet".into(),
            Vec::new(),
            Vec::new(),
        );
        assert_eq!(exclusion_for(policy, &ill_formed), None);
    }

    #[test]
    fn pattern_defect_accepts_exact_and_subdomain_forms() {
        for text in [
            "corp.example",
            "*.corp.example",
            "corp",
            "my-corp.example",
            "host1.example",
            "ß.example",
        ] {
            assert_eq!(pattern_defect(text), None, "input {text:?}");
        }
    }

    #[test]
    fn pattern_defect_rejects_invalid_forms() {
        for text in [
            "*corp.example",
            "a.*.example",
            "**.example",
            "corp..example",
            "corp.example.",
            " corp.example",
            "corp. example",
            "corp\t.example",
            "corp.example\n",
            "corp\u{c}.example",
            "corp\r.example",
            "corp\u{b}.example",
            "corp\u{85}.example",
            "corp\u{a0}.example",
            "corp\u{2003}.example",
            "corp\u{2028}.example",
            "corp\u{3000}.example",
            ".corp.example",
            "*",
            "*.",
            "*.*.example",
            "",
        ] {
            assert!(pattern_defect(text).is_some(), "input {text:?}");
        }
        for (text, defect) in [
            ("", PatternDefect::Empty),
            ("corp..example", PatternDefect::EmptyLabel),
            ("corp.example.", PatternDefect::TrailingDot),
            (" corp.example", PatternDefect::Whitespace),
            ("corp\u{3000}.example", PatternDefect::Whitespace),
            ("*corp.example", PatternDefect::MisplacedStar),
        ] {
            assert_eq!(pattern_defect(text), Some(defect), "input {text:?}");
        }
    }

    mod matching_rules_v1 {
        use super::*;
        use crate::test_util;
        use proptest::prelude::*;
        use proptest::sample::Index;

        /// A generated input with its expected result, decided by how it was built.
        #[derive(Debug, Clone)]
        enum Case {
            Matches(String, Vec<u16>),
            Misses(String, Vec<u16>),
            Invalid(String),
        }

        fn units(text: &str) -> Vec<u16> {
            text.encode_utf16().collect()
        }

        fn labels() -> impl Strategy<Value = Vec<String>> {
            prop::collection::vec("[a-z0-9-]{1,4}", 1..=3)
        }

        fn label() -> impl Strategy<Value = String> {
            "[a-z0-9-]{1,4}".prop_map(String::from)
        }

        /// Flips the case of the ASCII letters whose bit is set in `mask`.
        fn flip(text: &str, mask: u64) -> String {
            text.chars()
                .enumerate()
                .map(|(i, c)| {
                    if mask >> (i % 64) & 1 == 1 && c.is_ascii_alphabetic() {
                        if c.is_ascii_lowercase() {
                            c.to_ascii_uppercase()
                        } else {
                            c.to_ascii_lowercase()
                        }
                    } else {
                        c
                    }
                })
                .collect()
        }

        fn insert(mut units: Vec<u16>, at: Index, unit: u16) -> Vec<u16> {
            let at = at.index(units.len() + 1);
            units.insert(at, unit);
            units
        }

        fn matching() -> impl Strategy<Value = Case> {
            prop_oneof![
                (labels(), any::<u64>(), any::<bool>()).prop_map(|(name, mask, dot)| {
                    let pattern = name.join(".");
                    let suffix = flip(&pattern, mask) + if dot { "." } else { "" };
                    Case::Matches(pattern, units(&suffix))
                }),
                (labels(), labels(), any::<u64>(), any::<bool>()).prop_map(
                    |(base, front, mask, dot)| {
                        let base = base.join(".");
                        let suffix = format!("{}.{base}", front.join("."));
                        let suffix = flip(&suffix, mask) + if dot { "." } else { "" };
                        Case::Matches(format!("*.{base}"), units(&suffix))
                    }
                ),
            ]
        }

        fn missing() -> impl Strategy<Value = Case> {
            let confusable = prop::sample::select(vec![
                ('k', '\u{212A}'),
                ('K', '\u{212A}'),
                ('s', '\u{17F}'),
                ('S', '\u{17F}'),
                ('i', '\u{131}'),
            ]);
            prop_oneof![
                // The base name alone.
                labels().prop_map(|base| {
                    let base = base.join(".");
                    Case::Misses(format!("*.{base}"), units(&base))
                }),
                // Text joined to the base without a dot.
                (labels(), label()).prop_map(|(base, front)| {
                    let base = base.join(".");
                    Case::Misses(format!("*.{base}"), units(&format!("{front}{base}")))
                }),
                // Two trailing dots.
                labels().prop_map(|name| {
                    let pattern = name.join(".");
                    let suffix = format!("{pattern}..");
                    Case::Misses(pattern, units(&suffix))
                }),
                // An empty label.
                labels().prop_map(|name| {
                    let pattern = name.join(".");
                    let suffix = format!(".{pattern}");
                    Case::Misses(pattern, units(&suffix))
                }),
                // A label in front of an exact pattern.
                (labels(), label()).prop_map(|(name, front)| {
                    let pattern = name.join(".");
                    let suffix = format!("{front}.{pattern}");
                    Case::Misses(pattern, units(&suffix))
                }),
                // A letter that full Unicode case folding equates with an ASCII letter.
                (label(), label(), confusable).prop_map(|(before, after, (ascii, other))| {
                    let pattern = format!("{before}{ascii}{after}.example");
                    let suffix = format!("{before}{other}{after}.example");
                    Case::Misses(pattern, units(&suffix))
                }),
                // A lone surrogate inserted anywhere.
                (labels(), any::<Index>()).prop_map(|(name, at)| {
                    let pattern = name.join(".");
                    let suffix = insert(units(&pattern), at, 0xD800);
                    Case::Misses(pattern, suffix)
                }),
                // A lone surrogate in place of U+FFFD, which lossy decoding would produce.
                (label(), label()).prop_map(|(before, after)| {
                    let pattern = format!("{before}\u{FFFD}{after}");
                    let suffix = units(&pattern)
                        .into_iter()
                        .map(|unit| if unit == 0xFFFD { 0xDC00 } else { unit })
                        .collect();
                    Case::Misses(pattern, suffix)
                }),
            ]
        }

        fn invalid() -> impl Strategy<Value = Case> {
            let white_space = prop::sample::select(vec!['\t', '\n', '\u{C}', '\r', ' ']);
            prop_oneof![
                (labels(), 0..3_u8).prop_map(|(name, at)| {
                    let name = name.join(".");
                    Case::Invalid(match at {
                        0 => format!("*{name}"),
                        1 => format!("{name}*"),
                        _ => format!("{name}.*"),
                    })
                }),
                (labels(), label()).prop_map(|(name, next)| {
                    Case::Invalid(format!("{}..{next}", name.join(".")))
                }),
                labels().prop_map(|name| Case::Invalid(format!("{}.", name.join(".")))),
                (labels(), white_space, any::<Index>()).prop_map(|(name, space, at)| {
                    let mut text = name.join(".");
                    let at = at.index(text.len() + 1);
                    text.insert(at, space);
                    Case::Invalid(text)
                }),
            ]
        }

        proptest! {
            #![proptest_config(test_util::config())]

            #[test]
            fn pattern_match_follows_matching_rules_v1(
                case in prop_oneof![matching(), missing(), invalid()]
            ) {
                match case {
                    Case::Matches(pattern, suffix) => prop_assert_eq!(
                        pattern_match(&patterns(&[&pattern]), &OsText::new(suffix)),
                        Some(PatternIndex::new(0))
                    ),
                    Case::Misses(pattern, suffix) => prop_assert_eq!(
                        pattern_match(&patterns(&[&pattern]), &OsText::new(suffix)),
                        None
                    ),
                    Case::Invalid(text) => prop_assert!(pattern_defect(&text).is_some(), "{text:?}"),
                }
            }
        }
    }
}
