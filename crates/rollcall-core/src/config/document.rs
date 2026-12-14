//! The loose mirror of the configuration document. Every value is untyped and every unknown key is
//! collected, so that validation can report every violation (D3).

#![expect(dead_code, unused_variables, reason = "scaffold")]

use serde::Deserialize;
use toml::{Table, Value};

use super::SettingViolation;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct Document {
    pub(super) reporting: Reporting,
    pub(super) detection: Detection,
    pub(super) locations: Locations,
    #[serde(flatten)]
    pub(super) unknown: Table,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct Reporting {
    pub(super) quarterly_quota: Option<Value>,
    pub(super) daily_threshold: Option<Value>,
    #[serde(flatten)]
    pub(super) unknown: Table,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct Detection {
    pub(super) patterns: Option<Value>,
    pub(super) admitted_sources: Option<Value>,
    pub(super) adapter_exclusions: Option<Value>,
    #[serde(flatten)]
    pub(super) unknown: Table,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct Locations {
    pub(super) store_directory: Option<Value>,
    pub(super) backup_directory: Option<Value>,
    #[serde(flatten)]
    pub(super) unknown: Table,
}

/// Fails only when `text` is not a TOML document of this shape.
pub(super) fn parse(text: &str) -> Result<Document, SettingViolation> {
    todo!()
}
