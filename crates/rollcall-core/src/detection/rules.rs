//! Matching rules by version.

#![expect(unused_variables, reason = "scaffold")]

use super::profile::OfficePattern;
use super::snapshot::OsText;

pub(crate) mod v1;

/// The version new observations are classified with.
pub const CURRENT: MatchingRulesVersion = MatchingRulesVersion::V1;

/// A revision of the matching rules (D4).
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

/// Whether `text` is a valid office pattern under `version`.
#[expect(dead_code, reason = "scaffold")]
pub(crate) fn is_valid_pattern(version: MatchingRulesVersion, text: &str) -> bool {
    todo!()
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
