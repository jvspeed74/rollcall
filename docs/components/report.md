# Report assembly

Report assembly (`crates/rollcall-report`) builds the result of every operation from values that the other crates supply: the diagnose, sample, quarter-summary, and daily-history reports, the lists of overrides and holidays, and the backup report. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk.

---

## Assembly Functions

* **`assemble_diagnose`**: Builds the per-adapter, per-candidate account of one classification.
* **`assemble_sample`**: Builds the verdict, counts, and daily qualification of one sample.
* **`assemble_quarter_summary`**: Builds the quarter summary, including the days still required and the days left from the invocation's local date.
* **`assemble_daily_history`**: Builds one entry for every date of a range, including dates without observations.

---

## Panic Boundaries

Panics are reserved strictly for internal invariant violations that indicate a bug in Rollcall:

* `assemble_sample` panics if the daily counts belong to another date or omit the sample being assembled.
* `assemble_quarter_summary` panics if the `RecordView` does not span exactly one calendar quarter.

---

## Enforcing I/O Purity

`crates/rollcall-report/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
