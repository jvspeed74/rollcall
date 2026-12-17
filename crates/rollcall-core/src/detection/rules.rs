#![expect(unused_variables, reason = "scaffold")]
#![deny(clippy::wildcard_enum_match_arm)]

use super::profile::{AdapterExclusion, AdmissionPolicy, OfficePattern, ProfileError};
use super::snapshot::{Adapter, OsText, SuffixSource};

pub(crate) mod v1;

pub const CURRENT: MatchingRulesVersion = MatchingRulesVersion::V1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchingRulesVersion {
    V1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedSuffix {
    rules: MatchingRulesVersion,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unknown matching-rules version {0}")]
pub struct UnknownRulesVersion(pub u32);

/// Why a text is not a valid [`OfficePattern`].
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
    #[error("`*` is not a whole leftmost label")]
    MisplacedStar,
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn check_pattern(
    version: MatchingRulesVersion,
    text: &str,
) -> Result<(), PatternDefect> {
    match version {
        MatchingRulesVersion::V1 => v1::check_pattern(text),
    }
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn check_exclusion(
    version: MatchingRulesVersion,
    exclusion: &AdapterExclusion,
) -> Result<(), ProfileError> {
    match version {
        MatchingRulesVersion::V1 => v1::check_exclusion(exclusion),
    }
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn admits(
    version: MatchingRulesVersion,
    policy: &AdmissionPolicy,
    source: SuffixSource,
) -> bool {
    match version {
        MatchingRulesVersion::V1 => v1::admits(policy, source),
    }
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn exclusion_for(
    version: MatchingRulesVersion,
    policy: &AdmissionPolicy,
    adapter: &Adapter,
) -> Option<u32> {
    match version {
        MatchingRulesVersion::V1 => v1::exclusion_for(policy, adapter),
    }
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn normalize_suffix(
    version: MatchingRulesVersion,
    suffix: &OsText,
) -> Option<NormalizedSuffix> {
    todo!()
}

#[expect(dead_code, reason = "scaffold")]
pub(crate) fn pattern_matches(pattern: &OfficePattern, suffix: &NormalizedSuffix) -> bool {
    todo!()
}

impl TryFrom<u32> for MatchingRulesVersion {
    type Error = UnknownRulesVersion;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "scaffold"]
    fn rules_version_try_from_rejects_0_and_unknown() {
        assert_eq!(
            MatchingRulesVersion::try_from(1),
            Ok(MatchingRulesVersion::V1)
        );
        for value in [0, 2, u32::MAX] {
            assert_eq!(
                MatchingRulesVersion::try_from(value),
                Err(UnknownRulesVersion(value))
            );
        }
    }
}
