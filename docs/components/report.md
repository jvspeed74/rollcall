# Report assembly

Report assembly (`crates/rollcall-report`) builds the result of every operation from values that the other crates supply: the diagnose, sample, quarter-summary, and daily-history reports, the lists of overrides and holidays, and the backup report. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk.

---

## Assembly Functions

* **`DiagnoseReport::assemble`**: Builds the per-adapter, per-candidate account of one classification.
* **`SampleReport::assemble`**: Builds the verdict, counts, and daily qualification of one sample.
* **`QuarterSummary::assemble`**: Builds the quarter summary, including the days still required and the days left from the invocation's local date.
* **`DailyHistory::assemble`**: Builds one entry for every date of a range, including dates without observations.

---

## Panic Boundaries

Panics are reserved strictly for internal invariant violations that indicate a bug in Rollcall:

* `SampleReport::assemble` panics if the daily counts belong to another date or omit the sample being assembled.
* `QuarterSummary::assemble` panics if the `RecordView` does not span exactly one calendar quarter.
* `AdapterDiagnosis::excluded_by` and `AdapterDiagnosis::candidates` panic if the classification names an exclusion or a pattern that the profile does not hold. `DiagnoseReport::assemble` classifies with the profile it keeps, so a report it returns never does.

---

## Enforcing I/O Purity

`crates/rollcall-report/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
