//! The settings that drive an invocation, and the validation that produces them.
//!
//! [`Configuration::parse`] turns the text of a configuration document into a [`Configuration`],
//! or into a [`ConfigError`] that reports every rejected setting. A [`Configuration`] holds
//! the [`ReportingPolicy`] (a [`QuarterlyQuota`] and a [`DailyThreshold`]), the detection profile,
//! and the resolved store and backup directories.
//!
//! [`QuarterlyQuota::new`] and [`DailyThreshold::new`] validate a single integer and report a
//! failure as a [`ValueError`].
//!
//! [`QuarterlyQuota`]: rollcall_attendance::policy::QuarterlyQuota
//! [`DailyThreshold`]: rollcall_attendance::policy::DailyThreshold
//! [`QuarterlyQuota::new`]: rollcall_attendance::policy::QuarterlyQuota::new
//! [`DailyThreshold::new`]: rollcall_attendance::policy::DailyThreshold::new
//! [`ValueError`]: rollcall_attendance::policy::ValueError

mod document;
pub mod paths;

use crate::paths::{BackupDirectory, DocumentDirectory, ProfileDirectory, StoreDirectory};
use rollcall_attendance::policy::ReportingPolicy;
use rollcall_detection::profile::DetectionProfile;

/// The directories set by the `locations` table.
#[derive(Debug)]
pub struct Locations {
    store_directory: StoreDirectory,
    backup_directory: BackupDirectory,
}

/// A configuration document that passed validation.
#[derive(Debug)]
pub struct Configuration {
    policy: ReportingPolicy,
    detection: DetectionProfile,
    locations: Locations,
}

/// A setting that [`Configuration::parse`] found missing, unrecognized, or invalid.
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

/// The reason [`Configuration::parse`] rejected a configuration document.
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

    /// Returns the directories set by the `locations` table.
    #[must_use]
    pub fn locations(&self) -> &Locations {
        &self.locations
    }

    /// Parses `text` as a configuration document and validates every setting in it, including
    /// the settings that the caller's operation does not use.
    ///
    /// Every setting is required except `detection.admitted_sources` and
    /// `detection.adapter_exclusions`. A table or key that the configuration does not define is
    /// a violation. A relative directory setting resolves against `document_dir`, and one that
    /// begins with a profile reference resolves against `profile_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Malformed`] if `text` is not valid TOML. Otherwise, returns
    /// [`ConfigError::Invalid`] if any setting is missing, unrecognized, or rejected; the error
    /// lists every violation, not only the first.
    #[expect(unused_variables, reason = "scaffold")]
    pub fn parse(
        text: &str,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, ConfigError> {
        todo!()
    }
}

impl Locations {
    /// Returns the directory that holds the store, set by `locations.store_directory`.
    #[must_use]
    pub fn store_directory(&self) -> &StoreDirectory {
        &self.store_directory
    }

    /// Returns the directory that backups are written to, set by `locations.backup_directory`.
    #[must_use]
    pub fn backup_directory(&self) -> &BackupDirectory {
        &self.backup_directory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::{ConfigDocument, UnresolvedPath, WorkingDirectory};
    use rollcall_detection::profile::DetectionSettings;
    use rollcall_detection::rules::RulesVersion;
    use rollcall_detection::snapshot::SuffixSource;
    use std::path::{Path, PathBuf};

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

    /// Parses `text` as the document `C:\config\rollcall.toml`, with the profile directory
    /// `C:\Users\me`.
    fn parse(text: &str) -> Result<Configuration, ConfigError> {
        let working_dir = WorkingDirectory::new(PathBuf::from(r"C:\work")).unwrap();
        let profile_dir = ProfileDirectory::new(PathBuf::from(r"C:\Users\me")).unwrap();
        let document_text: UnresolvedPath = r"C:\config\rollcall.toml".parse().unwrap();
        let document = ConfigDocument::resolve(&document_text, &working_dir, None).unwrap();
        Configuration::parse(text, &document.directory(), Some(&profile_dir))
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
    fn violated_settings(text: &str) -> Vec<String> {
        let Err(ConfigError::Invalid(violations)) = parse(text) else {
            panic!("expected invalid settings for {text}");
        };
        let mut settings: Vec<String> = violations.into_iter().map(|v| v.setting).collect();
        settings.sort();
        settings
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
            assert!(parse(&text).is_ok(), "{line}");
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
        let configuration = parse(&text).unwrap();
        let settings = DetectionSettings {
            patterns: vec!["corp.example".to_owned()],
            sources: vec![SuffixSource::Primary, SuffixSource::Search],
            exclusions: Vec::new(),
        };
        let expected = DetectionProfile::parse(RulesVersion::CURRENT, settings).unwrap();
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
    fn parse_reports_an_empty_exclusion_with_an_invalid_pattern() {
        let text = with_line("patterns", r#"patterns = ["a..example"]"#)
            .replace(r#"{ name = "VPN" }"#, r#"{ name = "" }"#);
        let settings = violated_settings(&text);
        for setting in ["detection.patterns", "detection.adapter_exclusions"] {
            assert!(
                settings.iter().any(|violated| is_within(violated, setting)),
                "{setting}: {settings:?}"
            );
        }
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
                r#"adapter_exclusions = [{ description = "" }]"#,
            ),
            ("adapter_exclusions", "adapter_exclusions = [{}]"),
            (
                "adapter_exclusions",
                r#"adapter_exclusions = [{ name = "a", description = "b" }]"#,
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
        let configuration = parse(VALID).unwrap();
        assert_eq!(
            configuration.locations().store_directory().as_path(),
            Path::new(r"C:\config\data")
        );
        assert_eq!(
            configuration.locations().backup_directory().as_path(),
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
        assert!(parse(&text).is_ok());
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
            parse("[reporting"),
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
