mod document;

use std::num::NonZeroU32;

use crate::detection::profile::{AdmissionPolicy, PatternList};
use crate::paths::{HostPaths, ResolvedDirectory};

/// The number of in-person days required to have in every quarter.
#[derive(Debug, PartialEq, Eq)]
pub struct QuarterlyQuota(u8);

/// The number of office samples a date needs before it counts as an in-person day.
#[derive(Debug, PartialEq, Eq)]
pub struct DailyThreshold(NonZeroU32);
#[expect(dead_code, reason = "scaffold")]
#[derive(Debug)]
pub struct ReportingPolicy {
    quarterly_quota: QuarterlyQuota,
    daily_threshold: DailyThreshold,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    #[error("quarterly quota must be from 0 to 92, got {0}")]
    QuotaOutOfRange(i64),
    #[error("daily threshold must be from 1 to 4294967295, got {0}")]
    ThresholdOutOfRange(i64),
}

impl QuarterlyQuota {
    /// # Errors
    ///
    /// Returns `ValueError::QuotaOutOfRange` if `quota` is not from 0 to 92.
    pub fn new(quota: i64) -> Result<Self, ValueError> {
        // using `as u8` would return bad values
        let quota_u8 = u8::try_from(quota).map_err(|_| ValueError::QuotaOutOfRange(quota))?;
        if !(0..=92).contains(&quota_u8) {
            return Err(ValueError::QuotaOutOfRange(quota));
        }

        Ok(Self(quota_u8))
    }
}

impl DailyThreshold {
    /// # Errors
    ///
    /// Returns `ValueError::ThresholdOutOfRange` if `threshold` is not from 1 to `u32::MAX`.
    pub fn new(threshold: i64) -> Result<Self, ValueError> {
        // using `as u32` would return bad values
        let threshold_u32 =
            u32::try_from(threshold).map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;
        let threshold_nzu32 = NonZeroU32::try_from(threshold_u32)
            .map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;

        Ok(Self(threshold_nzu32))
    }
}

#[expect(dead_code, reason = "scaffold")]
#[derive(Debug)]
pub struct DetectionSettings {
    patterns: PatternList,
    admission: AdmissionPolicy,
}

#[expect(dead_code, reason = "scaffold")]
#[derive(Debug)]
pub struct ResolvedLocations {
    store: ResolvedDirectory,
    backup: ResolvedDirectory,
}

/// A configuration document that passed validation.
#[expect(dead_code, reason = "scaffold")]
#[derive(Debug)]
pub struct Configuration {
    policy: ReportingPolicy,
    detection: DetectionSettings,
    locations: ResolvedLocations,
}

/// One rejected setting, named as `table.key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingViolation {
    pub setting: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the configuration has {} invalid settings", violations.len())]
pub struct ConfigError {
    pub violations: Vec<SettingViolation>,
}

/// Parses the TOML document and validates every setting.
///
/// # Errors
///
/// Returns [`ConfigError`] listing every violation (D3).
#[expect(unused_variables, reason = "scaffold")]
pub fn parse_and_validate(text: &str, host: &HostPaths) -> Result<Configuration, ConfigError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// `VALID` with the line that sets `key` replaced by `line`.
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

    fn violated_settings(text: &str) -> Vec<String> {
        let error = parse_and_validate(text, &host()).unwrap_err();
        error.violations.into_iter().map(|v| v.setting).collect()
    }

    fn assert_violates(key: &str, line: &str, setting: &str) {
        assert_eq!(
            violated_settings(&with_line(key, line)),
            [setting],
            "{line}"
        );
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
    fn config_rejects_empty_detection_settings() {
        assert_violates("patterns", "patterns = []", "detection.patterns");
        assert_violates(
            "admitted_sources",
            "admitted_sources = []",
            "detection.admitted_sources",
        );
        assert_violates(
            "adapter_exclusions",
            r#"adapter_exclusions = [{ name = "" }]"#,
            "detection.adapter_exclusions",
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn unknown_setting_rejected() {
        let text = format!("{VALID}backup_dir = 'x'\n");
        assert_eq!(violated_settings(&text), ["locations.backup_dir"]);
    }

    #[test]
    #[ignore = "scaffold"]
    fn config_reports_every_violation() {
        let text = VALID
            .replace("quarterly_quota = 13", "quarterly_quota = 'many'")
            .replace("daily_threshold = 2", "daily_threshold = 0");
        assert_eq!(
            violated_settings(&text),
            ["reporting.quarterly_quota", "reporting.daily_threshold"]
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
