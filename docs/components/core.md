# Core

Core (`crates/rollcall-core`) holds the civil-time vocabulary that every other crate shares: the date, the offset timestamp, the date range, and the quarter. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk. It depends on no other workspace crate.

---

## Module Architecture

* **`time`**: Holds the values that come from reading the clock.
* **`calendar`**: Holds the civil calendar, from a single date to a quarter. Overrides and holidays are not part of it; they belong to declarations.

`time` depends on `calendar`, never the reverse: a clock reading yields a date, and a date never turns back into an instant.

`CalendarDate::is_weekend` lives here so that no other crate must call into `jiff` to classify a date as a weekday or a weekend date.

---

## Local Date Determination

`OffsetTimestamp::local_date` is the single rule that turns a captured instant and its offset into a date. Every crate that needs a local date delegates to it, so two crates cannot derive different dates from the same instant and offset.

> **Date Range Constraint:** The [time model](../technical-proposal.md#8-time-model) restricts dates to years `0000` through `9999` because persistence sorts dates lexicographically as `YYYY-MM-DD` strings, which only preserves chronological order for four-digit years.

---

## Enforcing I/O Purity

`crates/rollcall-core/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem. (Disabling `jiff` clock features at the crate level is ineffective because Cargo unifies feature flags across the workspace and the invocation shell requires them.) The `jiff` clock and timezone functions are banned in this file because Core is the only pure crate that depends on `jiff`.
