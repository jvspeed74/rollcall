#![expect(unused_variables, reason = "scaffold")]
#![deny(clippy::wildcard_enum_match_arm)]

pub(crate) mod v1;

/// A version of the rules that decide which patterns are valid and what they match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesVersion {
    V1,
}

/// The rules that one [`RulesVersion`] uses in each area of matching.
///
/// A variant of an area is named for the version that introduced it. A later version names an
/// earlier variant for each area whose rules it keeps.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ruleset {
    /// Pattern syntax, suffix normalization, and comparison.
    pub(crate) patterns: PatternRules,
    /// Which suffix sources are admitted.
    pub(crate) sources: SourceRules,
    /// Which adapters an exclusion skips.
    pub(crate) exclusions: ExclusionRules,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PatternRules {
    V1,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SourceRules {
    V1,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum ExclusionRules {
    V1,
}

impl RulesVersion {
    /// The version that a new profile is built with.
    pub const CURRENT: Self = Self::V1;

    pub(crate) fn ruleset(self) -> Ruleset {
        match self {
            Self::V1 => Ruleset {
                patterns: PatternRules::V1,
                sources: SourceRules::V1,
                exclusions: ExclusionRules::V1,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unknown matching-rules version {0}")]
pub struct UnknownRulesVersion(pub u32);

impl TryFrom<u32> for RulesVersion {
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
        assert_eq!(RulesVersion::try_from(1), Ok(RulesVersion::V1));
        for value in [0, 2, u32::MAX] {
            assert_eq!(
                RulesVersion::try_from(value),
                Err(UnknownRulesVersion(value))
            );
        }
    }
}
