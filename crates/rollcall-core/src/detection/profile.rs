#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use super::rules::{MatchingRulesVersion, PatternDefect};
use super::snapshot::{OsText, SuffixSource};

/// A domain-name pattern, supplied by the user, that identifies the office network.
///
/// A pattern takes one of two forms:
///
/// - An *exact* pattern, such as `corp.example`, contains no `*`. It matches only a DNS suffix
///   equal to it.
/// - A *subdomain* pattern is `*.` followed by a domain name without `*`, its *base name*, such
///   as `*.corp.example`. It matches a DNS suffix formed by adding one or more labels in front of
///   the base name, such as `host.corp.example` or `a.b.corp.example`. It does not match the base
///   name itself, nor a name that only ends in the same characters, such as `evil-corp.example`.
///
/// Matching treats the ASCII letters `A` to `Z` as equal to `a` to `z` and every other character
/// as equal only to itself. An empty or malformed DNS suffix matches no pattern.
///
/// Any other text is invalid, and [`DetectionProfile::parse`] rejects it with a
/// [`PatternDefect`]. In particular, `*` is valid only as a whole leftmost label, and a pattern
/// that is empty, ends in a dot, has an empty label, or contains whitespace is invalid. This
/// describes version 1 of the matching rules, [`MatchingRulesVersion::V1`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternList {
    patterns: Vec<OfficePattern>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmittedSources {
    PrimaryOnly,
    SearchOnly,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterExclusion {
    Name(String),
    Kind(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionPolicy {
    sources: AdmittedSources,
    exclusions: Vec<AdapterExclusion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionProfile {
    rules: MatchingRulesVersion,
    patterns: PatternList,
    admission: AdmissionPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionSettings {
    pub patterns: Vec<String>,
    pub sources: Vec<SuffixSource>,
    pub exclusions: Vec<AdapterExclusion>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{text}`: {defect}")]
pub struct InvalidPattern {
    pub text: String,
    pub defect: PatternDefect,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("invalid office patterns: {}", join(.0))]
    InvalidPatterns(Vec<InvalidPattern>),
    #[error("the pattern list is empty")]
    NoPatterns,
    #[error("no suffix source is admitted")]
    NoSources,
    #[error("an adapter exclusion has an empty text")]
    EmptyExclusion,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid detection settings: {}", join(.0))]
pub struct ProfileErrors(pub Vec<ProfileError>);

fn join<T: ToString>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

impl OfficePattern {
    /// Returns the pattern text exactly as the user supplied it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatternList {
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn first_match(&self, rules: MatchingRulesVersion, suffix: &OsText) -> Option<u32> {
        todo!()
    }

    /// Returns the patterns in list order.
    #[must_use]
    pub fn patterns(&self) -> &[OfficePattern] {
        &self.patterns
    }
}

impl AdmittedSources {
    #[expect(dead_code, reason = "scaffold")]
    fn from_sources(sources: &[SuffixSource]) -> Result<Self, ProfileError> {
        todo!()
    }
}

impl AdmissionPolicy {
    #[must_use]
    pub fn sources(&self) -> AdmittedSources {
        self.sources
    }

    #[must_use]
    pub fn exclusions(&self) -> &[AdapterExclusion] {
        &self.exclusions
    }
}

impl DetectionProfile {
    pub fn parse(
        rules: MatchingRulesVersion,
        settings: DetectionSettings,
    ) -> Result<Self, ProfileErrors> {
        todo!()
    }

    #[must_use]
    pub fn rules(&self) -> MatchingRulesVersion {
        self.rules
    }

    #[must_use]
    pub fn patterns(&self) -> &PatternList {
        &self.patterns
    }

    #[must_use]
    pub fn admission(&self) -> &AdmissionPolicy {
        &self.admission
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::rules::CURRENT;

    #[test]
    #[ignore = "scaffold"]
    fn parse_reports_every_invalid_pattern() {
        let settings = |patterns: &[&str]| DetectionSettings {
            patterns: patterns.iter().map(|text| (*text).to_owned()).collect(),
            sources: vec![SuffixSource::Primary],
            exclusions: Vec::new(),
        };
        assert_eq!(
            DetectionProfile::parse(CURRENT, settings(&["a..example", "corp.example", "*"])),
            Err(ProfileErrors(vec![ProfileError::InvalidPatterns(vec![
                InvalidPattern {
                    text: "a..example".to_owned(),
                    defect: PatternDefect::EmptyLabel,
                },
                InvalidPattern {
                    text: "*".to_owned(),
                    defect: PatternDefect::MisplacedStar,
                },
            ])]))
        );
        assert_eq!(
            DetectionProfile::parse(CURRENT, settings(&[])),
            Err(ProfileErrors(vec![ProfileError::NoPatterns]))
        );
    }

    #[test]
    fn to_string_names_each_pattern_and_its_defect() {
        let errors = ProfileErrors(vec![
            ProfileError::InvalidPatterns(vec![
                InvalidPattern {
                    text: "a..example".to_owned(),
                    defect: PatternDefect::EmptyLabel,
                },
                InvalidPattern {
                    text: "*".to_owned(),
                    defect: PatternDefect::MisplacedStar,
                },
            ]),
            ProfileError::NoSources,
        ]);
        assert_eq!(
            errors.to_string(),
            "invalid detection settings: invalid office patterns: \
             `a..example`: a label is empty; `*`: `*` is not a whole leftmost label; \
             no suffix source is admitted"
        );
    }
}
