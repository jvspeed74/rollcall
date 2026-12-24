#![expect(dead_code, unused_variables, clippy::ptr_arg, reason = "scaffold")]

use toml::Table;

use super::{ConfigError, Violation};

pub(super) fn parse(text: &str) -> Result<Table, ConfigError> {
    todo!()
}

pub(super) fn take_table(
    root: &mut Table,
    name: &str,
    violations: &mut Vec<Violation>,
) -> Option<Table> {
    todo!()
}

pub(super) fn report_unknown(table: &Table, prefix: Option<&str>, violations: &mut Vec<Violation>) {
    todo!()
}
