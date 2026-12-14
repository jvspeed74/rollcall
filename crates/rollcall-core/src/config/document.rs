//! The walk over the parsed document. Each known value is taken out of its table, so that what
//! remains is unknown, and no single bad value hides the others (D3).

#![expect(dead_code, unused_variables, clippy::ptr_arg, reason = "scaffold")]

use toml::Table;

use super::{ConfigError, SettingViolation};

/// # Errors
///
/// Returns [`ConfigError::Malformed`] if `text` is not a TOML document.
pub(super) fn parse(text: &str) -> Result<Table, ConfigError> {
    todo!()
}

/// Takes the table `name` out of `root`. An absent table is empty, so that its keys are reported
/// as missing. A value that is not a table is one violation named `name`, and yields `None`.
pub(super) fn take_table(
    root: &mut Table,
    name: &str,
    violations: &mut Vec<SettingViolation>,
) -> Option<Table> {
    todo!()
}

/// Reports every key left in `table` as unknown. `prefix` is the table's name, or `None` for the
/// root.
pub(super) fn report_unknown(
    table: &Table,
    prefix: Option<&str>,
    violations: &mut Vec<SettingViolation>,
) {
    todo!()
}
