# Declarations

Declarations (`crates/rollcall-declarations`) holds the facts that the user asserts about a date: manual overrides and holidays. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk. It depends only on Core, so a declaration cannot refer to an observation or a verdict.

---

## Contents

* **`ManualOverride`**: A `DeclaredStatus` with an optional `OverrideReason`. An empty reason is rejected by `OverrideReason::new`, and `OverrideReason::from_input` turns empty input into no reason.
* **`OverrideBounds`**: The inclusive lower and upper dates of a listing of overrides. Inverted bounds are an `InvertedBounds` error.
* **`HolidayStatus`**: Whether a date is no holiday, a weekday holiday, or a weekend holiday. The weekday test belongs to Core's `CalendarDate::is_weekend`; this crate does not classify weekdays itself.

---

## Declared Status

`ManualOverride` holds a `DeclaredStatus`, not Attendance's `AttendanceStatus`, because this crate cannot depend on Attendance. Attendance maps a `DeclaredStatus` to an `AttendanceStatus` when it computes effective attendance. The two enums have the same variants.

---

## Holidays

A holiday is held by callers as a bare `CalendarDate` in a `BTreeSet`, and this crate has no type for a declared holiday. `HolidayStatus::of` takes the declaration as a `bool` beside the date. The `FIXME` above `HolidayStatus` in `crates/rollcall-declarations/src/lib.rs` records the missing type.

---

## Enforcing I/O Purity

`crates/rollcall-declarations/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
