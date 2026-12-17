//! The settings that drive an invocation, and the validation that produces them.
//!
//! [`parse_and_validate`] turns the text of a configuration document into a [`Configuration`],
//! or into a [`ConfigError`] that reports every rejected setting. A [`Configuration`] holds
//! the [`ReportingPolicy`] (a [`QuarterlyQuota`] and a [`DailyThreshold`]), the detection profile,
//! and the resolved store and backup directories.
//!
//! [`QuarterlyQuota::new`] and [`DailyThreshold::new`] validate a single integer and report a
//! failure as a [`ValueError`].

mod document;

use std::num::NonZeroU32;

use crate::detection::profile::DetectionProfile;
use crate::paths::{BackupDirectory, HostPaths, StoreDirectory};

/// The number of office days required in every quarter, from 0 to 92 inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuarterlyQuota(u8);

/// The number of office observations a date needs to qualify, from 1 to `u32::MAX` inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DailyThreshold(NonZeroU32);

/// The quarterly quota and the daily threshold, which the configuration document sets as
/// `reporting.quarterly_quota` and `reporting.daily_threshold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReportingPolicy {
    quarterly_quota: QuarterlyQuota,
    daily_threshold: DailyThreshold,
}

/// An integer that is outside the range of the setting it was meant for.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    /// The rejected quota, which is not from 0 to 92.
    #[error("quarterly quota must be from 0 to 92, got {0}")]
    QuotaOutOfRange(i64),
    /// The rejected threshold, which is not from 1 to `u32::MAX`.
    #[error("daily threshold must be from 1 to 4294967295, got {0}")]
    ThresholdOutOfRange(i64),
}

impl QuarterlyQuota {
    /// Returns the quota as a number of office days.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }

    /// Creates a quota of `quota` office days.
    ///
    /// # Errors
    ///
    /// Returns [`ValueError::QuotaOutOfRange`] if `quota` is not from 0 to 92.
    pub fn new(quota: i64) -> Result<Self, ValueError> {
        // `quota as u8` would keep only the low 8 bits, so 256 would pass as 0.
        let quota_u8 = u8::try_from(quota).map_err(|_| ValueError::QuotaOutOfRange(quota))?;
        if !(0..=92).contains(&quota_u8) {
            return Err(ValueError::QuotaOutOfRange(quota));
        }

        Ok(Self(quota_u8))
    }
}

impl DailyThreshold {
    /// Returns the threshold as a number of office observations.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0.get()
    }

    /// Creates a threshold of `threshold` office observations.
    ///
    /// # Errors
    ///
    /// Returns [`ValueError::ThresholdOutOfRange`] if `threshold` is not from 1 to `u32::MAX`.
    pub fn new(threshold: i64) -> Result<Self, ValueError> {
        // `threshold as u32` would keep only the low 32 bits, so 4294967297 would pass as 1.
        let threshold_u32 =
            u32::try_from(threshold).map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;
        let threshold_nzu32 = NonZeroU32::try_from(threshold_u32)
            .map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;

        Ok(Self(threshold_nzu32))
    }
}

/// The store and backup directories after resolution against the host directories.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold"))]
#[derive(Debug)]
pub struct ResolvedLocations {
    store: StoreDirectory,
    backup: BackupDirectory,
}

/// A configuration document that passed validation.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold"))]
#[derive(Debug)]
pub struct Configuration {
    policy: ReportingPolicy,
    detection: DetectionProfile,
    locations: ResolvedLocations,
}

/// A setting that [`parse_and_validate`] found missing, unrecognized, or invalid.
///
/// The `setting` field takes one of three forms:
///
/// - `table.key`, such as `reporting.quarterly_quota`, for a key inside a table. This covers a
///   missing key, an unrecognized key (`locations.backup_dir`), and a key with an invalid value.
/// - The bare name, such as `other` or `extra`, for an unrecognized table or top-level key, and
///   `reporting` for a known table that holds a value other than a table.
/// - The `table.key` of an array, optionally followed by a suffix, for a violation inside that
///   array. A suffix begins with a character other than an ASCII letter, an ASCII digit, `_`, or
///   `-`, so `detection.patterns_x` is a different key from `detection.patterns`. The rest of the
///   suffix, and the number of violations one array produces, are unspecified.
///
/// A table that is absent is not reported under its own name; its required keys are reported
/// instead, each as `table.key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingViolation {
    /// The name of the setting, in one of the forms listed on the type.
    // FIXME: `setting` packs three shapes into one string, so a caller cannot tell an unrecognized
    // key from an unrecognized table without looking the name up. Replace it with a type that
    // names which shape it holds, and delete this comment and the list of forms on the type.
    pub setting: String,
    /// What is wrong with the setting.
    pub reason: String,
}

/// The reason [`parse_and_validate`] rejected a configuration document.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// The text is not valid TOML.
    #[error("the configuration document is not valid TOML: {reason}")]
    Malformed { reason: String },
    /// The text is valid TOML, and the settings in it are rejected. Holds every violation, in an
    /// unspecified order.
    #[error("the configuration has {} invalid setting{}", .0.len(), if .0.len() == 1 { "" } else { "s" })]
    Invalid(Vec<SettingViolation>),
}

impl ReportingPolicy {
    /// Creates a policy from a quota and a threshold.
    #[must_use]
    pub fn new(quarterly_quota: QuarterlyQuota, daily_threshold: DailyThreshold) -> Self {
        Self {
            quarterly_quota,
            daily_threshold,
        }
    }

    /// Returns the quarterly quota.
    #[must_use]
    pub fn quarterly_quota(self) -> QuarterlyQuota {
        self.quarterly_quota
    }

    /// Returns the daily threshold.
    #[must_use]
    pub fn daily_threshold(self) -> DailyThreshold {
        self.daily_threshold
    }
}

impl Configuration {
    /// Returns the reporting policy set by the `reporting` table.
    #[must_use]
    pub fn policy(&self) -> ReportingPolicy {
        self.policy
    }

    /// Returns the detection profile built from the `detection` table.
    #[must_use]
    pub fn detection(&self) -> &DetectionProfile {
        &self.detection
    }
}

/// Parses `text` as a configuration document and validates every setting in it, including the
/// settings that the caller's operation does not use.
///
/// Every setting is required except `detection.admitted_sources` and
/// `detection.adapter_exclusions`. A table or key that the configuration does not define is a
/// violation. `host` supplies the directories that the directory settings resolve against.
///
/// # Errors
///
/// Returns [`ConfigError::Malformed`] if `text` is not valid TOML. Otherwise, returns
/// [`ConfigError::Invalid`] if any setting is missing, unrecognized, or rejected; the error lists
/// every violation, not only the first.
#[expect(unused_variables, reason = "scaffold")]
pub fn parse_and_validate(text: &str, host: &HostPaths) -> Result<Configuration, ConfigError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::profile::DetectionSettings;
    use crate::detection::rules::CURRENT;
    use crate::detection::snapshot::SuffixSource;
    use std::path::Path;

    use proptest::prelude::*;
    use proptest::prop_oneof;

    const MAX_THRESHOLD: i64 = u32::MAX as i64;

    // Random sampling does not guarantee the edges, so they are listed here.
    #[test]
    fn quarterly_quota_new_checks_the_boundaries() {
        assert!(QuarterlyQuota::new(0).is_ok());
        assert!(QuarterlyQuota::new(92).is_ok());
        for input in [-1, 93] {
            assert_eq!(
                QuarterlyQuota::new(input),
                Err(ValueError::QuotaOutOfRange(input))
            );
        }
    }

    #[test]
    fn daily_threshold_new_checks_the_boundaries() {
        assert!(DailyThreshold::new(1).is_ok());
        assert!(DailyThreshold::new(MAX_THRESHOLD).is_ok());
        for input in [0, MAX_THRESHOLD + 1] {
            assert_eq!(
                DailyThreshold::new(input),
                Err(ValueError::ThresholdOutOfRange(input))
            );
        }
    }

    proptest! {
        #[test]
        fn quarterly_quota_new_keeps_values_in_range(input in 0..=92_i64) {
            let quota = QuarterlyQuota::new(input);
            prop_assert_eq!(quota.map(|q| i64::from(q.0)), Ok(input));
        }

        #[test]
        fn quarterly_quota_new_rejects_values_out_of_range(
            input in prop_oneof![i64::MIN..0, 93..=i64::MAX]
        ) {
            prop_assert_eq!(
                QuarterlyQuota::new(input),
                Err(ValueError::QuotaOutOfRange(input))
            );
        }

        #[test]
        fn daily_threshold_new_keeps_values_in_range(input in 1..=MAX_THRESHOLD) {
            let threshold = DailyThreshold::new(input);
            prop_assert_eq!(threshold.map(|t| i64::from(t.0.get())), Ok(input));
        }

        #[test]
        fn daily_threshold_new_rejects_values_out_of_range(
            input in prop_oneof![i64::MIN..1, MAX_THRESHOLD + 1..=i64::MAX]
        ) {
            prop_assert_eq!(
                DailyThreshold::new(input),
                Err(ValueError::ThresholdOutOfRange(input))
            );
        }
    }

    const VALID: &str = r#"
[reporting]
quarterly_quota = 13
daily_threshold = 2

[detection]
patterns = ["corp.example"]
admitted_sources = ["primary", "search"]
adapter_exclusions = [{ name = "VPN" }]

[locations]
store_directory = 'data'
backup_directory = 'backup'
"#;

    fn host() -> HostPaths {
        HostPaths {
            config_dir: r"C:\config".into(),
            working_dir: r"C:\work".into(),
            profile_dir: Some(r"C:\Users\me".into()),
        }
    }

    /// `VALID` with each line that starts with `key` replaced by `line`.
    fn with_line(key: &str, line: &str) -> String {
        VALID
            .lines()
            .map(|original| {
                if original.starts_with(key) {
                    line
                } else {
                    original
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The names of the violated settings, sorted because the order of violations is unspecified.
    fn violated_settings_for(text: &str, host: &HostPaths) -> Vec<String> {
        let Err(ConfigError::Invalid(violations)) = parse_and_validate(text, host) else {
            panic!("expected invalid settings for {text}");
        };
        let mut settings: Vec<String> = violations.into_iter().map(|v| v.setting).collect();
        settings.sort();
        settings
    }

    fn violated_settings(text: &str) -> Vec<String> {
        violated_settings_for(text, &host())
    }

    fn assert_violates(key: &str, line: &str, setting: &str) {
        assert_eq!(
            violated_settings(&with_line(key, line)),
            [setting],
            "{line}"
        );
    }

    /// Returns `true` if `violated` is `setting`, or continues it with a character other than an
    /// ASCII letter, an ASCII digit, `_`, or `-`.
    ///
    /// So `detection.patterns[0]` is within `detection.patterns`, and `detection.patterns_x` is
    /// not. Everything after that character is ignored.
    fn is_within(violated: &str, setting: &str) -> bool {
        violated.strip_prefix(setting).is_some_and(|rest| {
            rest.chars()
                .next()
                .is_none_or(|next| !(next.is_ascii_alphanumeric() || next == '_' || next == '-'))
        })
    }

    /// Every violation is at or inside `setting`; the exact count and suffix are not fixed.
    fn assert_violates_within(key: &str, line: &str, setting: &str) {
        let settings = violated_settings(&with_line(key, line));
        assert!(!settings.is_empty(), "{line}");
        assert!(
            settings.iter().all(|s| is_within(s, setting)),
            "{line}: {settings:?}"
        );
    }

    #[test]
    fn is_within_accepts_the_setting_and_its_entries_only() {
        for violated in [
            "detection.patterns",
            "detection.patterns[0]",
            "detection.patterns.0",
            "detection.patterns[1].name",
        ] {
            assert!(is_within(violated, "detection.patterns"), "{violated}");
        }
        for violated in [
            "detection.patterns_x",
            "detection.patternsfoo",
            "detection.patterns-x",
            "detection.pattern",
            "detection",
            "reporting.patterns",
            "",
        ] {
            assert!(!is_within(violated, "detection.patterns"), "{violated}");
        }
    }

    #[test]
    fn config_error_display_counts_invalid_settings_in_the_singular_and_the_plural() {
        let violation = |setting: &str| SettingViolation {
            setting: setting.to_owned(),
            reason: "rejected".to_owned(),
        };
        for (violations, expected) in [
            (vec![], "the configuration has 0 invalid settings"),
            (
                vec![violation("reporting.quarterly_quota")],
                "the configuration has 1 invalid setting",
            ),
            (
                vec![
                    violation("reporting.quarterly_quota"),
                    violation("detection.extra"),
                ],
                "the configuration has 2 invalid settings",
            ),
        ] {
            assert_eq!(ConfigError::Invalid(violations).to_string(), expected);
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_accepts_the_quota_bounds() {
        for line in ["quarterly_quota = 0", "quarterly_quota = 92"] {
            let text = with_line("quarterly_quota", line);
            assert!(parse_and_validate(&text, &host()).is_ok(), "{line}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_rejects_out_of_range_policy_values() {
        assert_violates(
            "quarterly_quota",
            "quarterly_quota = 93",
            "reporting.quarterly_quota",
        );
        assert_violates(
            "daily_threshold",
            "daily_threshold = 0",
            "reporting.daily_threshold",
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_requires_each_required_setting() {
        for (key, setting) in [
            ("quarterly_quota", "reporting.quarterly_quota"),
            ("daily_threshold", "reporting.daily_threshold"),
            ("patterns", "detection.patterns"),
            ("store_directory", "locations.store_directory"),
            ("backup_directory", "locations.backup_directory"),
        ] {
            assert_violates(key, "", setting);
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_reports_the_settings_of_a_missing_table() {
        let text = &VALID[..VALID.find("[locations]").unwrap()];
        assert_eq!(
            violated_settings(text),
            ["locations.backup_directory", "locations.store_directory"]
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_defaults_to_both_sources_and_no_exclusions() {
        let text: String = VALID
            .lines()
            .filter(|line| {
                !line.starts_with("admitted_sources") && !line.starts_with("adapter_exclusions")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let configuration = parse_and_validate(&text, &host()).unwrap();
        let settings = DetectionSettings {
            patterns: vec!["corp.example".to_owned()],
            sources: vec![SuffixSource::Primary, SuffixSource::Search],
            exclusions: Vec::new(),
        };
        let expected = DetectionProfile::parse(CURRENT, settings).unwrap();
        assert_eq!(configuration.detection, expected);
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_rejects_empty_detection_settings() {
        assert_violates("patterns", "patterns = []", "detection.patterns");
        assert_violates(
            "admitted_sources",
            "admitted_sources = []",
            "detection.admitted_sources",
        );
        assert_violates_within(
            "adapter_exclusions",
            r#"adapter_exclusions = [{ name = "" }]"#,
            "detection.adapter_exclusions",
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_rejects_invalid_list_entries() {
        for (key, line) in [
            ("patterns", r#"patterns = ["a..example"]"#),
            ("patterns", "patterns = [1]"),
            ("admitted_sources", r#"admitted_sources = ["primry"]"#),
            (
                "adapter_exclusions",
                r#"adapter_exclusions = [{ kind = "" }]"#,
            ),
            ("adapter_exclusions", "adapter_exclusions = [{}]"),
            (
                "adapter_exclusions",
                r#"adapter_exclusions = [{ name = "a", kind = "b" }]"#,
            ),
            (
                "adapter_exclusions",
                r#"adapter_exclusions = [{ name = "a", zzz = "b" }]"#,
            ),
        ] {
            assert_violates_within(key, line, &format!("detection.{key}"));
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_resolves_directories_against_the_document_directory() {
        let configuration = parse_and_validate(VALID, &host()).unwrap();
        assert_eq!(
            configuration.locations.store.as_path(),
            Path::new(r"C:\config\data")
        );
        assert_eq!(
            configuration.locations.backup.as_path(),
            Path::new(r"C:\config\backup")
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_rejects_a_unc_store_but_accepts_a_unc_backup() {
        assert_violates(
            "store_directory",
            r"store_directory = '\\server\share\data'",
            "locations.store_directory",
        );
        let text = with_line(
            "backup_directory",
            r"backup_directory = '\\server\share\data'",
        );
        assert!(parse_and_validate(&text, &host()).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_rejects_a_dot_segment_in_either_directory() {
        assert_violates(
            "store_directory",
            r"store_directory = 'data\..\x'",
            "locations.store_directory",
        );
        assert_violates(
            "backup_directory",
            "backup_directory = './backup'",
            "locations.backup_directory",
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn unknown_setting_rejected() {
        for (text, setting) in [
            (format!("extra = 1\n{VALID}"), "extra"),
            (format!("{VALID}[other]\n"), "other"),
            (
                VALID.replace("[reporting]", "[reporting]\nextra = 1"),
                "reporting.extra",
            ),
            (
                VALID.replace("[detection]", "[detection]\nextra = 1"),
                "detection.extra",
            ),
            (format!("{VALID}backup_dir = 'x'\n"), "locations.backup_dir"),
        ] {
            assert_eq!(violated_settings(&text), [setting]);
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_reports_a_non_table_section_once() {
        let text = VALID.replace(
            "[reporting]\nquarterly_quota = 13\ndaily_threshold = 2",
            "reporting = 5",
        );
        assert_eq!(violated_settings(&text), ["reporting"]);
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_reports_a_malformed_document() {
        assert!(matches!(
            parse_and_validate("[reporting", &host()),
            Err(ConfigError::Malformed { .. })
        ));
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_reports_every_violation() {
        let text = VALID
            .replace("quarterly_quota = 13", "quarterly_quota = 'many'")
            .replace("daily_threshold = 2", "daily_threshold = 0")
            .replace("[detection]", "[detection]\nextra = 1");
        assert_eq!(
            violated_settings(&text),
            [
                "detection.extra",
                "reporting.daily_threshold",
                "reporting.quarterly_quota"
            ]
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_validates_settings_the_operation_does_not_use() {
        assert_violates(
            "backup_directory",
            r"backup_directory = 'C:data'",
            "locations.backup_directory",
        );
    }
}
