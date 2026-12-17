#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use super::rules::{MatchingRulesVersion, PatternDefect};
use super::snapshot::{OsText, SuffixSource};

/// A domain-name pattern, supplied by the user, that identifies the office network.
///
/// A *domain name* is one or more nonempty labels separated by single dots, such as
/// `corp.example`. A label contains no character with the Unicode `White_Space` property, such as
/// U+0020, U+00A0, or U+3000. A pattern takes one of two forms:
///
/// - An *exact* pattern is a domain name without `*`. It matches that name only.
/// - A *subdomain* pattern is `*.` followed by a domain name without `*`, its *base name*, such
///   as `*.corp.example`. It matches any name formed by adding one or more labels in front of
///   the base name, such as `host.corp.example` or `a.b.corp.example`. It does not match the base
///   name itself, nor a name that only ends in the same characters, such as `evil-corp.example`.
///
/// Matching removes one trailing dot from a DNS suffix before comparing, so `corp.example`
/// matches the suffix `corp.example.`. It treats the ASCII letters `A` to `Z` as equal to `a` to
/// `z` and every other character as equal only to itself. A DNS suffix matches no pattern if it is
/// empty, is not valid UTF-16, or is not a domain name once that dot is removed.
///
/// [`DetectionProfile::parse`] rejects every other pattern text and reports a [`PatternDefect`].
/// Rejected texts include an empty one and one with an empty label, a trailing dot, a `White_Space`
/// character, or `*` anywhere but as a whole leftmost label. These are the rules of
/// [`MatchingRulesVersion::V1`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

/// The office patterns of a [`DetectionProfile`]. A list holds at least one pattern.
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
    /// Every rejected pattern, not only the first.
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
    /// Returns the position of the first pattern in the list that matches `suffix` under `rules`.
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn first_match(&self, rules: MatchingRulesVersion, suffix: &OsText) -> Option<u32> {
        todo!()
    }

    /// Returns the patterns in the order [`classify`](crate::detection::classify::classify) tries
    /// them.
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
    /// Validates `settings` into a profile that uses version `rules` of the matching rules.
    ///
    /// # Errors
    ///
    /// Returns [`ProfileErrors`] listing every problem found, not only the first:
    ///
    /// - [`ProfileError::InvalidPatterns`] holds each text that is not a valid [`OfficePattern`].
    /// - [`ProfileError::NoPatterns`] means `settings.patterns` is empty.
    /// - [`ProfileError::NoSources`] means `settings.sources` is empty.
    /// - [`ProfileError::EmptyExclusion`] means an exclusion has an empty name or kind.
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
