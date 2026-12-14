//! The pattern list, the admission policy, and the rules version that classify a snapshot.

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use super::rules::MatchingRulesVersion;
use super::snapshot::SuffixSource;

/// An office pattern, exactly as the user supplied it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficePattern(String);

/// The nonempty, ordered pattern list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternList(Vec<OfficePattern>);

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
    rules: MatchingRulesVersion,
    patterns: PatternList,
    admission: AdmissionPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("`{0}` is not a valid office pattern")]
    InvalidPattern(String),
    #[error("the pattern list is empty")]
    NoPatterns,
    #[error("no suffix source is admitted")]
    NoSources,
    #[error("an adapter exclusion has an empty text")]
    EmptyExclusion,
}

impl OfficePattern {
    /// # Errors
    ///
    /// Returns [`ProfileError::InvalidPattern`] if the current rules reject `text`.
    pub fn new(text: String) -> Result<Self, ProfileError> {
        todo!()
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatternList {
    /// # Errors
    ///
    /// Returns [`ProfileError::NoPatterns`] if `patterns` is empty.
    pub fn new(patterns: Vec<OfficePattern>) -> Result<Self, ProfileError> {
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
    pub fn new(
        rules: MatchingRulesVersion,
        patterns: PatternList,
        admission: AdmissionPolicy,
    ) -> Self {
        todo!()
    }
}
