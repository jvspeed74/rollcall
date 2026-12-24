//! What is wrong with a configuration document, and where.

use std::fmt;

/// A table that the configuration defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableName {
    Reporting,
    Detection,
    Locations,
}

/// A setting that the configuration defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    QuarterlyQuota,
    DailyThreshold,
    Patterns,
    AdmittedSources,
    AdapterExclusions,
    StoreDirectory,
    BackupDirectory,
}

/// A part of the document that the configuration defines, whether or not the user wrote it.
///
/// [`Display`](fmt::Display) writes `detection`, `detection.patterns`, or `detection.patterns[1]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Root,
    Table(TableName),
    Setting(Setting),
    /// One entry of a list setting, counted from 0 in the list as written.
    Entry {
        setting: Setting,
        index: usize,
    },
}

/// One thing wrong with a configuration document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// A required setting is absent.
    Missing(Setting),
    /// `within` holds a key that the configuration does not define there.
    Unrecognized { within: Place, key: String },
    /// What is written at `place` is not acceptable.
    Rejected { place: Place, reason: String },
}

impl TableName {
    pub(crate) const ALL: [Self; 3] = [Self::Reporting, Self::Detection, Self::Locations];

    /// Returns the name as written in the document.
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

    /// Returns the table that holds the setting.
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

    /// Returns the setting's key inside its table.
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

impl Place {
    /// Rejects what is at this place, for `reason`.
    pub(crate) fn reject<T>(self, reason: impl fmt::Display) -> Result<T, Vec<Violation>> {
        Err(vec![Violation::Rejected {
            place: self,
            reason: reason.to_string(),
        }])
    }
}

impl Violation {
    /// Returns where the violation is, such as `detection.patterns[1]`.
    ///
    /// An unrecognized key is quoted if TOML requires it, so `detection."patterns[0]"` is a key and
    /// `detection.patterns[0]` is a list entry.
    pub(crate) fn address(&self) -> String {
        match self {
            Self::Missing(setting) => setting.to_string(),
            Self::Rejected { place, .. } => place.to_string(),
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
                    Place::Root => key,
                    Place::Table(_) | Place::Setting(_) | Place::Entry { .. } => {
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

impl fmt::Display for Place {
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
