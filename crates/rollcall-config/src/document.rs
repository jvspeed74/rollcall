//! Steps shared by the code that walks a document: opening a table, reading a setting or its
//! entries, and merging results.
//!
//! A rejected value does not end the walk. Each step returns its violations in a [`Checked`] value,
//! to be merged with the others, so that one rejection does not hide another.

use toml::{Table, Value};

use crate::violation::{Place, Setting, TableName, Violation};

/// The result of checking part of a document: the checked value, or the violations found in that
/// part.
pub(crate) type Checked<T> = Result<T, Vec<Violation>>;

/// Pairs the values of `a` and `b`, or returns all the violations from whichever of them failed.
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

/// Gathers the values of `items` into a `Vec`, or the violations of every rejected item.
///
/// Consumes all of `items`. Collecting into a `Result` instead would stop at the first `Err` and
/// lose the violations of later items.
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

/// Rejects `checked` if `violations` is not empty, adding them to any violations it already holds.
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

/// Parses `value` as the table at `place`, rejecting any key that is not in `known_keys`.
///
/// `parse` runs even if the table has unknown keys, and each of them rejects the result with a
/// [`Violation::Unrecognized`]. A `value` that is not a table is rejected at `place` without
/// calling `parse`.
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

/// Parses the table `name` in `root`, accepting the key of each [`Setting`] that belongs to it.
///
/// If the table is absent, `parse` receives an empty one, so [`parse_setting`] finds each of its
/// settings absent.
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

/// What [`parse_setting`] does for a setting that the document leaves out.
pub(crate) enum IfAbsent<T> {
    /// The setting is required, so the result is a [`Violation::Missing`].
    Report,
    Use(T),
}

/// Reads `setting` from `table` and parses its value, or applies `if_absent` if the key is not
/// there.
///
/// `table` must be the table that [`Setting::table`] names: only [`Setting::key`] is looked up in
/// it, and the pairing is not checked. `if_absent` never replaces a value that is present, so a
/// value that `parse` rejects does not become the default.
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

/// Returns the entries of the array that `setting` holds, in the order written, each with its
/// [`Place::Entry`].
///
/// A `value` that is not an array is rejected at the setting. An empty array yields nothing and is
/// not rejected here, so a setting that needs an entry must check for one itself.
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

/// Builds the message for a value of the wrong TOML type, such as
/// `expected a table, found a value of type integer`.
///
/// `expected` is a noun phrase that includes its article, such as `a table`.
pub(crate) fn wrong_kind(expected: &str, found: &Value) -> String {
    format!(
        "expected {expected}, found a value of type {}",
        found.type_str()
    )
}
