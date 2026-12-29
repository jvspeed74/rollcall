//! The rules of each setting: its type, its default if it has one, and the type that validates it.

use rollcall_attendance::policy::{DailyThreshold, QuarterlyQuota, ReportingPolicy};
use rollcall_detection::profile::{
    AdapterExclusion, AdmissionPolicy, AdmittedSources, DetectionProfile, ExclusionText,
    PatternList, PatternListError,
};
use rollcall_detection::rules::RulesVersion;
use rollcall_detection::snapshot::SuffixSource;
use toml::{Table, Value};

use crate::Locations;
use crate::document::{self, Checked, IfAbsent};
use crate::paths::{
    BackupDirectory, ConfiguredPath, DocumentDirectory, PathError, ProfileDirectory, StoreDirectory,
};
use crate::violation::{Node, Setting, Violation};

pub(crate) fn parse_reporting(table: &Table) -> Checked<ReportingPolicy> {
    let quota = document::parse_setting(
        table,
        Setting::QuarterlyQuota,
        IfAbsent::Report,
        |setting, value| {
            let node = Node::Setting(setting);
            QuarterlyQuota::new(document::integer(node, value)?).or_else(|error| node.reject(error))
        },
    );
    let threshold = document::parse_setting(
        table,
        Setting::DailyThreshold,
        IfAbsent::Report,
        |setting, value| {
            let node = Node::Setting(setting);
            DailyThreshold::new(document::integer(node, value)?).or_else(|error| node.reject(error))
        },
    );
    document::both(quota, threshold)
        .map(|(quota, threshold)| ReportingPolicy::new(quota, threshold))
}

pub(crate) fn parse_detection(table: &Table) -> Checked<DetectionProfile> {
    let patterns =
        document::parse_setting(table, Setting::Patterns, IfAbsent::Report, parse_patterns);
    let sources = document::parse_setting(
        table,
        Setting::AdmittedSources,
        IfAbsent::Use(AdmittedSources::Both),
        parse_sources,
    );
    let exclusions = document::parse_setting(
        table,
        Setting::AdapterExclusions,
        IfAbsent::Use(Vec::new()),
        |setting, value| {
            let entries = document::entries(setting, value)?;
            document::collect_all(entries.map(|(node, entry)| parse_exclusion(node, entry)))
        },
    );
    document::both(patterns, document::both(sources, exclusions)).map(
        |(patterns, (sources, exclusions))| {
            DetectionProfile::new(patterns, AdmissionPolicy::new(sources, exclusions))
        },
    )
}

/// Parses the pattern list, reporting each violation at the entry where it was written.
///
/// Entries that are not text are reported and left out, and the rest are checked as patterns. If no
/// text is left, the list is not also reported as empty.
fn parse_patterns(setting: Setting, value: &Value) -> Checked<PatternList> {
    let mut nodes = Vec::new();
    let mut texts = Vec::new();
    let mut not_text = Vec::new();
    for (node, entry) in document::entries(setting, value)? {
        match document::text(node, entry) {
            Ok(text) => {
                nodes.push(node);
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
        PatternListError::Empty => Node::Setting(setting).reject(error),
        PatternListError::Invalid(patterns) => Err(patterns
            .into_iter()
            .map(|pattern| Violation::Rejected {
                node: *nodes
                    .get(pattern.index)
                    .expect("`PatternList::parse` reports indexes into the texts it was given"),
                reason: pattern.to_string(),
            })
            .collect()),
    });
    document::with_violations(patterns, not_text)
}

fn parse_sources(setting: Setting, value: &Value) -> Checked<AdmittedSources> {
    let sources =
        document::collect_all(document::entries(setting, value)?.map(|(node, entry)| {
            match document::text(node, entry)? {
                "primary" => Ok(SuffixSource::Primary),
                "search" => Ok(SuffixSource::Search),
                other => node.reject(format!("`{}` is not a suffix source", other.escape_debug())),
            }
        }))?;
    AdmittedSources::new(sources).or_else(|error| Node::Setting(setting).reject(error))
}

fn parse_exclusion(node: Node, entry: &Value) -> Checked<AdapterExclusion> {
    const NAME: &str = "name";
    const DESCRIPTION: &str = "description";

    let checked = |key: &str, value: &Value| {
        let Value::String(text) = value else {
            return node.reject(format!(
                "`{key}`: {}",
                document::wrong_kind("a string", value)
            ));
        };
        ExclusionText::new(text.clone()).or_else(|error| node.reject(format!("`{key}`: {error}")))
    };
    document::parse_table(node, entry, &[NAME, DESCRIPTION], |table| {
        match (table.get(NAME), table.get(DESCRIPTION)) {
            (Some(name), None) => checked(NAME, name).map(AdapterExclusion::Name),
            (None, Some(description)) => {
                checked(DESCRIPTION, description).map(AdapterExclusion::Description)
            }
            (Some(_), Some(_)) => node.reject("has both `name` and `description`"),
            (None, None) => node.reject("has neither `name` nor `description`"),
        }
    })
}

pub(crate) fn parse_locations(
    table: &Table,
    document_dir: &DocumentDirectory,
    profile_dir: Option<&ProfileDirectory>,
) -> Checked<Locations> {
    let store = document::parse_setting(
        table,
        Setting::StoreDirectory,
        IfAbsent::Report,
        |setting, value| {
            parse_directory(setting, value, |path| {
                StoreDirectory::resolve(path, document_dir, profile_dir)
            })
        },
    );
    let backup = document::parse_setting(
        table,
        Setting::BackupDirectory,
        IfAbsent::Report,
        |setting, value| {
            parse_directory(setting, value, |path| {
                BackupDirectory::resolve(path, document_dir, profile_dir)
            })
        },
    );
    document::both(store, backup).map(|(store_directory, backup_directory)| Locations {
        store_directory,
        backup_directory,
    })
}

fn parse_directory<T>(
    setting: Setting,
    value: &Value,
    resolve: impl FnOnce(&ConfiguredPath) -> Result<T, PathError>,
) -> Checked<T> {
    let node = Node::Setting(setting);
    document::text(node, value)?
        .parse()
        .and_then(|path| resolve(&path))
        .or_else(|error| node.reject(error))
}
