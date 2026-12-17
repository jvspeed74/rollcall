# Decision core

The decision core (`crates/rollcall-core`) computes every conclusion Rollcall reaches—whether a network inspection matches the office, whether a day counts as an office day, and how far a quarter has progressed. It is pure business logic: it accepts values, returns values, and never touches the system clock, network, or disk.

---

## Module Architecture

* **`config`**: Parses TOML configuration text into a validated `Configuration`, using `paths` to resolve directories.
* **`detection`**: Defines the network `Snapshot`, the office `DetectionProfile`, and the `classify` function that compares them.
* **`observation`**: Combines a timestamp, detection profile, and network inspection into a storable sample record.
* **`attendance`**: Evaluates observations, manual overrides, and holidays to determine daily attendance status.
* **`report`**: Assembles output models for reporting operations (summaries and histories).
* **`time`, `calendar`, & `backup`**: Provide shared domain primitives such as `CalendarDate`, `ManualOverride`, and `BackupSequenceNumber`.

---

## Inspection Classification & Provenance

The `classify` function evaluates every adapter and DNS suffix in a `Snapshot`, recording excluded adapters, admitted suffixes, and pattern matches. The resulting `Classification` exposes the full audit trail alongside the first matching verdict:

* **Single source of truth:** Both `diagnose` (which displays the full classification) and `sample` (which stores the winning match) call `classify`, guaranteeing identical verdicts.
* **Tamper-proof observations:** `NewObservation::new` invokes `classify` internally—callers cannot construct an observation whose verdict contradicts its underlying inspection evidence.
* **Index-based provenance:** A match is recorded as a `Provenance` storing integer indices for the adapter, suffix, and pattern rather than duplicated strings. Text is resolved by index on demand, ensuring it always reflects the exact recorded data.
* **Lossless encoding (`OsText`):** Adapter names and suffixes are stored as raw UTF-16 code units reported by Windows. Converting to standard UTF-8 `String` would replace unpaired surrogates with `U+FFFD`, risking collisions between distinct suffixes in immutable records.

---

## Matching Rule Versioning

Matching rules are versioned as submodules under `detection::rules` (starting with `v1`). Each rule module defines valid pattern syntax, suffix normalization and comparison logic, and admission/exclusion semantics.

* **Forward validation:** New configuration files are validated against `rules::CURRENT`.
* **Historical fidelity:** Stored profiles are evaluated using the rule version recorded alongside them so historical observations never change meaning across upgrades.
* **Immutability:** Once a release stores observations under a rule version, that module is frozen. Behavioral changes require a new module with a new version number; old modules remain in the codebase and version numbers are never reused.

---

## Daily Attendance & Reporting

1. `DayCounts::tally` aggregates a day's observations.
2. `qualify` compares the office observation count against the daily threshold.
3. `effective_attendance` combines the qualification result with any manual override or holiday to determine the final attendance status.

Reports operate over a `RecordView`, which gathers all observations, overrides, and holidays within a date range. Records are linked strictly by date rather than foreign keys—observations are keyed by sequence number, while overrides and holidays are keyed by date and retain only their current state (no edit history).

> **Date Range Constraint:** The [time model](../technical-proposal.md#8-time-model) restricts dates to years `0000` through `9999` because persistence sorts dates lexicographically as `YYYY-MM-DD` strings, which only preserves chronological order for four-digit years.

---

## Validation & Panic Boundaries

Domain constructors (such as `QuarterlyQuota::new`) validate inputs and return `Err` on invalid data. Persistence reconstructs stored values through these exact same constructors so corrupted database records fail the same checks as bad user input. These types intentionally omit `Default` to prevent silent fallback values.

Panics are reserved strictly for internal invariant violations that indicate a bug in Rollcall:

* `RecordView::new` panics if a record falls outside its date bounds or contains a duplicate observation number.
* `DayCounts::tally` panics if passed an observation from a different date.
* `assemble_sample` panics if the daily counts belong to another date or omit the sample being assembled.
* `assemble_quarter_summary` panics if the `RecordView` does not span exactly one calendar quarter.

---

## Configuration & Path Resolution

* **Exhaustive error reporting:** `parse_and_validate` walks the parsed TOML table setting by setting rather than deserializing directly into a struct. This ensures Rollcall [reports every invalid setting at once](../technical-proposal.md#112-rules) instead of halting on the first error.
* **Platform-independent Windows paths:** `paths` implements custom Windows path classification instead of relying on `std::path`, whose behavior varies by host OS during cross-platform development. Validation runs a second time after joining relative paths to their base directory—ensuring a store directory resolving to a network share is rejected even if the raw setting appeared local.
* **Dot segments are rejected, not folded:** a `.` or `..` segment is an error because folding `..` away is only correct when no earlier segment is a symlink or junction, and `paths` cannot ask the filesystem. A lexical fold could silently name a different directory than the operating system would.

---

## Enforcing I/O Purity

`crates/rollcall-core/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem. (Disabling `jiff` clock features at the crate level is ineffective because Cargo unifies feature flags across the workspace and the invocation shell requires them.)

All other crates delegate domain calculations to the core—including local date derivation, daily observation tallies, next backup sequence numbers, and backup filenames.