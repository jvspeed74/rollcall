# Attendance

Attendance (`crates/rollcall-attendance`) decides whether a day counts as an office day. It holds the reporting policy values, daily qualification, effective attendance, the `RecordView` of a range of dates, and timestamp regressions. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk.

---

## Module Architecture

* **`policy`**: Defines the reporting-policy values: `QuarterlyQuota`, `DailyThreshold`, `ReportingPolicy`, and the `ValueError` that their constructors return.
* **`qualification`**: Defines `DayCounts` and `qualify`.
* **`effective`**: Defines `AttendanceStatus` and `effective_attendance`.
* **`view`**: Defines `RecordView`.
* **`regression`**: Defines `timestamp_regressions`.

---

## Daily Attendance

1. `DayCounts::tally` aggregates a day's observations.
2. `qualify` compares the office observation count against the daily threshold.
3. `effective_attendance` combines the qualification result with any manual override or holiday to determine the final attendance status.

Reports operate over a `RecordView`, which gathers all observations, overrides, and holidays within a date range. Records are linked strictly by date rather than foreign keys—observations are keyed by sequence number, while overrides and holidays are keyed by date and retain only their current state (no edit history).

---

## Validation & Panic Boundaries

Domain constructors (such as `QuarterlyQuota::new`) validate inputs and return `Err` on invalid data. Persistence reconstructs stored values through these exact same constructors so corrupted database records fail the same checks as bad user input. These types intentionally omit `Default` to prevent silent fallback values.

Panics are reserved strictly for internal invariant violations that indicate a bug in Rollcall:

* `RecordView::new` panics if a record falls outside its date bounds or contains a duplicate observation number.
* `DayCounts::tally` panics if passed an observation from a different date.

---

## Enforcing I/O Purity

`crates/rollcall-attendance/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
