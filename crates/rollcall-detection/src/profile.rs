//! The *detection profile*, which is what classification applies to a snapshot: a list of office
//! patterns, an admission policy, and a version of the matching rules. The *admission policy* says
//! which suffix sources may produce a match and which adapters to skip.
//!
//! [`DetectionProfile::new`] cannot fail, because its parts are already valid. Patterns are checked
//! by [`PatternList::parse`], the set of suffix sources by [`AdmittedSources::new`], and each
//! exclusion's text by [`ExclusionText::new`]. No function checks all three, so a caller that
//! reports every problem calls each of them and combines the errors.

#![deny(clippy::wildcard_enum_match_arm)]

use super::classify::Classification;
use super::rules::{ExclusionRules, OrderRules, PatternRules, RulesVersion, SourceRules, v1};
use super::snapshot::{Adapter, OsText, Snapshot, SuffixSource};

/// A pattern for the DNS suffixes that identify the office network: one domain name, or every name
/// under one.
///
/// A *domain name* is one or more nonempty labels separated by single dots, such as `corp.example`,
/// in which no character has the Unicode `White_Space` property (U+0020, U+00A0, and U+3000 have
/// it). A pattern has one of two forms:
///
/// - An *exact* pattern is a domain name with no `*`. It matches that name and no other.
/// - A *subdomain* pattern is `*.` followed by a domain name with no `*`, its *base name*. It
///   matches the names that add one or more labels in front of the base name: `*.corp.example`
///   matches `host.corp.example` and `a.b.corp.example`, but neither `corp.example` nor
///   `evil-corp.example`.
///
/// [`PatternList::parse`] is the only source of values of this type. It rejects every other text
/// with a [`PatternDefect`], including an empty text, a trailing dot, an empty label, and a `*`
/// anywhere but in a leading `*.`. It places no other limit on the characters of a label.
///
/// Matching first removes one trailing dot from the DNS suffix. It then treats the ASCII letters
/// `A` to `Z` as equal to `a` to `z`, and every other character as equal only to itself. A suffix
/// matches no pattern if it is empty, is not valid UTF-16, or is not a domain name after that
/// removal.
///
/// These forms and comparisons are those of [`RulesVersion::V1`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

/// A nonempty, ordered list of office patterns, validated under one version of the matching rules.
///
/// [`PatternList::parse`] is the only way to build one, so every pattern in a list passed the
/// checks of the version that the list records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternList {
    rules_version: RulesVersion,
    patterns: Vec<OfficePattern>,
}

/// The index of a pattern in [`PatternList::as_slice`], counted from 0.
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

/// The index of an exclusion in [`AdmissionPolicy::exclusions`], counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExclusionIndex(u32);

/// The office patterns, the admission policy, and the version of the matching rules under which
/// both apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionProfile {
    patterns: PatternList,
    admission: AdmissionPolicy,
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

/// One text that is not a valid office pattern, with its index and its defect.
///
/// [`Display`](std::fmt::Display) writes the text, escaped as [`str::escape_debug`] does so that
/// invisible characters show, and then the defect. The `text` field is not escaped.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{}`: {defect}", .text.escape_debug())]
pub struct InvalidPattern {
    /// The index of `text` among all the texts passed to [`PatternList::parse`], valid ones
    /// included, starting at 0.
    pub index: usize,
    pub text: String,
    pub defect: PatternDefect,
}

/// The reason that a sequence of texts does not form a [`PatternList`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PatternListError {
    #[error("the pattern list is empty")]
    Empty,
    /// At least one text is not a valid pattern. Holds every such text, in ascending
    /// [`InvalidPattern::index`] order.
    #[error("invalid office patterns: {}", join(.0))]
    Invalid(Vec<InvalidPattern>),
}

/// The error that [`AdmittedSources::new`] returns when it is given no suffix source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no suffix source is admitted")]
pub struct NoSourcesError;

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
    /// Returns the pattern text exactly as the user supplied it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatternList {
    /// Builds a list from `texts`, checking each under `rules_version`.
    ///
    /// Each text is stored unchanged, and repeats are not removed.
    ///
    /// # Errors
    ///
    /// Returns [`PatternListError::Invalid`] if any text is not a valid [`OfficePattern`]; it holds
    /// every such text, not only the first. Returns [`PatternListError::Empty`] if `texts` yields
    /// nothing.
    pub fn parse(
        rules_version: RulesVersion,
        texts: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, PatternListError> {
        let mut patterns = Vec::new();
        let mut invalid = Vec::new();
        for (index, text) in texts.into_iter().map(Into::into).enumerate() {
            let defect = match rules_version.ruleset().patterns {
                PatternRules::V1 => v1::pattern_defect(&text),
            };
            match defect {
                None => patterns.push(OfficePattern(text)),
                Some(defect) => invalid.push(InvalidPattern {
                    index,
                    text,
                    defect,
                }),
            }
        }

        if !invalid.is_empty() {
            Err(PatternListError::Invalid(invalid))
        } else if patterns.is_empty() {
            Err(PatternListError::Empty)
        } else {
            Ok(Self {
                rules_version,
                patterns,
            })
        }
    }

    /// Returns the `rules_version` that was passed to [`PatternList::parse`].
    #[must_use]
    pub fn rules_version(&self) -> RulesVersion {
        self.rules_version
    }

    /// Returns one pattern for each text passed to [`PatternList::parse`], in the same order.
    ///
    /// [`DetectionProfile::classify`] tries the patterns in this order, so of several that match a
    /// suffix, the earliest is the one in the match.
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
    /// Returns the variant that admits exactly the sources found in `sources`, in any order and
    /// with any number of repeats.
    ///
    /// # Errors
    ///
    /// Returns [`NoSourcesError`] if `sources` yields nothing.
    pub fn new(sources: impl IntoIterator<Item = SuffixSource>) -> Result<Self, NoSourcesError> {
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
            (false, false) => Err(NoSourcesError),
        }
    }
}

impl AdmissionPolicy {
    #[must_use]
    pub fn new(sources: AdmittedSources, exclusions: Vec<AdapterExclusion>) -> Self {
        Self {
            sources,
            exclusions,
        }
    }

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
    /// Combines `patterns` and `admission` into a profile, taking its version of the matching rules
    /// from `patterns`.
    ///
    /// `admission` records no version of its own and is applied under that one.
    #[must_use]
    pub fn new(patterns: PatternList, admission: AdmissionPolicy) -> Self {
        Self {
            patterns,
            admission,
        }
    }

    #[must_use]
    pub fn rules_version(&self) -> RulesVersion {
        self.patterns.rules_version()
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
        match self.rules_version().ruleset().order {
            OrderRules::V1 => v1::classify(self, snapshot),
        }
    }

    /// Returns `true` if the admission policy admits suffix candidates from `source`.
    pub(crate) fn admits(&self, source: SuffixSource) -> bool {
        match self.rules_version().ruleset().sources {
            SourceRules::V1 => v1::admits(&self.admission, source),
        }
    }

    /// Returns the index of an exclusion that applies to `adapter`, or `None` if the adapter is
    /// not excluded.
    pub(crate) fn exclusion_for(&self, adapter: &Adapter) -> Option<ExclusionIndex> {
        match self.rules_version().ruleset().exclusions {
            ExclusionRules::V1 => v1::exclusion_for(&self.admission, adapter),
        }
    }

    /// Returns the index of the first pattern that matches `suffix`, or `None` if none does.
    pub(crate) fn pattern_match(&self, suffix: &OsText) -> Option<PatternIndex> {
        match self.rules_version().ruleset().patterns {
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
    fn parse_reports_every_invalid_pattern_with_its_index() {
        let parse = |texts: &[&str]| {
            let texts = texts.iter().map(|text| (*text).to_owned());
            PatternList::parse(RulesVersion::CURRENT, texts)
        };
        assert_eq!(
            parse(&["a..example", "corp.example", "*"]),
            Err(PatternListError::Invalid(vec![
                InvalidPattern {
                    index: 0,
                    text: "a..example".to_owned(),
                    defect: PatternDefect::EmptyLabel,
                },
                InvalidPattern {
                    index: 2,
                    text: "*".to_owned(),
                    defect: PatternDefect::MisplacedStar,
                },
            ]))
        );
        assert_eq!(parse(&[]), Err(PatternListError::Empty));
    }

    #[test]
    fn new_keeps_patterns_and_exclusions_in_order() {
        let exclusions = vec![
            AdapterExclusion::Name(exclusion_text("VPN")),
            AdapterExclusion::Description(exclusion_text("Example Tunnel Adapter")),
        ];
        let texts = vec!["corp.example".to_owned(), "*.Corp.Example".to_owned()];
        let profile = DetectionProfile::new(
            PatternList::parse(RulesVersion::CURRENT, texts).unwrap(),
            AdmissionPolicy::new(AdmittedSources::SearchOnly, exclusions.clone()),
        );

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
    fn new_maps_each_selection() {
        use SuffixSource::{Primary, Search};

        for (sources, expected) in [
            (vec![Primary], Ok(AdmittedSources::PrimaryOnly)),
            (vec![Search], Ok(AdmittedSources::SearchOnly)),
            (vec![Search, Primary], Ok(AdmittedSources::Both)),
            (vec![Primary, Primary], Ok(AdmittedSources::PrimaryOnly)),
            (vec![], Err(NoSourcesError)),
        ] {
            assert_eq!(
                AdmittedSources::new(sources.clone()),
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
            index: 0,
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
        let error = PatternListError::Invalid(vec![
            InvalidPattern {
                index: 0,
                text: "a..example".to_owned(),
                defect: PatternDefect::EmptyLabel,
            },
            InvalidPattern {
                index: 1,
                text: "*".to_owned(),
                defect: PatternDefect::MisplacedStar,
            },
        ]);
        assert_eq!(
            error.to_string(),
            "invalid office patterns: `a..example`: a label is empty; \
             `*`: `*` is allowed only in a leading `*.`"
        );
    }
}
