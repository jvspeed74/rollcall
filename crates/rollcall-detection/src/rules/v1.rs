#![expect(unused_variables, reason = "scaffold")]
#![cfg_attr(not(test), expect(dead_code, reason = "scaffold"))]

//! The functions that version 1 of the matching rules introduces.
//!
//! Once a release stores observations under version 1, the behavior of these functions must not
//! change, because a stored verdict is explained by them. Put a changed rule in a new version.

use crate::classify::Classification;
use crate::profile::{
    AdapterExclusion, AdmissionPolicy, AdmittedSources, DetectionProfile, ExclusionIndex,
    ExclusionText, OfficePattern, PatternDefect, PatternIndex, PatternList,
};
use crate::snapshot::{Adapter, OsText, Snapshot, SuffixSource};

/// A DNS suffix in the form that [`matches`](Self::matches) compares: a domain name, left after
/// removing one trailing dot if the suffix has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedSuffix(String);

impl NormalizedSuffix {
    /// Returns `suffix` normalized, or `None` if it can match no pattern.
    ///
    /// Such a suffix is empty, is not valid UTF-16, or is not a domain name once one trailing dot is
    /// removed.
    fn new(suffix: &OsText) -> Option<Self> {
        let text = suffix.to_utf8()?;
        let name = text.strip_suffix('.').unwrap_or(&text);
        is_domain_name(name).then(|| Self(name.to_owned()))
    }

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
    todo!()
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
/// or description, as the exclusion selects, or `None` if none does.
///
/// The comparison treats the ASCII letters `A` to `Z` as equal to `a` to `z` and every other
/// character as equal only to itself, so a name that is not valid UTF-16 equals no exclusion.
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
}
