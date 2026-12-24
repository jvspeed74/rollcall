//! The steps that every level of the document shares: opening a table, reading a setting, and
//! combining what was found.

use toml::{Table, Value};

use crate::violation::{Place, Setting, TableName, Violation};

/// A checked value, or every violation found while checking it.
pub(crate) type Checked<T> = Result<T, Vec<Violation>>;

/// Keeps both values, or the violations of both.
pub(crate) fn both<A, B>(a: Checked<A>, b: Checked<B>) -> Checked<(A, B)> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(mut violations), Err(more)) => {
            violations.extend(more);
            Err(violations)
        }
        (Err(violations), Ok(_)) | (Ok(_), Err(violations)) => Err(violations),
    }
}

/// Collects every value in order, or the violations of every item. Unlike [`Iterator::collect`],
/// it does not stop at the first rejected item.
pub(crate) fn collect_all<T>(items: impl Iterator<Item = Checked<T>>) -> Checked<Vec<T>> {
    let mut collected = Ok(Vec::new());
    for item in items {
        collected = both(collected, item).map(|(mut values, value)| {
            values.push(value);
            values
        });
    }
    collected
}

/// Adds `violations` to `checked`. If there are none, `checked` is unchanged.
pub(crate) fn with_violations<T>(checked: Checked<T>, violations: Vec<Violation>) -> Checked<T> {
    match checked {
        Ok(value) if violations.is_empty() => Ok(value),
        Ok(_) => Err(violations),
        Err(mut found) => {
            found.extend(violations);
            Err(found)
        }
    }
}

/// Parses the table at `place` with `parse`, and adds a violation for each key not in
/// `known_keys`.
pub(crate) fn parse_table<T>(
    place: Place,
    value: &Value,
    known_keys: &[&str],
    parse: impl FnOnce(&Table) -> Checked<T>,
) -> Checked<T> {
    let Value::Table(table) = value else {
        return place.reject(wrong_kind("a table", value));
    };
    let unrecognized = table
        .keys()
        .filter(|key| !known_keys.contains(&key.as_str()))
        .map(|key| Violation::Unrecognized {
            within: place,
            key: key.clone(),
        })
        .collect();
    with_violations(parse(table), unrecognized)
}

/// Parses the table `name` of `root`. An absent table has no keys, so it parses as an empty one.
pub(crate) fn parse_named_table<T>(
    root: &Table,
    name: TableName,
    parse: impl FnOnce(&Table) -> Checked<T>,
) -> Checked<T> {
    let absent = Value::Table(Table::new());
    let value = root.get(name.key()).unwrap_or(&absent);
    let known_keys: Vec<&str> = Setting::ALL
        .into_iter()
        .filter(|setting| setting.table() == name)
        .map(Setting::key)
        .collect();
    parse_table(Place::Table(name), value, &known_keys, parse)
}

/// What a setting that the user did not write becomes.
pub(crate) enum IfAbsent<T> {
    /// A [`Violation::Missing`].
    Report,
    Use(T),
}

/// Parses `setting` with `parse` if the user wrote it, and otherwise does what `if_absent` says.
pub(crate) fn parse_setting<T>(
    table: &Table,
    setting: Setting,
    if_absent: IfAbsent<T>,
    parse: impl FnOnce(Setting, &Value) -> Checked<T>,
) -> Checked<T> {
    match (table.get(setting.key()), if_absent) {
        (Some(value), _) => parse(setting, value),
        (None, IfAbsent::Use(default)) => Ok(default),
        (None, IfAbsent::Report) => Err(vec![Violation::Missing(setting)]),
    }
}

pub(crate) fn text(place: Place, value: &Value) -> Checked<&str> {
    match value {
        Value::String(text) => Ok(text),
        other => place.reject(wrong_kind("a string", other)),
    }
}

pub(crate) fn integer(place: Place, value: &Value) -> Checked<i64> {
    match value {
        Value::Integer(integer) => Ok(*integer),
        other => place.reject(wrong_kind("an integer", other)),
    }
}

/// The entries of a list setting, each with its place.
pub(crate) fn entries(
    setting: Setting,
    value: &Value,
) -> Checked<impl Iterator<Item = (Place, &Value)>> {
    let Value::Array(entries) = value else {
        return Place::Setting(setting).reject(wrong_kind("an array", value));
    };
    Ok(entries
        .iter()
        .enumerate()
        .map(move |(index, entry)| (Place::Entry { setting, index }, entry)))
}

/// The reason for rejecting `found` where `expected` belongs.
pub(crate) fn wrong_kind(expected: &str, found: &Value) -> String {
    format!(
        "expected {expected}, found a value of type {}",
        found.type_str()
    )
}
