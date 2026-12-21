//! The detection profile: the office patterns, the admission policy, and the version of the
//! matching rules that applies them.
//!
//! [`DetectionProfile::parse`] turns [`DetectionSettings`] into a [`DetectionProfile`], or into
//! [`ProfileErrors`]. An [`ExclusionText`] is checked earlier, when it is built, so a caller that
//! reports every problem must collect each [`EmptyExclusionError`] itself.

#![deny(clippy::wildcard_enum_match_arm)]

use super::classify::Classification;
use super::rules::{ExclusionRules, OrderRules, PatternRules, RulesVersion, SourceRules, v1};
use super::snapshot::{Adapter, OsText, Snapshot, SuffixSource};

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
/// [`RulesVersion::V1`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

/// The office patterns of a [`DetectionProfile`]. A list holds at least one pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternList {
    patterns: Vec<OfficePattern>,
}

/// The position of a pattern in [`PatternList::as_slice`], counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PatternIndex(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmittedSources {
    PrimaryOnly,
    SearchOnly,
    Both,
}

/// The text that an [`AdapterExclusion`] compares with an adapter's name or description.
///
/// It is never empty, because empty text would exclude every adapter whose name or description is
/// empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusionText(String);

/// The error returned by [`ExclusionText::new`] for empty text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an adapter exclusion has an empty text")]
pub struct EmptyExclusionError;

/// A rule that excludes every adapter whose name or description, as the variant selects, equals the
/// variant's text as a whole.
///
/// The comparison treats the ASCII letters `A` through `Z` as equal to `a` through `z`, and every
/// other character as equal only to itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterExclusion {
    Name(ExclusionText),
    Description(ExclusionText),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionPolicy {
    sources: AdmittedSources,
    exclusions: Vec<AdapterExclusion>,
}

/// The position of an exclusion in [`AdmissionPolicy::exclusions`], counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExclusionIndex(u32);

/// The office patterns, the admission policy, and the version of the matching rules under which
/// both apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionProfile {
    rules_version: RulesVersion,
    patterns: PatternList,
    admission: AdmissionPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionSettings {
    pub patterns: Vec<String>,
    pub sources: Vec<SuffixSource>,
    pub exclusions: Vec<AdapterExclusion>,
}

/// Why a text is not a valid [`OfficePattern`].
///
/// A text with several defects is reported with only one of them, and which one is unspecified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PatternDefect {
    #[error("the pattern is empty")]
    Empty,
    #[error("a label is empty")]
    EmptyLabel,
    #[error("the pattern ends in a dot")]
    TrailingDot,
    /// The text contains a character with the Unicode `White_Space` property, such as U+0020,
    /// U+00A0, or U+3000.
    #[error("the pattern contains whitespace")]
    Whitespace,
    /// The text contains `*` somewhere other than in a leading `*.`. The text `*` alone is such a
    /// text.
    #[error("`*` is allowed only in a leading `*.`")]
    MisplacedStar,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{}`: {defect}", .text.escape_debug())]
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

impl ExclusionText {
    /// Wraps `text` as an [`ExclusionText`], keeping it unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`EmptyExclusionError`] if `text` is empty. Text that holds only white space is not
    /// empty.
    pub fn new(text: String) -> Result<Self, EmptyExclusionError> {
        if text.is_empty() {
            Err(EmptyExclusionError)
        } else {
            Ok(Self(text))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl OfficePattern {
    fn parse(rules_version: RulesVersion, text: String) -> Result<Self, InvalidPattern> {
        let defect = match rules_version.ruleset().patterns {
            PatternRules::V1 => v1::pattern_defect(&text),
        };

        match defect {
            Some(defect) => Err(InvalidPattern { text, defect }),
            None => Ok(Self(text)),
        }
    }

    /// Returns the pattern text exactly as the user supplied it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatternList {
    fn parse(rules_version: RulesVersion, texts: Vec<String>) -> Result<Self, ProfileError> {
        if texts.is_empty() {
            return Err(ProfileError::NoPatterns);
        }

        let mut patterns = Vec::with_capacity(texts.len());
        let mut invalid = Vec::new();
        for text in texts {
            match OfficePattern::parse(rules_version, text) {
                Ok(pattern) => patterns.push(pattern),
                Err(error) => invalid.push(error),
            }
        }

        if invalid.is_empty() {
            Ok(Self { patterns })
        } else {
            Err(ProfileError::InvalidPatterns(invalid))
        }
    }

    /// Returns the patterns in the order of [`DetectionSettings::patterns`], repeats included,
    /// which is the order [`DetectionProfile::classify`] tries them.
    #[must_use]
    pub fn as_slice(&self) -> &[OfficePattern] {
        &self.patterns
    }

    /// Returns the pattern at `index`, or `None` if `index` is past the last pattern.
    #[must_use]
    pub fn get(&self, index: PatternIndex) -> Option<&OfficePattern> {
        self.patterns.get(usize::try_from(index.get()).ok()?)
    }
}

impl PatternIndex {
    #[must_use]
    pub fn new(index: u32) -> Self {
        Self(index)
    }

    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

impl ExclusionIndex {
    #[must_use]
    pub fn new(index: u32) -> Self {
        Self(index)
    }

    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

impl AdmittedSources {
    fn from_sources(sources: &[SuffixSource]) -> Result<Self, ProfileError> {
        let mut primary = false;
        let mut search = false;
        for source in sources {
            match source {
                SuffixSource::Primary => primary = true,
                SuffixSource::Search => search = true,
            }
        }

        match (primary, search) {
            (true, true) => Ok(Self::Both),
            (true, false) => Ok(Self::PrimaryOnly),
            (false, true) => Ok(Self::SearchOnly),
            (false, false) => Err(ProfileError::NoSources),
        }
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

    /// Returns the exclusion at `index`, or `None` if `index` is past the last exclusion.
    #[must_use]
    pub fn exclusion(&self, index: ExclusionIndex) -> Option<&AdapterExclusion> {
        self.exclusions.get(usize::try_from(index.get()).ok()?)
    }
}

impl DetectionProfile {
    /// Validates `settings` into a profile that uses `rules_version` of the matching rules.
    ///
    /// Patterns are checked under `rules_version`. The profile records the version, and its
    /// patterns and admission policy are later applied under it. Exclusions are not checked here,
    /// because each [`ExclusionText`] is checked when it is built.
    ///
    /// # Errors
    ///
    /// Returns [`ProfileErrors`] listing every problem found, not only the first:
    ///
    /// - [`ProfileError::InvalidPatterns`] holds each text that is not a valid [`OfficePattern`].
    /// - [`ProfileError::NoPatterns`] means `settings.patterns` is empty.
    /// - [`ProfileError::NoSources`] means `settings.sources` is empty.
    pub fn parse(
        rules_version: RulesVersion,
        settings: DetectionSettings,
    ) -> Result<Self, ProfileErrors> {
        let patterns = PatternList::parse(rules_version, settings.patterns);
        let sources = AdmittedSources::from_sources(&settings.sources);

        match (patterns, sources) {
            (Ok(patterns), Ok(sources)) => Ok(Self {
                rules_version,
                patterns,
                admission: AdmissionPolicy {
                    sources,
                    exclusions: settings.exclusions,
                },
            }),
            (patterns, sources) => Err(ProfileErrors(
                patterns.err().into_iter().chain(sources.err()).collect(),
            )),
        }
    }

    #[must_use]
    pub fn rules_version(&self) -> RulesVersion {
        self.rules_version
    }

    #[must_use]
    pub fn patterns(&self) -> &PatternList {
        &self.patterns
    }

    #[must_use]
    pub fn admission(&self) -> &AdmissionPolicy {
        &self.admission
    }

    /// Classifies `snapshot` under this profile's office patterns and its version of the matching
    /// rules.
    ///
    /// Adapters are examined in snapshot order, skipping excluded ones. Within an adapter, admitted
    /// suffix candidates are examined in order, each against the patterns in list order. The first
    /// adapter, candidate, and pattern that match form the match of the returned
    /// [`Classification`].
    ///
    /// The result lists every adapter and candidate, including excluded and unadmitted ones, so
    /// classification does not stop at the match: every candidate of every adapter is checked
    /// against the patterns until one pattern matches it.
    #[must_use]
    pub fn classify(&self, snapshot: &Snapshot) -> Classification {
        match self.rules_version.ruleset().order {
            OrderRules::V1 => v1::classify(self, snapshot),
        }
    }

    /// Returns `true` if the admission policy admits suffix candidates from `source`.
    pub(crate) fn admits(&self, source: SuffixSource) -> bool {
        match self.rules_version.ruleset().sources {
            SourceRules::V1 => v1::admits(&self.admission, source),
        }
    }

    /// Returns the index of an exclusion that applies to `adapter`, or `None` if the adapter is
    /// not excluded.
    pub(crate) fn exclusion_for(&self, adapter: &Adapter) -> Option<ExclusionIndex> {
        match self.rules_version.ruleset().exclusions {
            ExclusionRules::V1 => v1::exclusion_for(&self.admission, adapter),
        }
    }

    /// Returns the index of the first pattern that matches `suffix`, or `None` if none does.
    pub(crate) fn pattern_match(&self, suffix: &OsText) -> Option<PatternIndex> {
        match self.rules_version.ruleset().patterns {
            PatternRules::V1 => v1::pattern_match(&self.patterns, suffix),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exclusion_text(text: &str) -> ExclusionText {
        ExclusionText::new(text.to_owned()).unwrap()
    }

    #[test]
    fn parse_reports_every_invalid_pattern() {
        let settings = |patterns: &[&str]| DetectionSettings {
            patterns: patterns.iter().map(|text| (*text).to_owned()).collect(),
            sources: vec![SuffixSource::Primary],
            exclusions: Vec::new(),
        };
        assert_eq!(
            DetectionProfile::parse(
                RulesVersion::CURRENT,
                settings(&["a..example", "corp.example", "*"])
            ),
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
            DetectionProfile::parse(RulesVersion::CURRENT, settings(&[])),
            Err(ProfileErrors(vec![ProfileError::NoPatterns]))
        );
    }

    #[test]
    fn parse_reports_every_kind_of_problem_at_once() {
        let settings = DetectionSettings {
            patterns: vec!["*".to_owned()],
            sources: Vec::new(),
            exclusions: Vec::new(),
        };
        assert_eq!(
            DetectionProfile::parse(RulesVersion::CURRENT, settings),
            Err(ProfileErrors(vec![
                ProfileError::InvalidPatterns(vec![InvalidPattern {
                    text: "*".to_owned(),
                    defect: PatternDefect::MisplacedStar,
                }]),
                ProfileError::NoSources,
            ]))
        );
    }

    #[test]
    fn parse_keeps_patterns_and_exclusions_in_order() {
        let exclusions = vec![
            AdapterExclusion::Name(exclusion_text("VPN")),
            AdapterExclusion::Description(exclusion_text("Example Tunnel Adapter")),
        ];
        let settings = DetectionSettings {
            patterns: vec!["corp.example".to_owned(), "*.Corp.Example".to_owned()],
            sources: vec![SuffixSource::Search],
            exclusions: exclusions.clone(),
        };

        let profile = DetectionProfile::parse(RulesVersion::CURRENT, settings).unwrap();

        let patterns: Vec<&str> = profile
            .patterns()
            .as_slice()
            .iter()
            .map(OfficePattern::as_str)
            .collect();
        assert_eq!(patterns, ["corp.example", "*.Corp.Example"]);
        assert_eq!(profile.admission().exclusions(), exclusions);
        assert_eq!(profile.admission().sources(), AdmittedSources::SearchOnly);
        assert_eq!(profile.rules_version(), RulesVersion::CURRENT);
    }

    #[test]
    fn from_sources_maps_each_selection() {
        use SuffixSource::{Primary, Search};

        for (sources, expected) in [
            (vec![Primary], Ok(AdmittedSources::PrimaryOnly)),
            (vec![Search], Ok(AdmittedSources::SearchOnly)),
            (vec![Search, Primary], Ok(AdmittedSources::Both)),
            (vec![Primary, Primary], Ok(AdmittedSources::PrimaryOnly)),
            (vec![], Err(ProfileError::NoSources)),
        ] {
            assert_eq!(
                AdmittedSources::from_sources(&sources),
                expected,
                "{sources:?}"
            );
        }
    }

    #[test]
    fn exclusion_text_new_rejects_only_empty_text() {
        assert_eq!(ExclusionText::new(String::new()), Err(EmptyExclusionError));
        for text in [" ", "VPN"] {
            assert_eq!(exclusion_text(text).as_str(), text);
        }
    }

    #[test]
    fn to_string_escapes_invisible_characters_in_a_pattern() {
        let error = InvalidPattern {
            text: "corp.example\u{a0}\u{1b}\0".to_owned(),
            defect: PatternDefect::Whitespace,
        };
        assert_eq!(
            error.to_string(),
            r"`corp.example\u{a0}\u{1b}\0`: the pattern contains whitespace"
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
             `a..example`: a label is empty; `*`: `*` is allowed only in a leading `*.`; \
             no suffix source is admitted"
        );
    }
}
