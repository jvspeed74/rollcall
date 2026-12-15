//! The pattern list, the admission policy, and the rules version that classify a snapshot.

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use super::rules::MatchingRulesVersion;
use super::snapshot::{Adapter, OsText, SuffixSource};

/// An office pattern, exactly as the user supplied it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

/// The nonempty, ordered pattern list, with the rules version that accepted every pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternList {
    rules: MatchingRulesVersion,
    patterns: Vec<OfficePattern>,
}

/// The suffix sources that may produce a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmittedSources {
    PrimaryOnly,
    SearchOnly,
    Both,
}

/// An adapter that is never considered, named by its exact name or kind.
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
    patterns: PatternList,
    admission: AdmissionPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("invalid office patterns: {0:?}")]
    InvalidPatterns(Vec<String>),
    #[error("the pattern list is empty")]
    NoPatterns,
    #[error("no suffix source is admitted")]
    NoSources,
    #[error("an adapter exclusion has an empty text")]
    EmptyExclusion,
}

impl OfficePattern {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatternList {
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn first_match(&self, suffix: &OsText) -> Option<u32> {
        todo!()
    }

    #[must_use]
    pub fn rules(&self) -> MatchingRulesVersion {
        self.rules
    }

    #[must_use]
    pub fn patterns(&self) -> &[OfficePattern] {
        &self.patterns
    }

    /// Checks every text under `rules`. This is the only way to build a pattern.
    ///
    /// # Errors
    ///
    /// Returns [`ProfileError::NoPatterns`] if `texts` is empty, and
    /// [`ProfileError::InvalidPatterns`] naming every text that `rules` rejects.
    pub fn new(rules: MatchingRulesVersion, texts: Vec<String>) -> Result<Self, ProfileError> {
        todo!()
    }
}

impl AdmittedSources {
    /// # Errors
    ///
    /// Returns [`ProfileError::NoSources`] if `sources` is empty.
    pub fn from_sources(sources: &[SuffixSource]) -> Result<Self, ProfileError> {
        todo!()
    }
}

impl AdmissionPolicy {
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn admits(&self, source: SuffixSource) -> bool {
        todo!()
    }

    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn exclusion_for(&self, adapter: &Adapter) -> Option<u32> {
        todo!()
    }

    #[must_use]
    pub fn sources(&self) -> AdmittedSources {
        self.sources
    }

    #[must_use]
    pub fn exclusions(&self) -> &[AdapterExclusion] {
        &self.exclusions
    }

    /// # Errors
    ///
    /// Returns [`ProfileError::EmptyExclusion`] if an exclusion has an empty text (D17).
    pub fn new(
        sources: AdmittedSources,
        exclusions: Vec<AdapterExclusion>,
    ) -> Result<Self, ProfileError> {
        todo!()
    }
}

impl DetectionProfile {
    #[must_use]
    pub fn patterns(&self) -> &PatternList {
        &self.patterns
    }

    #[must_use]
    pub fn admission(&self) -> &AdmissionPolicy {
        &self.admission
    }

    #[must_use]
    pub fn new(patterns: PatternList, admission: AdmissionPolicy) -> Self {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::rules::CURRENT;

    #[test]
    #[ignore = "scaffold"]
    fn pattern_list_new_reports_every_invalid_pattern() {
        let texts = ["a..example", "corp.example", "*"].map(str::to_owned);
        assert_eq!(
            PatternList::new(CURRENT, texts.to_vec()),
            Err(ProfileError::InvalidPatterns(vec![
                "a..example".to_owned(),
                "*".to_owned()
            ]))
        );
        assert_eq!(
            PatternList::new(CURRENT, Vec::new()),
            Err(ProfileError::NoPatterns)
        );
    }
}
