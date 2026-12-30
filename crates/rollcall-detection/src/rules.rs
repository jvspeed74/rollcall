#![deny(clippy::wildcard_enum_match_arm)]

//! The versions of the matching rules.
//!
//! A [`DetectionProfile`](super::profile::DetectionProfile) records one [`RulesVersion`] and is
//! applied under it. [`RulesVersion::CURRENT`] is the version to check new patterns under,
//! and a profile takes its version from its pattern list. `u32::from`
//! gives a version's number, and `RulesVersion::try_from` converts a number back, returning
//! [`UnknownRulesVersion`] for a number that names no version.

pub(crate) mod v1;

/// A version of the *matching rules*, which decide which patterns are valid, what they match, which
/// suffix sources are admitted, which adapters an exclusion skips, and the order of classification.
///
/// Once a release has stored observations under a version, neither its rules nor its number may
/// change, because they explain the stored verdicts. A change of behavior takes a new version, and
/// a number is never used again.
///
/// A version that drops a kind of setting must reject that setting, not ignore it. A version that
/// ignored adapter exclusions, for example, would record the office as detected through an adapter
/// that the user had excluded, and that verdict would be permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum RulesVersion {
    V1,
}

/// The rules that one [`RulesVersion`] uses in each area of matching.
///
/// Each field's type is an enum whose variants are named for the version that introduced them. A
/// later version that keeps an area's rules selects the earlier variant.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ruleset {
    /// The order in which classification examines adapters, candidates, and patterns.
    pub(crate) order: OrderRules,
    /// Pattern syntax, suffix normalization, and comparison.
    pub(crate) patterns: PatternRules,
    /// Which suffix sources are admitted.
    pub(crate) sources: SourceRules,
    /// Which adapters an exclusion skips.
    pub(crate) exclusions: ExclusionRules,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum OrderRules {
    V1,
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
    /// The version to check the patterns of a new profile under.
    pub const CURRENT: Self = Self::V1;

    pub(crate) fn ruleset(self) -> Ruleset {
        match self {
            Self::V1 => Ruleset {
                order: OrderRules::V1,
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
        match value {
            1 => Ok(Self::V1),
            _ => Err(UnknownRulesVersion(value)),
        }
    }
}

impl From<RulesVersion> for u32 {
    fn from(value: RulesVersion) -> Self {
        match value {
            RulesVersion::V1 => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    #[test]
    fn rules_version_try_from_rejects_0_and_unknown() {
        assert_eq!(RulesVersion::try_from(1), Ok(RulesVersion::V1));
        for value in [0, 2, u32::MAX] {
            assert_eq!(
                RulesVersion::try_from(value),
                Err(UnknownRulesVersion(value))
            );
        }
    }

    #[test]
    fn from_round_trips_every_version_through_try_from() {
        for version in RulesVersion::iter() {
            assert_eq!(RulesVersion::try_from(u32::from(version)), Ok(version));
        }
    }
}
