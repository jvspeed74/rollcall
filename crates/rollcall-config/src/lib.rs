//! The settings that drive an invocation, and the validation that produces them.
//!
//! [`Configuration::parse`] turns the text of a configuration document into a [`Configuration`],
//! or into a [`ConfigError`] that says why the document was rejected: it is not valid TOML, or it
//! has one or more [`Violation`]s, each at a [`Place`] in the document. A [`Configuration`] holds the [`ReportingPolicy`] (a [`QuarterlyQuota`] and a [`DailyThreshold`]), the detection profile,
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
mod violation;

pub use violation::{Place, Setting, TableName, Violation};

use crate::document::{
    Checked, IfAbsent, both, collect_all, entries, integer, parse_named_table, parse_setting,
    parse_table, text, with_violations, wrong_kind,
};
use crate::paths::{
    BackupDirectory, ConfiguredPath, DocumentDirectory, PathError, ProfileDirectory, StoreDirectory,
};
use rollcall_attendance::policy::{DailyThreshold, QuarterlyQuota, ReportingPolicy};
use rollcall_detection::profile::{
    AdapterExclusion, AdmissionPolicy, AdmittedSources, DetectionProfile, ExclusionText,
    PatternList, PatternListError,
};
use rollcall_detection::rules::RulesVersion;
use rollcall_detection::snapshot::SuffixSource;
use toml::{Table, Value};

/// The directories set by the `locations` table.
#[derive(Debug)]
pub struct Locations {
    store_directory: StoreDirectory,
    backup_directory: BackupDirectory,
}

/// A configuration document that passed validation.
#[derive(Debug)]
pub struct Configuration {
    reporting: ReportingPolicy,
    detection: DetectionProfile,
    locations: Locations,
}

/// The reason [`Configuration::parse`] rejected a configuration document.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// The text is not valid TOML.
    #[error("the configuration document is not valid TOML: {reason}")]
    Malformed { reason: String },
    /// The text is valid TOML, and the settings in it are rejected. Holds every violation, in an
    /// unspecified order.
    #[error("the configuration has {} violation{}", .0.len(), if .0.len() == 1 { "" } else { "s" })]
    Invalid(Vec<Violation>),
}

impl Configuration {
    /// Returns the reporting policy set by the `reporting` table.
    #[must_use]
    pub fn reporting(&self) -> ReportingPolicy {
        self.reporting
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
    /// `detection.adapter_exclusions`. If absent, the first admits both suffix sources, and the
    /// second excludes no adapter. A table or key that the configuration does not define is a
    /// violation. A relative directory setting resolves against `document_dir`, and one that
    /// begins with a profile reference resolves against `profile_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Malformed`] if `text` is not valid TOML. Otherwise, returns
    /// [`ConfigError::Invalid`] if any setting is missing, unrecognized, or rejected; the error
    /// lists every violation, not only the first.
    pub fn parse(
        text: &str,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, ConfigError> {
        let root = text
            .parse::<Table>()
            .map_err(|error| ConfigError::Malformed {
                reason: error.to_string().trim_end().to_owned(),
            })?;
        let tables = TableName::ALL.map(TableName::key);
        parse_table(Place::Root, &Value::Table(root), &tables, |root| {
            both(
                both(
                    parse_named_table(root, TableName::Reporting, parse_reporting),
                    parse_named_table(root, TableName::Detection, parse_detection),
                ),
                parse_named_table(root, TableName::Locations, |table| {
                    parse_locations(table, document_dir, profile_dir)
                }),
            )
        })
        .map(|((reporting, detection), locations)| Self {
            reporting,
            detection,
            locations,
        })
        .map_err(ConfigError::Invalid)
    }
}

fn parse_reporting(table: &Table) -> Checked<ReportingPolicy> {
    let quota = parse_setting(
        table,
        Setting::QuarterlyQuota,
        IfAbsent::Report,
        |setting, value| {
            let place = Place::Setting(setting);
            QuarterlyQuota::new(integer(place, value)?).or_else(|error| place.reject(error))
        },
    );
    let threshold = parse_setting(
        table,
        Setting::DailyThreshold,
        IfAbsent::Report,
        |setting, value| {
            let place = Place::Setting(setting);
            DailyThreshold::new(integer(place, value)?).or_else(|error| place.reject(error))
        },
    );
    both(quota, threshold).map(|(quota, threshold)| ReportingPolicy::new(quota, threshold))
}

fn parse_detection(table: &Table) -> Checked<DetectionProfile> {
    let patterns = parse_setting(table, Setting::Patterns, IfAbsent::Report, parse_patterns);
    let sources = parse_setting(
        table,
        Setting::AdmittedSources,
        IfAbsent::Use(AdmittedSources::Both),
        parse_sources,
    );
    let exclusions = parse_setting(
        table,
        Setting::AdapterExclusions,
        IfAbsent::Use(Vec::new()),
        |setting, value| {
            let entries = entries(setting, value)?;
            collect_all(entries.map(|(place, entry)| parse_exclusion(place, entry)))
        },
    );
    both(patterns, both(sources, exclusions)).map(|(patterns, (sources, exclusions))| {
        DetectionProfile::new(patterns, AdmissionPolicy::new(sources, exclusions))
    })
}

/// Parses the pattern list, reporting each violation at the entry where it was written.
///
/// Entries that are not text are reported and left out, and the rest are checked as patterns. If no
/// text is left, the list is not also reported as empty.
fn parse_patterns(setting: Setting, value: &Value) -> Checked<PatternList> {
    let mut places = Vec::new();
    let mut texts = Vec::new();
    let mut not_text = Vec::new();
    for (place, entry) in entries(setting, value)? {
        match text(place, entry) {
            Ok(text) => {
                places.push(place);
                texts.push(text);
            }
            Err(violations) => not_text.extend(violations),
        }
    }
    // With no text left, the list would report itself empty although entries were written.
    if texts.is_empty() && !not_text.is_empty() {
        return Err(not_text);
    }

    let patterns = PatternList::parse(RulesVersion::CURRENT, texts).or_else(|error| match error {
        PatternListError::Empty => Place::Setting(setting).reject(error),
        PatternListError::Invalid(patterns) => Err(patterns
            .into_iter()
            .map(|pattern| Violation::Rejected {
                place: *places
                    .get(pattern.index)
                    .expect("`PatternList::parse` reports indexes into the texts it was given"),
                reason: pattern.to_string(),
            })
            .collect()),
    });
    with_violations(patterns, not_text)
}

fn parse_sources(setting: Setting, value: &Value) -> Checked<AdmittedSources> {
    let sources =
        collect_all(
            entries(setting, value)?.map(|(place, entry)| match text(place, entry)? {
                "primary" => Ok(SuffixSource::Primary),
                "search" => Ok(SuffixSource::Search),
                other => place.reject(format!("`{}` is not a suffix source", other.escape_debug())),
            }),
        )?;
    AdmittedSources::new(sources).or_else(|error| Place::Setting(setting).reject(error))
}

fn parse_exclusion(place: Place, entry: &Value) -> Checked<AdapterExclusion> {
    const NAME: &str = "name";
    const DESCRIPTION: &str = "description";

    let checked = |key: &str, value: &Value| {
        let Value::String(text) = value else {
            return place.reject(format!("`{key}`: {}", wrong_kind("a string", value)));
        };
        ExclusionText::new(text.clone()).or_else(|error| place.reject(format!("`{key}`: {error}")))
    };
    parse_table(place, entry, &[NAME, DESCRIPTION], |table| {
        match (table.get(NAME), table.get(DESCRIPTION)) {
            (Some(name), None) => checked(NAME, name).map(AdapterExclusion::Name),
            (None, Some(description)) => {
                checked(DESCRIPTION, description).map(AdapterExclusion::Description)
            }
            (Some(_), Some(_)) => place.reject("has both `name` and `description`"),
            (None, None) => place.reject("has neither `name` nor `description`"),
        }
    })
}

fn parse_locations(
    table: &Table,
    document_dir: &DocumentDirectory,
    profile_dir: Option<&ProfileDirectory>,
) -> Checked<Locations> {
    let store = parse_setting(
        table,
        Setting::StoreDirectory,
        IfAbsent::Report,
        |setting, value| {
            parse_directory(setting, value, |path| {
                StoreDirectory::resolve(path, document_dir, profile_dir)
            })
        },
    );
    let backup = parse_setting(
        table,
        Setting::BackupDirectory,
        IfAbsent::Report,
        |setting, value| {
            parse_directory(setting, value, |path| {
                BackupDirectory::resolve(path, document_dir, profile_dir)
            })
        },
    );
    both(store, backup).map(|(store_directory, backup_directory)| Locations {
        store_directory,
        backup_directory,
    })
}

fn parse_directory<T>(
    setting: Setting,
    value: &Value,
    resolve: impl FnOnce(&ConfiguredPath) -> Result<T, PathError>,
) -> Checked<T> {
    let place = Place::Setting(setting);
    text(place, value)?
        .parse()
        .and_then(|path| resolve(&path))
        .or_else(|error| place.reject(error))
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
    use crate::paths::{ArgumentPath, ConfigDocument, WorkingDirectory};
    use rollcall_detection::profile::{AdmissionPolicy, AdmittedSources, PatternList};
    use rollcall_detection::rules::RulesVersion;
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
        let document_text: ArgumentPath = r"C:\config\rollcall.toml".parse().unwrap();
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

    fn violations(text: &str) -> Vec<Violation> {
        match parse(text) {
            Err(ConfigError::Invalid(violations)) => violations,
            other => panic!("expected invalid settings for {text}, got {other:?}"),
        }
    }

    /// Returns the address of each violation in `text`, sorted so that assertions do not depend on
    /// their order, which [`ConfigError::Invalid`] leaves unspecified.
    ///
    /// Panics if `text` is not rejected with [`ConfigError::Invalid`].
    fn violated_settings(text: &str) -> Vec<String> {
        let mut settings: Vec<String> = violations(text).iter().map(Violation::address).collect();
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

    /// Asserts that replacing the `key` line of `VALID` with `line` causes violations, all of them
    /// at the setting `key` or inside its entries.
    ///
    /// Unlike `assert_violates`, does not fix how many violations there are.
    fn assert_violates_within(key: &str, line: &str) {
        let violations = violations(&with_line(key, line));
        assert!(!violations.is_empty(), "{line}");
        for violation in violations {
            let setting = setting_of(&violation).map(Setting::key);
            assert_eq!(setting, Some(key), "{line}: {violation}");
        }
    }

    /// Returns the setting that `violation` is about, or `None` if it is about a table or the
    /// document: a name unknown at that level, or a table given as another type.
    fn setting_of(violation: &Violation) -> Option<Setting> {
        match violation {
            Violation::Missing(setting) => Some(*setting),
            Violation::Rejected { place, .. } | Violation::Unrecognized { within: place, .. } => {
                match place {
                    Place::Setting(setting) | Place::Entry { setting, .. } => Some(*setting),
                    Place::Root | Place::Table(_) => None,
                }
            }
        }
    }

    #[test]
    fn config_error_display_counts_violations_in_the_singular_and_the_plural() {
        for (violations, expected) in [
            (vec![], "the configuration has 0 violations"),
            (
                vec![Violation::Missing(Setting::QuarterlyQuota)],
                "the configuration has 1 violation",
            ),
            (
                vec![
                    Violation::Missing(Setting::QuarterlyQuota),
                    Violation::Missing(Setting::Patterns),
                ],
                "the configuration has 2 violations",
            ),
        ] {
            assert_eq!(ConfigError::Invalid(violations).to_string(), expected);
        }
    }

    #[test]
    fn address_separates_a_quoted_key_from_a_list_entry() {
        let key = Violation::Unrecognized {
            within: Place::Table(TableName::Detection),
            key: "patterns[0]".to_owned(),
        };
        let entry = Violation::Rejected {
            place: Place::Entry {
                setting: Setting::Patterns,
                index: 0,
            },
            reason: "rejected".to_owned(),
        };
        assert_eq!(key.address(), r#"detection."patterns[0]""#);
        assert_eq!(entry.address(), "detection.patterns[0]");
    }

    #[test]
    fn config_accepts_the_quota_bounds() {
        for line in ["quarterly_quota = 0", "quarterly_quota = 92"] {
            let text = with_line("quarterly_quota", line);
            assert!(parse(&text).is_ok(), "{line}");
        }
    }

    #[test]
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
    fn config_reports_the_settings_of_a_missing_table() {
        let text = &VALID[..VALID.find("[locations]").unwrap()];
        assert_eq!(
            violated_settings(text),
            ["locations.backup_directory", "locations.store_directory"]
        );
    }

    #[test]
    fn config_defaults_to_both_sources_and_no_exclusions() {
        let text: String = VALID
            .lines()
            .filter(|line| {
                !line.starts_with("admitted_sources") && !line.starts_with("adapter_exclusions")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let configuration = parse(&text).unwrap();
        let expected = DetectionProfile::new(
            PatternList::parse(RulesVersion::CURRENT, ["corp.example"]).unwrap(),
            AdmissionPolicy::new(AdmittedSources::Both, Vec::new()),
        );
        assert_eq!(configuration.detection, expected);
    }

    #[test]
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
        );
    }

    #[test]
    fn parse_reports_an_empty_exclusion_with_an_invalid_pattern() {
        let text = with_line("patterns", r#"patterns = ["a..example"]"#)
            .replace(r#"{ name = "VPN" }"#, r#"{ name = "" }"#);
        assert_eq!(
            violated_settings(&text),
            ["detection.adapter_exclusions[0]", "detection.patterns[0]"]
        );
    }

    #[test]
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
            assert_violates_within(key, line);
        }
    }

    #[test]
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
    fn config_reports_a_non_table_section_once() {
        let text = VALID.replace(
            "[reporting]\nquarterly_quota = 13\ndaily_threshold = 2",
            "reporting = 5",
        );
        assert_eq!(violated_settings(&text), ["reporting"]);
    }

    #[test]
    fn config_reports_a_malformed_document() {
        assert!(matches!(
            parse("[reporting"),
            Err(ConfigError::Malformed { .. })
        ));
    }

    #[test]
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
    fn config_validates_settings_the_operation_does_not_use() {
        assert_violates(
            "backup_directory",
            r"backup_directory = 'C:data'",
            "locations.backup_directory",
        );
    }
    #[test]
    fn parse_reports_every_fault_in_the_detection_table() {
        let text = with_line("patterns", r#"patterns = [1, "a..b"]"#)
            .replace(r#"["primary", "search"]"#, r#"["primry"]"#)
            .replace("[detection]", "[detection]\nextra = 1");
        assert_eq!(
            violated_settings(&text),
            [
                "detection.admitted_sources[0]",
                "detection.extra",
                "detection.patterns[0]",
                "detection.patterns[1]",
            ]
        );
    }

    #[test]
    fn parse_does_not_call_a_list_of_rejected_entries_empty() {
        for (key, line) in [
            ("patterns", "patterns = [1, 2]"),
            ("patterns", r#"patterns = ["a..b", "a..b"]"#),
            ("admitted_sources", r#"admitted_sources = ["primry", 1]"#),
        ] {
            assert_eq!(
                violated_settings(&with_line(key, line)),
                [format!("detection.{key}[0]"), format!("detection.{key}[1]")],
                "{line}"
            );
        }
    }

    #[test]
    fn parse_rejects_a_source_name_in_another_letter_case() {
        assert_violates(
            "admitted_sources",
            r#"admitted_sources = ["Primary", "search"]"#,
            "detection.admitted_sources[0]",
        );
    }

    #[test]
    fn parse_collapses_repeated_sources() {
        let repeated = r#"admitted_sources = ["primary", "primary"]"#;
        let configuration = parse(&with_line("admitted_sources", repeated)).unwrap();
        assert_eq!(
            configuration.detection().admission().sources(),
            AdmittedSources::PrimaryOnly
        );
    }

    #[test]
    fn parse_reports_a_misspelled_exclusion_key() {
        assert_eq!(
            violated_settings(&VALID.replace("name =", "nmae =")),
            [
                "detection.adapter_exclusions[0]",
                "detection.adapter_exclusions[0].nmae",
            ]
        );
    }

    #[test]
    fn parse_names_the_exclusion_key_with_a_bad_value() {
        let violations = violations(&VALID.replace(r#"name = "VPN""#, "name = 1"));
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert!(
            violations[0].to_string().contains("`name`"),
            "{violations:?}"
        );
    }
}
