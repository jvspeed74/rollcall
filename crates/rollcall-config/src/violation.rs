//! The violations that a configuration document can have, and the nodes where they occur.

use std::fmt;

/// The name of a table that Rollcall reads settings from.
///
/// A table under any other name is reported as [`Violation::Unrecognized`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableName {
    Reporting,
    Detection,
    Locations,
}

/// A setting that Rollcall reads from a configuration document.
///
/// [`Display`](fmt::Display) writes the table name and the key, as in `reporting.daily_threshold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Setting {
    QuarterlyQuota,
    DailyThreshold,
    Patterns,
    AdmittedSources,
    AdapterExclusions,
    StoreDirectory,
    BackupDirectory,
}

/// A node of the tree that the configuration defines: the document as a whole, a table, a setting,
/// or one entry of a list setting.
///
/// A node identifies where a violation is. [`Display`](fmt::Display) writes, for example,
/// `the document`, `detection`, `detection.patterns`, and `detection.patterns[1]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Node {
    Root,
    Table(TableName),
    Setting(Setting),
    /// An entry of a list setting. `index` starts at 0 and counts every entry as written,
    /// including rejected ones.
    Entry {
        setting: Setting,
        index: usize,
    },
}

/// One reason for rejecting a configuration document that is valid TOML.
///
/// [`Display`](fmt::Display) writes where the violation is, then `: ` and what is wrong, as in
/// `reporting.daily_threshold: required, but not set`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Violation {
    /// A required setting is not in the document, because its key or its whole table is absent.
    Missing(Setting),
    /// A key or a table has a name that Rollcall does not define.
    ///
    /// `within` is the node that holds it, and `key` is the name as TOML decodes it, with no
    /// quoting or escaping.
    Unrecognized { within: Node, key: String },
    /// Something in the document fails its check, such as a value of the wrong type or an empty
    /// pattern list.
    ///
    /// `reason` is what [`Display`](fmt::Display) writes after `node`.
    Rejected { node: Node, reason: String },
}

impl TableName {
    pub(crate) const ALL: [Self; 3] = [Self::Reporting, Self::Detection, Self::Locations];

    /// Returns the name that the table has in TOML, such as `detection`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Reporting => "reporting",
            Self::Detection => "detection",
            Self::Locations => "locations",
        }
    }
}

impl Setting {
    pub(crate) const ALL: [Self; 7] = [
        Self::QuarterlyQuota,
        Self::DailyThreshold,
        Self::Patterns,
        Self::AdmittedSources,
        Self::AdapterExclusions,
        Self::StoreDirectory,
        Self::BackupDirectory,
    ];

    /// Returns the table under which the document gives this setting.
    #[must_use]
    pub fn table(self) -> TableName {
        match self {
            Self::QuarterlyQuota | Self::DailyThreshold => TableName::Reporting,
            Self::Patterns | Self::AdmittedSources | Self::AdapterExclusions => {
                TableName::Detection
            }
            Self::StoreDirectory | Self::BackupDirectory => TableName::Locations,
        }
    }

    /// Returns the key alone, such as `patterns`, without the table's name that
    /// [`Display`](fmt::Display) puts before it.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::QuarterlyQuota => "quarterly_quota",
            Self::DailyThreshold => "daily_threshold",
            Self::Patterns => "patterns",
            Self::AdmittedSources => "admitted_sources",
            Self::AdapterExclusions => "adapter_exclusions",
            Self::StoreDirectory => "store_directory",
            Self::BackupDirectory => "backup_directory",
        }
    }
}

impl Node {
    /// Returns an `Err` holding one [`Violation::Rejected`], made of this node and the text of
    /// `reason`.
    pub(crate) fn reject<T>(self, reason: impl fmt::Display) -> Result<T, Vec<Violation>> {
        Err(vec![Violation::Rejected {
            node: self,
            reason: reason.to_string(),
        }])
    }
}

impl Violation {
    /// Returns where the violation is, such as `detection.patterns[1]` or `locations.backup_dir`.
    ///
    /// An unrecognized name that TOML cannot write bare (an empty one, or one with a character
    /// other than an ASCII letter, an ASCII digit, `_`, or `-`) is put in double quotes and escaped
    /// as [`str::escape_debug`] does. The quotes keep the key `detection."patterns[0]"` distinct
    /// from the list entry `detection.patterns[0]`.
    pub(crate) fn address(&self) -> String {
        match self {
            Self::Missing(setting) => setting.to_string(),
            Self::Rejected { node, .. } => node.to_string(),
            Self::Unrecognized { within, key } => {
                let bare = !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
                let key = if bare {
                    key.clone()
                } else {
                    format!("\"{}\"", key.escape_debug())
                };
                match within {
                    Node::Root => key,
                    Node::Table(_) | Node::Setting(_) | Node::Entry { .. } => {
                        format!("{within}.{key}")
                    }
                }
            }
        }
    }
}

impl fmt::Display for Setting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.table().key(), self.key())
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root => f.write_str("the document"),
            Self::Table(table) => f.write_str(table.key()),
            Self::Setting(setting) => setting.fmt(f),
            Self::Entry { setting, index } => write!(f, "{setting}[{index}]"),
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let address = self.address();
        match self {
            Self::Missing(_) => write!(f, "{address}: required, but not set"),
            Self::Unrecognized { .. } => write!(f, "{address}: not a recognized setting"),
            Self::Rejected { reason, .. } => write!(f, "{address}: {reason}"),
        }
    }
}
