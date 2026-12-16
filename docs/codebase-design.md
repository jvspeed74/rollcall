# Rollcall: Codebase Design

| ---          | ---                                                                                     |
|--------------|-----------------------------------------------------------------------------------------|
| **Status**   | Approved                                                                                |
| **Date**     | 2026-12-11                                                                              |
| **Basis**    | [`technical-proposal.md`](technical-proposal.md); [`store-design.md`](store-design.md); test placement from [`test-plan.md`](test-plan.md) §10 |
| **Scope**    | Crate and module structure, seams, error types, invocation flow, and decisions          |

---

## 1. Summary

The workspace has four crates, one per component of
[Section 12.1](technical-proposal.md#121-components), under a virtual manifest. The crate dependency graph is
edge-for-edge identical to [Section 12.2](technical-proposal.md#122-dependencies): five edges, no edge between persistence
and inspection. Four is the minimum compliant count, because Section 12.2 requires that "each component is built as a
separate unit"; within one crate, `pub(crate)` items are visible everywhere, so nothing prevents core code from
naming `crate::persistence::*`.

---

## 2. Workspace layout

```
Cargo.toml                      virtual manifest: [workspace] members = ["crates/*"], resolver = "3",
                                [workspace.package], [workspace.dependencies],
                                [workspace.lints] with unsafe_code = "forbid",
                                inherited by every crate except rollcall-inspection
crates/rollcall-core/           Decision core        (§12.1)
crates/rollcall-inspection/     Network inspection   (§12.1)
crates/rollcall-persistence/    Persistence          (§12.1)
crates/rollcall/                Invocation shell     (§12.1), lib + bin "rollcall"
```

Edition 2024 requires an explicit `resolver = "3"` in a virtual manifest.

```mermaid
flowchart TD
    shell["rollcall"]
    persistence["rollcall-persistence"]
    inspection["rollcall-inspection"]
    core["rollcall-core"]
    shell --> persistence
    shell --> inspection
    shell --> core
    persistence --> core
    inspection --> core
```

Instability $I = C_e / (C_a + C_e)$, counting workspace edges only:

| Crate                  | $C_a$ | $C_e$ | $I$ |
|------------------------|-------|-------|-----|
| `rollcall`             | 0     | 3     | 1   |
| `rollcall-persistence` | 1     | 1     | 0.5 |
| `rollcall-inspection`  | 1     | 1     | 0.5 |
| `rollcall-core`        | 3     | 0     | 0   |

Every edge points toward lower $I$.

| Boundary    | Rationale carried (Section 12.3)                                              |
|-------------|-------------------------------------------------------------------------------|
| core        | Item 1: every rule testable with no network and no database                   |
| inspection  | Items 2 and 4: the only `unsafe` code and the only Windows network code       |
| persistence | Item 3: the only crate that depends on the database engine (`rusqlite`)       |
| shell       | Item 5: owns the replaceable clock and network sources                        |

The graph does not deviate from Section 12. The following refinements fill matters that
[Section 19](technical-proposal.md#19-deferred-to-detailed-design) leaves open: the shell owns the clock and network
traits; the core parses the configuration text; persistence calls the core's local-date and backup-naming functions.

---

## 3. Per-crate design

### 3.1 `rollcall-core`

Performs no input or output, never reads the clock, and contains no target-dependent `cfg` attribute; its only `cfg`
predicates are `test` and `feature = "test-util"` ([test-plan §10](test-plan.md#10-placement-in-the-workspace)).

| Module                        | Contents                                                                                                                                                                                                                                                                                                               | Proposal        |
|-------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------|
| `time`                        | `CalendarDate`, `RecordedInstant`, `ClockReading`, `local_date()` (the single local-date rule)                                                                                                                                                                                                                         | §8              |
| `detection::snapshot`         | `Snapshot`, `Adapter`, `SuffixCandidate`, `SuffixSource`, `OsText`, `Inspection`, `InspectionFailure`, `InspectionStep`, `Win32ErrorCode`                                                                                                                                                                              | §2.4            |
| `detection::profile`          | `DetectionProfile` (built only by `parse(MatchingRulesVersion, DetectionSettings)`, which validates patterns and exclusions under that version, requires at least one pattern and one admitted source, keeps the version, and returns every defect), `DetectionSettings`, `OfficePattern`, `PatternList`, `InvalidPattern`, `AdmissionPolicy`, `AdmittedSources`, `AdapterExclusion` | §2.4            |
| `detection::classify`         | `classify(&Snapshot, &DetectionProfile) -> Classification`: per adapter, the first exclusion that names it (`excluded_by`); per candidate, whether its source is admitted and the first pattern its suffix matches (`pattern_match`), evaluated for every candidate; `matched()` computes the first eligible match as `Provenance`, and `verdict()` derives from it                                                                                                                                  | §6.2, SC-2      |
| `detection::rules::{mod, v1}` | `MatchingRulesVersion`, `CURRENT`, `PatternDefect`, dispatch by version; each `vN` owns its pattern grammar, suffix normalization, comparison, and admission semantics, including its treatment of ill-formed `OsText`                                                                                                                  | §6.4, R-4       |
| `observation`                 | `ObservationNumber`, `Evidence`, `NewObservation` (its only constructor takes the `Inspection` and classifies it, so its provenance is `classify` output), `ObservationHeader`, `LocalDateMismatch`, `StoredObservation` (`new` checks that the parts agree; `reproduces` reclassifies, for tests and audits, not normal reads), `InvalidStoredObservation` | §2.4            |
| `attendance::qualification`   | `DayCounts` (carries its date; built only by `tally`, which panics on a header of another date), `DailyQualification { NoObservations, BelowThreshold, Qualifies }`, `qualify(DayCounts, DailyThreshold)` | §2.5, §7.1      |
| `attendance::view`            | `RecordView`: headers, corrections, and holidays from persistence for one `DateRange`; no snapshots; `new` sorts headers by local date and number and panics on a value outside the range or a repeated number | §5.2, §9.2  |
| `attendance::effective`       | `AttendanceStatus`, `HolidayStatus { None, Weekday, Weekend }` (built from a date by `of`), `effective_attendance()` | §2.5, SC-3      |
| `attendance::quarter`         | `Quarter`, `Quarter::containing()`, `days_left()`                                                                                                                                                                                                                                                                      | §5.2, §7.3      |
| `attendance::regression`      | `timestamp_regressions(&RecordView)`, whose headers are in ingestion order by construction                                                                                                                                                                                                                                                              | §7.4            |
| `calendar`                    | `parse_date` (the only parser of date text, for command-line input and for decoding; `YYYY-MM-DD` only; fails with `InvalidDate`), `ManualCorrection`, `CorrectionReason` (`new` rejects empty text; `from_input` makes it an absent reason), `DateRange` (rejects inverted ranges), `CorrectionBounds` (accessors `lower`, `upper`; `From<DateRange>`); holidays are a `BTreeSet<CalendarDate>` | §5.3            |
| `paths`                       | `DirectorySetting`, `HostPaths { config_dir, working_dir, profile_dir: Option<_> }` (settings resolve against `config_dir`, command-line paths against `working_dir`), `StoreDirectory` (absolute, not UNC), `BackupDirectory` (absolute), `DirectoryError`                                                            | §11.2 rule 4    |
| `config`                      | `Configuration` (holds a `DetectionProfile`), `ReportingPolicy`, `QuarterlyQuota`, `DailyThreshold`, `ResolvedLocations`, `SettingViolation`; `parse_and_validate(text, &HostPaths) -> Result<Configuration, ConfigError>`                                                                                             | §11             |
| `config::document` (private)  | Walk over the parsed `toml::Table`: each known key is taken out, so every leftover is an unknown setting, and a value that should be a table and is not is one violation                                                                                                                                               | §11.2 rule 3    |
| `report`                      | `SampleReport` (`assemble_sample(&NewObservation, DayCounts, DailyThreshold)` asserts that the counts are of the observation's date and include it), `DiagnoseReport` (owns the clock reading, snapshot, and profile; `assemble_diagnose` classifies them itself, and yields each adapter paired with its trace as `AdapterDiagnosis` and `CandidateDiagnosis`, with exclusion and pattern text looked up by position), `QuarterSummary` (`assemble_quarter_summary` derives the quarter from the view's range and asserts that the range is that quarter), `DailyHistory` (one `DayEntry` per date, with its `HolidayStatus` and `Option<ManualCorrection>`), `BackupReport`; `assemble_*()`. `CorrectionList` wraps `BTreeMap<CalendarDate, ManualCorrection>` and `HolidayList` wraps `BTreeSet<CalendarDate>`; each is built by `From` from what persistence returns, with no `assemble_*` | §5, §12.1       |
| `backup`                      | `BackupSequenceNumber` (`next_after` refuses overflow and is the only increment rule), `artifact_file_name(sequence, RecordedInstant) -> String`: `rollcall-{UTC instant, ISO 8601 basic, whole seconds}Z-{sequence}.sqlite3`, for example `rollcall-20251215T143005Z-42.sqlite3`                                                                                                                                                                                                                    | §8              |
| `test_util`                   | `#[cfg(any(test, feature = "test-util"))]`: value builders and strategies S-1 and S-2, built only through public constructors                                                                                                                                                                                          | test-plan §10.3 |

**Record types.** The types that carry the proposal's record invariants, as a sketch. Every field is private and every
constructor is fallible; the comments state what each constructor checks.

```rust
// time
pub struct CalendarDate(civil::Date);        // 0000-01-01..=9999-12-31
pub struct RecordedInstant { timestamp: jiff::Timestamp, offset: jiff::tz::Offset } // stored; local date is a CalendarDate
pub struct ClockReading { instant: RecordedInstant, tz_name: Option<TimeZoneName> } // read by the shell; tz_name is never stored

// detection::snapshot
pub struct OsText(Box<[u16]>);               // lossless: may be empty or ill-formed UTF-16; built from Vec<u16>
pub struct Adapter { name: OsText, kind: OsText, candidates: Vec<SuffixCandidate>, ipv4: Vec<Ipv4Addr> }
pub struct SuffixCandidate { value: OsText, source: SuffixSource }
pub struct InspectionFailure { step: InspectionStep, os_error: Option<Win32ErrorCode> }
pub struct InspectionStep(String);           // 1–64 bytes of [a-z0-9_.-]; never renamed once emitted
pub struct Win32ErrorCode(NonZeroU32);       // 0 is NO_ERROR, so it is not a failure cause

// detection::profile; profile identity is equality of full content
pub struct DetectionProfile { rules: MatchingRulesVersion, patterns: PatternList, admission: AdmissionPolicy }
pub struct OfficePattern(String);            // the text exactly as supplied; rules::vN computes the normalized form
pub struct PatternList { patterns: Vec<OfficePattern> } // nonempty; each valid under the profile's rules
pub enum AdmittedSources { PrimaryOnly, SearchOnly, Both }
pub enum AdapterExclusion { Name(String), Kind(String) }

// detection::classify
pub struct Provenance { adapter: u32, candidate: u32, pattern: u32 } // 0-based positions; values are looked up, never copied

// observation
pub struct ObservationNumber(NonZeroU64);    // at most i64::MAX
pub enum Evidence { Completed { snapshot: Snapshot, matched: Option<Provenance> }, Failed(InspectionFailure) }
pub struct NewObservation { at: RecordedInstant, profile: DetectionProfile, evidence: Evidence } // new(at, profile, Inspection) classifies
pub struct ObservationHeader { number: ObservationNumber, at: RecordedInstant, local_date: CalendarDate, verdict: Verdict }
                                             // new rechecks local_date against at (LocalDateMismatch)
pub struct StoredObservation { header: ObservationHeader, profile: DetectionProfile, evidence: Evidence }
pub struct DayCounts { date: CalendarDate, office: u64, total: u64 } // built only by tally(date, &[ObservationHeader])

// calendar and config
pub struct ManualCorrection { status: AttendanceStatus, reason: Option<CorrectionReason> }
pub struct CorrectionReason(String);         // nonempty
pub struct QuarterlyQuota(u8);               // 0..=92
pub struct DailyThreshold(NonZeroU32);
```

The verdict is office exactly when `Evidence::Completed` has `matched: Some(_)`; no type stores it separately.
The invariants these types carry, and which of them the database also enforces, are stated in
[store-design §3](store-design.md#3-logical-record-model).

**Enforcement.**

- `unsafe_code = "forbid"`, inherited from `[workspace.lints]` through `[lints] workspace = true`. The rule sits in
  the manifest rather than in a `#![forbid]` attribute because a `[lints]` table applies to every target of the
  package, `tests/` included, and an attribute covers only the crate it is written in.
- `crates/rollcall-core/clippy.toml` sets `disallowed-methods` for `std::time::SystemTime::now`,
  `std::time::Instant::now`, `jiff::Timestamp::now`, `jiff::ZonedDateTime::now`, `jiff::tz::TimeZone::system`,
  `jiff::tz::TimeZone::try_system`, `std::env::var`, `std::env::var_os`, and `std::env::current_dir`, and
  `disallowed-types` for `std::fs::File`. Feature selection cannot achieve this, because Cargo unifies the features of
  `jiff` across the workspace.
- Every validated type has private fields and a fallible constructor and does not implement `Default`. Because
  persistence is a separate crate, every value it decodes must pass core validation
  ([Section 9.2](technical-proposal.md#92-record-guarantees) item 4).
- `rules::v1` is frozen once a release stores observations under it. Configuration validation calls `rules::CURRENT`;
  stored profiles are re-parsed under their recorded version.
- `paths` implements the Windows path grammar explicitly (drive-absolute, UNC, verbatim) instead of calling
  `Path::is_absolute`, so how it classifies a path does not depend on the build target. It joins with the target's
  separator and applies the grammar to the joined path, so a relative or UNC base directory cannot yield a store
  directory.

**Configuration keys.** Text that is not TOML is one failure; in a TOML document, every violation is reported.

| Table       | Key                  | Value                                                              |
|-------------|----------------------|--------------------------------------------------------------------|
| `reporting` | `quarterly_quota`    | Integer                                                            |
| `reporting` | `daily_threshold`    | Integer                                                            |
| `detection` | `patterns`           | Array of strings                                                   |
| `detection` | `admitted_sources`   | Array of `"primary"` and `"search"`; both when absent              |
| `detection` | `adapter_exclusions` | Array of `{ name = … }` or `{ kind = … }` tables; none when absent |
| `locations` | `store_directory`    | String                                                             |
| `locations` | `backup_directory`   | String                                                             |

### 3.2 `rollcall-inspection`

| Module      | Contents                                                                                                                                       | Compiled on               |
|-------------|------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------|
| `lib`       | `#[cfg(windows)] pub fn inspect() -> rollcall_core::detection::snapshot::Inspection`; a partial read becomes an `InspectionFailure` (§2.4)     | Windows                   |
| `raw`       | `pub(crate) RawReport`, `RawAdapter` (operational status as the OS `i32`, names as `Vec<u16>`, connection suffix, interface search list, enumeration suffixes, IPv4), `ReadError { step: Step, os_error }`; `Step` names the failing OS call (`get_adapters_addresses`, `convert_interface_luid_to_guid`, `get_interface_dns_settings`) | `cfg(any(windows, test))` |
| `translate` | `pub(crate) fn translate(RawReport) -> Snapshot`: active filter (`IF_OPER_STATUS_UP`), space split (empty text gives no value), source assignment, order preserved, empties and repeats retained | `cfg(any(windows, test))` |
| `reader`    | `GetAdaptersAddresses`, `GetInterfaceDnsSettings`, `FreeInterfaceDnsSettings` → `RawReport` or `ReadError`                                     | `cfg(windows)`            |

- `[lints]`: `unsafe_code = "deny"` (so that `reader` can carry a module-level `allow`),
  `unsafe_op_in_unsafe_fn = "deny"`, `clippy::undocumented_unsafe_blocks = "deny"`,
  `clippy::multiple_unsafe_ops_per_block = "deny"`, matching the lints of branch `ci/windows-platform-probe`. The
  crate does not inherit `[workspace.lints]`, because Cargo rejects a `[lints]` table that both inherits and adds
  entries. A lint in `[workspace.lints]` reaches this crate only when this table repeats it.
- `windows-sys` is declared only under `[target.'cfg(windows)'.dependencies]`.

### 3.3 `rollcall-persistence`

[`store-design.md`](store-design.md) specifies the store this crate owns: the record model, DDL, open sequence,
connection settings, transactions, backup mechanism, and queries.

- `unsafe_code = "forbid"`, inherited from `[workspace.lints]`; `rusqlite = "=0.44.0"` with `bundled`, and `libsqlite3-sys = "=0.41.0"` (SQLite 3.55.0),
  pinned so that the engine behavior of [Section 13.3](technical-proposal.md#133-storage-facts) holds for the copy that
  runs ([Section 12.4](technical-proposal.md#124-technology-choices)). The persistence crate is synchronous: it uses no
  async runtime and spawns no thread ([store-design §2](store-design.md#2-persistence-client)).
  No `rusqlite` type appears in a public signature. Seams for tests, all `pub(crate)` and on the production path:
  `Store::open_with_deadline` and the trait `BackupSteps`
  ([test-plan §10.5](test-plan.md#105-persistence-seams-t-3-t-4)).
- Public surface: `Store` (private `Connection`, store file path, and invocation deadline; `Send`, not `Sync`),
  `StoreError` and its payload types, `BackupError`, `BackupArtifact`, `Removal { Removed, Absent }`. `list_corrections`
  returns `BTreeMap<CalendarDate, ManualCorrection>` and `list_holidays` returns `BTreeSet<CalendarDate>`.
- Every transactional method of `Store` takes `&mut self` and uses `transaction_with_behavior`, never
  `unchecked_transaction`. Every write is `BEGIN IMMEDIATE`; every read is one `BEGIN DEFERRED` transaction.

| Module             | Contents                                                                                                                                                                                                                                                                                                                                                           |
|--------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `store`            | `Store::open(&StoreDirectory)`, `Store::close(self) -> Result<(), StoreError>`; on a failed close, `close` handles the connection that rusqlite returns and reports the failure                                                                                                                                                                                    |
| `open` (private)   | Directory and file creation; the pre-open header check with `std::fs`; the identity and `sqlite_schema` comparison; creation; the switch into live mode; connection settings; the invocation deadline (§9.1, §9.5, §9.6; [store-design §5–7](store-design.md#5-opening-the-store))                                                                                 |
| `schema` (private) | The identity constants (`application_id` `0x524F4C4C`, `user_version` 1), the file name `rollcall.sqlite3`, and the DDL of [store-design §4](store-design.md#4-physical-schema) as text constants, used both to create and to compare                                                                                                                              |
| `codec` (private)  | The canonical snapshot encoding (format 1), the profile `content_key`, and the stored convention of the captured instant (through `jiff`, store-design §4.3); decoding goes only through core constructors and is aware of the matching-rules version, and a decoded profile is re-encoded and compared with its stored `content_key`                                                                                                                                                                                                  |
| `observations`     | `append_observation(&NewObservation) -> (ObservationNumber, DayCounts)` in one write transaction: profile insert-or-find, run-length snapshot reuse, insert, then the date's headers, counted by the core; `stored_observation(ObservationNumber) -> Option<StoredObservation>`                                                                                                                                                          |
| `calendar`         | `set_correction`, `remove_correction -> Removal`, `list_corrections(CorrectionBounds)`, `add_holiday`, `remove_holiday -> Removal`, `list_holidays`                                                                                                                                                                                                                |
| `view`             | `record_view(DateRange) -> RecordView` in one read transaction (§9.2 item 3); row queries only, each header decoded and its `local_date` rechecked                                                                                                                                                                                                                 |
| `backup`           | `backup(self, &BackupDirectory, RecordedInstant) -> Result<BackupArtifact, BackupError>` consumes and closes the store: reserve under `synchronous = FULL` (read the last number, apply `next_after`, write it), name via core, create exclusively with a share mode that forbids deletion and renaming, `VACUUM INTO`, confirm identity through the held handle, `integrity_check`, clean up, release (§9.4; [store-design §9](store-design.md#9-backup)) |

There is no trait over `Store`. Section 12.3 item 5 makes only the clock and the network replaceable; tests use a store
in a temporary directory.

### 3.4 `rollcall` (invocation shell)

| Module                                           | Contents                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
|--------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `main.rs`                                        | Composition root: `SystemClock`, `SystemNetwork`, `HostEnvironment::read()`, `run()`, `present`, which also presents a failure to read the host directories; on non-Windows targets, an unsupported-platform failure before stage 1                                                                                                                                                                                                                                                                             |
| `lib.rs`                                         | `pub fn run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource) -> Outcome`; `Outcome` exposes the typed result with `InvocationError` before presentation                                                                                                                                                                                                                                                                                                                                              |
| `cli`                                            | clap derive `Cli` and `Command` (11 subcommands) → `OperationRequest`; `into_request(&HostPaths)` validates the operation's inputs and resolves a backup destination; `--help` and `--version` are the success `Report::HelpOrVersion(clap::Error)`, which keeps clap's rendering and exit status, so `InvocationError::Usage` is only a usage error                                                                                                                                                                                                                                                                                                                                            |
| `sources`                                        | `trait Clock`, `trait NetworkSource`; `SystemClock` (`Timestamp::now` with `TimeZone::try_system`); `#[cfg(windows)] SystemNetwork`                                                                                                                                                                                                                                                                                                                                                                             |
| `environment`                                    | `HostEnvironment { working_dir, profile_dir: Option<_>, exe_dir, tz_set: bool }`; `pub fn new(working_dir, profile_dir, exe_dir, tz_set)` for tests and `read()` for `main`, which reads `USERPROFILE` (A-5), sets `tz_set` when `TZ` is present with any value, including empty (D16), and takes `exe_dir` from `std::env::current_exe` (D20). `invocation` locates the configuration document: `--config` if given, resolved against `working_dir`; otherwise `exe_dir\rollcall.toml`, with no other fallback |
| `invocation`                                     | Stage ordering of [Section 10.2](technical-proposal.md#102-order-of-work)                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `ops::{evidence, reports, calendar, protection}` | One module per operation group of [Section 5](technical-proposal.md#5-operations)                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `present`, `error`                               | Presentation of results and failures; `InvocationError`, `ClockError`                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `tests/`                                         | `invocation/` (one binary: harness, operations, failures, binary) and `architecture.rs` (edge check); every operation with a fixed clock, a fake network, and a temporary store; a run that resolves directories passes only on Windows                                                                                                                                                                                                                                                                         |

**Command line.** `rollcall [--config <path>] <command>`; `--config` may also follow the command. Every date is
`YYYY-MM-DD`. The commands are:

- `sample` and `diagnose`;
- `quarter <date>` and `history <from> <to>`;
- `correction set <date> <in-person|remote> [--reason <text>]`, `correction remove <date>`, and
  `correction list [--from <date>] [--to <date>]`;
- `holiday add <date>`, `holiday remove <date>`, and `holiday list`;
- `backup [--destination <directory>]`.

`unsafe_code = "forbid"`, inherited from `[workspace.lints]`. A root `clippy.toml` bans `jiff::ZonedDateTime::now` and `jiff::tz::TimeZone::system`
(see objection 1 in [Section 8](#8-objections-to-the-proposals-architecture)).

---

## 4. Seams between the core and input/output

| Seam                  | Mechanism                                                                    | Owner                         | Implementations                                                    |
|-----------------------|------------------------------------------------------------------------------|-------------------------------|--------------------------------------------------------------------|
| Clock                 | `trait Clock { fn capture(&self) -> Result<ClockReading, ClockError>; }`     | shell                         | `SystemClock`; test `FixedClock`, which can also fail              |
| Network               | `trait NetworkSource { fn inspect(&mut self) -> Inspection; }`               | shell                         | `SystemNetwork` (delegates to `rollcall_inspection::inspect`); test `FakeNetwork` |
| Host directories      | `HostEnvironment` → `HostPaths`                                              | shell reads, core consumes    | —                                                                  |
| Configuration         | `&str`                                                                       | shell reads, core parses      | —                                                                  |
| Store and rules       | Core value types (`NewObservation`, `RecordView`, `DayCounts`); no trait     | core defines, persistence produces and consumes | —                                                |
| OS report and translation | `pub(crate) RawReport`                                                   | inspection                    | `reader` produces, `translate` consumes                            |

- The clock and network are traits rather than values because reading them must be lazy and ordered: operations that
  do not use them ([Section 5.5](technical-proposal.md#55-resource-access-by-operation)) must not read them, and
  reads occur at stages 2 and 3.
- `NetworkSource` cannot live in the inspection crate: that would require an edge from inspection to the shell, which
  Section 12.2 forbids. In the core it would be a port with one production implementation.

---

## 5. Error types

| Crate       | Types                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Conversion                                               |
|-------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------|
| core        | Per module: `ConfigError` (`Malformed { reason }` for text that is not TOML, otherwise `Invalid(Vec<SettingViolation>)`), `ValueError` (the two reporting-policy values only), `ProfileError`, `ProfileErrors` (every `ProfileError` of one `parse`), `InvalidStoredObservation`, `DirectoryError`, `InputError` (`From<InvalidDate>`), `InvalidDate`, `EmptyReason`, `DateOutOfRange`, `InstantOutOfRange`, `UnknownRulesVersion`                                                                                                                                                                                                                                        | No umbrella type                                         |
| inspection  | None public; the internal `ReadError` becomes the core value `InspectionFailure`                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | —                                                        |
| persistence | `StoreError { Open, NotARollcallStore { found: ForeignFile }, IncompatibleStructure { mismatch: StructureMismatch }, LiveModeBusy { deadline }, LiveModeUnavailable { journal_mode }, Contention { deadline }, InvalidStoredValue { record: StoredRecord, cause: ValueDefect }, Engine { code, message }, Io { path, action, source } }`; every variant but `Io` carries the store file. `StoredRecord` names a row by its key as stored (`StoredText` bytes or the integer key), so a row whose key is invalid can be named, and nests the attribute that failed, so only attributes of that record kind are representable; `BackupReservation`, the single-row table, has no key. `ValueDefect` is one variant per rule a stored value breaks: a core error, or a defect only persistence detects (text not UTF-8, text outside its column's domain, an integer outside its column's domain, a `content_key` that disagrees with the profile's rows, a malformed snapshot encoding). `Engine` holds the engine's extended result code and message, not a `rusqlite` type; a `rusqlite` error that only a program defect can cause panics; `BackupError { ReservationNotConfirmed { cause: Box<StoreError> }, SequenceExhausted, DestinationExists { path, sequence }, CreateFailed { path, sequence, source }, CopyFailed { path, sequence, cause: CopyFailure }, CopyAndRemovalFailed { path, sequence, copy, removal }, ArtifactUnconfirmed { path, sequence, cause: UnconfirmedArtifact }, StoreNotClosed { path, sequence, cause: Box<StoreError> } }`; `CopyFailed` includes a failed `integrity_check` of the artifact, `ArtifactUnconfirmed`, including an unreadable held handle, leaves the file in place, and `StoreNotClosed` names a verified artifact whose store did not close ([store-design §9.2](store-design.md#92-failure-cleanup)); a `StoreError` nested in `BackupError` is boxed, because a `PathBuf` is 32 bytes on Windows, an inline `StoreError` makes `BackupError` 128 bytes, and 128 bytes is the `clippy::result_large_err` threshold | `From` core errors into `ValueDefect`; the row and file are attached at the decode site |
| shell       | `ClockError` (`UnresolvableTimezone`, and an instant outside the supported range); `InvocationError`, one variant per source (`Config { path, source }` names the configuration document), plus `WorkingDirectory`, `ExecutableDirectory`, `ConfigDocument { path, io }`, `TzSet` (D16), `DiagnoseInspectionFailed { failure }`, and `SampleInspectionFailed { observation: ObservationNumber, failure }`                                                                                                                                                                                                      | `From` every source error **except** `InspectionFailure` |

`thiserror` is used in the core, the persistence crate, and the shell. No type-erased error crosses a crate boundary.
No error enum is `#[non_exhaustive]`, because every crate has `publish = false` and exhaustive matches in the shell force
every new failure to be presented.

| [Section 14](technical-proposal.md#14-failure-handling-principles) principle | Mechanism                                                                                                                                                   |
|------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 1. No effect before validation                                               | `Store::open` takes a `StoreDirectory`, which only `paths` resolution builds, after its checks                                                              |
| 2. No partial results                                                        | Operations return `Result<Report, InvocationError>`; `Store::backup(self, ..)` closes the store before it returns a `BackupArtifact`                                                |
| 3. Inspection failure is evidence                                            | No `From<InspectionFailure> for InvocationError`; the sample variant requires the observation number, so a sample cannot report a failure before storing it |
| 4. Refusal over repair                                                       | Decoding goes only through core constructors; core value types do not implement `Default`                                                                   |
| 5. Defects interrupt                                                         | No `catch_unwind`, no "internal error" variant; invariant breaches panic                                                                                    |
| 6. Failures are specific                                                     | Every variant carries its resource: path, setting, observation number, or step with operating-system code                                                   |

---

## 6. Containment of Windows-specific code

| Crate       | Windows-specific content                                                           | Gating                                                                 | Testable off Windows                                      |
|-------------|------------------------------------------------------------------------------------|------------------------------------------------------------------------|-----------------------------------------------------------|
| core        | None                                                                               | `forbid(unsafe_code)`, no target-dependent `cfg`, `disallowed-methods` | All but comparisons of resolved directories               |
| inspection  | `reader`                                                                           | `cfg(windows)` module and target dependency                            | `raw`, `translate` (`cfg(any(windows, test))`)            |
| persistence | Share mode of the backup destination ([store-design §9](store-design.md#9-backup)) | `cfg(windows)` around `OpenOptionsExt::share_mode` only                | Only tests that open no store                             |
| shell       | `SystemNetwork`, `USERPROFILE`, system time-zone read                              | `cfg(windows)` in `sources` and `main`                                 | `cli`, and `run()` up to the reading of the configuration |

---

## 7. Invocation flow

| Stage ([Section 10.2](technical-proposal.md#102-order-of-work))       | Owner                                                                                      | Operations                                 |
|-----------------------------------------------------|--------------------------------------------------------------------------------------------|--------------------------------------------|
| 1a. Read the working, profile, and executable directories and whether `TZ` is set | `rollcall::environment` (`HostEnvironment::read` in `main`)              | all                                        |
| 1b. Refuse when `TZ` is set (D16)                   | `rollcall::invocation`                                                                     | all                                        |
| 1c. Locate and read the configuration document (D2) | `rollcall::invocation`                                                                     | all                                        |
| 1d. Parse, validate, resolve every directory        | `rollcall_core::config`, `rollcall_core::paths`                                            | all                                        |
| 1e. Validate operation inputs                       | `rollcall::cli` → `rollcall_core::calendar`, `rollcall_core::paths`                        | per operation                              |
| 2. Capture the instant                              | `rollcall::sources::Clock`; `rollcall_core::time::local_date`                              | sample, diagnose, quarter summary, backup  |
| 3. Inspect, then classify                           | `NetworkSource` → `rollcall_inspection::inspect` → `rollcall_core::detection::classify`    | sample, diagnose                           |
| 4. Open the store                                   | `rollcall_persistence::Store::open`                                                        | all except diagnose                        |
| 5. Perform the operation                            | `rollcall::ops::*` → `Store` methods and `rollcall_core::report::assemble_*`               | —                                          |
| 6. Release resources, deliver the result            | `Store::close`, `rollcall::present`, `main` → `ExitCode`                                   | all                                        |

Classification completes before the store opens, so a sample never holds the store open while waiting on the operating
system. In stage 5 of a sample, `append_observation` returns the observation number and the day's counts from one
transaction; on an inspection failure the shell then returns `SampleInspectionFailed { observation: n, .. }`.

---

## 8. Objections to the proposal's architecture

| # | Flaw                                                                                                                                                                         | Basis                                                                                                                                                   | Premise                                                                                     | Consequence                                                                                                                                 | Reversibility                               |
|---|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------|
| 1 | The declared time library does not read exactly "the host's timezone rules" (§2.3). `TimeZone::system()` falls back to `Etc/Unknown` instead of failing, and `ZonedDateTime::now()` uses it; `TimeZone::try_system()` consults the `TZ` environment variable before the Windows timezone setting. | Verified: `jiff-1.1.1/src/tz/timezone.rs:334` and the fallback that follows; `try_system()` at line 402; `jiff-1.1.1/src/tz/system/mod.rs:184–195`. `jiff = "1.0.1"` resolves to 1.1.1. Proposal §3.3 principle 5, §8. | A code path calls the API without the `try_` prefix, or a scheduled task's environment and a terminal's environment differ in `TZ`. | UTC offsets, or offsets that differ between invocations on one host, are stored permanently in append-only evidence, violating principle 5. | Costly to reverse (append-only records)     |
| 2 | Directory resolution is placed in the core (§12.1), but `std::path` semantics depend on the build target; rule 4 (§11.2) does not classify root-relative (`\dir`), drive-relative (`C:dir`), or UNC paths. | Inferred from the `std::path` documentation; §3.4 (SC-6), §3.3.                                                                                              | At least one development computer is not Windows.                                          | Core tests diverge by host, or ambiguous path forms are guessed, violating principle 5.                                                     | Reversible                                  |
| 3 | The dependency rules (§12.2) and component restrictions (§12.1) are enforced only by review.                                                                         | Verified: Cargo allows any workspace member to declare any dependency.                                                                                  | No continuous-integration check exists.                                                     | A dependency on `rusqlite` outside persistence, or an edge between persistence and inspection, can merge.                                  | Reversible                                  |
| 4 | A workflow with no Windows job leaves the Windows reader and the Windows targets of SC-6 untested.                                                                          | Verified: `.github/workflows/ci.yml:20–21` on `main` (`runs-on: ubuntu-latest`); branch listing.                                                         | The required jobs run on Linux only.                                                         | The Windows reader and the Windows build go untested.                                                                                       | Reversible                                  |

Mitigations in this design: the root `clippy.toml` bans the fallback APIs of objection 1 ([Section 3.4](#34-rollcall-invocation-shell)), and
D16 refuses an invocation in which `TZ` is set ([ADR 002](decisions/002-jiff-chosen-for-time.md)); `paths` implements the Windows path grammar explicitly for objection 2
([Section 3.1](#31-rollcall-core)) and D6 rejects the ambiguous forms. For objection 3, step S2 adds the
dependency-edge check, which rejects an edge between persistence and inspection; review checks the component
restrictions, such as `rusqlite` only in persistence. Step S3 adds the Windows job matrix for objection 4
([Section 10](#10-scaffolding-order)). The grammar
classifies a path the same way on every target. A joined path and a temporary directory do not carry over, so a test that
needs a directory to resolve passes only on Windows, the only platform CI runs (O1).

---

## 9. Decisions

| ID  | Subject                                                                                                 | Proposal                | Decision                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
|-----|---------------------------------------------------------------------------------------------------------|-------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| O1  | Operating systems of the development computers                                                          | SC-6 (§3.4)             | Every required CI job runs on Windows: the three Windows jobs of `.github/workflows/ci.yml`, which are its only jobs ([test-plan §8.1](test-plan.md#81-job-matrix)). Rollcall ships only for Windows 11 (N-7), and CI is the source of truth, so a test that passes only off Windows proves nothing about the shipped program. Development on other computers is possible and is not checked                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| O2  | Third-party crate for file identity, or omission of the check                                           | §9.4, §12.1             | Neither. Hold the created file open with `FILE_SHARE_READ \| FILE_SHARE_WRITE` (safe `std::os::windows::fs::OpenOptionsExt::share_mode`) for the whole copy, and check its header through that handle ([store-design §9](store-design.md#9-backup))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| D1  | Component that reads the timezone rules                                                                 | §8, §12.1               | The shell's `SystemClock`, as part of reading the clock                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| D2  | Component that parses the configuration text, and its format                                            | §12.1, §19              | The core parses TOML through `toml`, into a `toml::Table` that validation walks. `--config <path>` is optional; without it the document is `rollcall.toml` beside the executable, and a missing file fails with the path checked. Relative directories in the document resolve against its directory ([§11](technical-proposal.md#11-configuration))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| D3  | Report every configuration violation or only the first                                                  | §11.2                   | Every violation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| D4  | Encoding of the matching-rules version                                                                  | §2.4                    | Positive `u32` mapped to `enum MatchingRulesVersion` through `TryFrom<u32>`, no wildcard; never reused; an unknown value is an invalid stored value. A new version needs no store structure change ([store-design §13](store-design.md#13-evolution))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| D5  | Representation of inspection step identifiers                                                           | §2.4                    | Opaque text owned by the inspection crate, validated by core newtype `InspectionStep`: 1–64 bytes of `[a-z0-9_.-]` (bounds arbitrary; they give decoding a rule to check). A step once emitted is never renamed; the grammar is only ever widened                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| D6  | Root-relative, drive-relative, and UNC directory settings; profile-reference syntax                     | §11.2                   | A setting may begin with `~` or `%USERPROFILE%` (letter case ignored), followed by `\` or `/` and a relative path; it resolves against `HostPaths.profile_dir`, and fails when that is `None` or not absolute. The token is recognized only at the start; no other variable is expanded, and any other `%…%` token is rejected with an error that names the two recognized tokens. A bare token, `~user`, and a token with no separator after it are rejected. Root-relative (`\dir`), drive-relative (`C:dir`), and device (`\\.\`) paths are rejected. UNC paths, including `\\?\UNC\`, are rejected for the store directory (§9.1) and accepted for the backup directory and a per-invocation backup destination                                                                                                                                                                                                                                                                                                                             |
| D7  | Operating-system text that is not valid UTF-16                                                          | §2.4                    | `OsText(Box<[u16]>)`, stored as UTF-16LE code units; never substitute U+FFFD. Matching-rules v1 must state that ill-formed text is malformed (D19)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| D8  | Local date stored, or derived at read                                                                   | §8, §19                 | Stored as ISO-8601 text; computed only by `rollcall_core::time::local_date`; rechecked on every read, including reports; never derived in SQL                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| D9  | Result of a sample whose inspection failed                                                              | §5.1, §6.5              | The failure and its observation number. `append_observation` returns the counts in either case; whether the result shows them is a result-format decision                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| D10 | Behavior of the binary on hosts other than Windows                                                      | N-7 (§3.2), SC-6 (§3.4) | Libraries compile everywhere; `main` exits with an unsupported-platform failure                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| D11 | Store file name within the store directory                                                              | §9.1                    | The persistence constant `rollcall.sqlite3`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| D12 | Bounded waiting time for store access                                                                   | §19                     | An invocation deadline of 10,000 ms, a persistence constant; SQLite's busy timeout is per statement, so it is reset to the remaining time before each statement that can wait ([store-design §7.2](store-design.md#72-bounded-wait-d12))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| D13 | Creation of a missing backup destination directory                                                      | §5.4, §9.1              | Refuse; Section 9.1 creates only the store directory                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| D14 | Application of rule 4 to a per-invocation backup destination                                            | §11.1, §11.2            | Yes, through `rollcall_core::paths`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| D15 | Library selection                                                                                       | §12.4, §19              | Keep `clap`, `thiserror`, `jiff`; add `toml` to the core (D2); add `rusqlite = "=0.44.0"` (`bundled`), `libsqlite3-sys = "=0.41.0"`, and `windows-sys`. sqlx is rejected ([store-design §2](store-design.md#2-persistence-client)). Test-only: `proptest` (also optional in core behind `test-util`), `tempfile`, `serde_json` ([test-plan §10.3](test-plan.md#103-shared-test-support), [§10.9](test-plan.md#109-dependency-edge-check))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| D16 | Treatment of the `TZ` environment variable (objection 1)                                                | §2.3, §8                | Refuse. When `HostEnvironment.tz_set` is true, stage 1 fails with `InvocationError::TzSet` before the clock, the network, or the store is read; `SystemClock` then reads the Windows setting through `TimeZone::try_system()`. jiff is the only time library ([ADR 002](decisions/002-jiff-chosen-for-time.md))                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| D17 | Validity of an empty adapter-exclusion text                                                             | §2.4                    | Reject: it would exclude every adapter whose name or kind is empty                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| D18 | Empty manual-correction reason                                                                          | §2.5                    | Normalize empty input to an absent reason                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| D19 | Matching-rules v1 treatment of ill-formed UTF-16 suffixes, and the definition of whitespace in patterns | §2.4                    | Ill-formed text is malformed and matches no pattern; whitespace definition undecided (Unicode `White_Space` or ASCII). Fix both before v1 stores observations (R-4)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| D20 | Layout of the distributable                                                                             | §11.1, §19              | Flat. One zip per target triple holds `rollcall.exe`, `rollcall.example.toml`, `README.txt`, and the license files at its root, with no top-level folder, and never a `rollcall.toml`. The user unpacks it into a per-user folder such as `%LOCALAPPDATA%\Programs\rollcall` (no elevation, G-6) and upgrades by extracting over that folder, never deleting it, which would delete the configuration. The store directory must lie outside it. `cargo install` is not a channel, because its default configuration would sit in `~\.cargo\bin`; winget, an installer, checksums, and signing are deferred to a release design. Rollcall must run in place: started through a hard link, it looks beside the link (measured on 2026-12-11 by a probe program on a Windows 11 Home 10.0.26300 host, rustc 1.100.0, whose `std::env::current_exe` returned the link's path). Behavior through a symbolic link is unknown. No environment variable names the configuration, because environment differs between scheduled and terminal invocations |

---

## 10. Scaffolding order

Each step and each slice leaves `cargo build --workspace --locked` and `cargo test --workspace --locked` passing.

| Step | Action                                                                                         | Property that holds afterward                               |
|------|------------------------------------------------------------------------------------------------|-------------------------------------------------------------|
| S1   | Convert to a virtual manifest; move the package to `crates/rollcall`                           | Binary name `rollcall` unchanged                            |
| S2   | Add the three library crates with the Section 12.2 edges, lints, and `clippy.toml`; the dependency-edge test ([test-plan §10.9](test-plan.md#109-dependency-edge-check)) | The workspace edges equal the Section 12.2 graph; forbidden edges fail `cargo test` |
| S3   | Continuous integration: the Windows matrix (O1)                                                 | Every required job runs the edge test                       |

Feature work follows S3 in vertical slices. Each slice takes its operations through every crate they touch, in this
order:

| Slice    | Contents                                                                                                                                                                                                                                                                                         | Property that holds afterward                                      |
|----------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------|
| Spine    | Reporting policy values, `CalendarDate`, `paths`, the pattern grammar, profile types, `config`, calendar input types with `AttendanceStatus`, `cli`, `environment`, stage 1, presentation; `run()` with its final signature; `Clock`, `NetworkSource`, `ClockReading`, and `Inspection` declared | Every operation refuses invalid input and configuration in stage 1 |
| Calendar | `schema`, store open and close, corrections and holidays, `CorrectionList` and `HolidayList`, the six calendar operations. Adding `rusqlite` changes `Cargo.lock` in a `build` commit                                                                                                            | The calendar operations work against a real store                  |
| Diagnose | Time and snapshot types, matching-rules comparison, `classify` with `Provenance`, `raw`, `translate`, then `reader`, `SystemClock`, `SystemNetwork`, the diagnose operation and its inspection-failure variant, `test_util`                                                                      | `rollcall diagnose` runs on a real host                            |
| Sample   | Observation types, `qualify`, `codec`, `append_observation`, the sample operation and its inspection-failure variant                                                                                                                                                                             | A sample stores an observation                                     |
| Reports  | `effective_attendance`, `Quarter`, timestamp regressions, `record_view`, report assembly, the quarter summary and daily history operations                                                                                                                                                       | Stored records are reported                                        |
| Backup   | `BackupSequenceNumber`, `artifact_file_name`, the store backup, the backup operation                                                                                                                                                                                                             | All 11 operations are exercised end to end                         |

Within a slice, signatures with `todo!()` bodies and `#[ignore]` tests come first, and the bodies follow. A slice merges
when its own tests pass. A `todo!()` remains only on a path that a later slice owns. A lint that fires on unfinished code
is silenced with `#[expect(..., reason = "scaffold")]`, not `#[allow]`.

---

## 11. Expected change cost

A model, not a measurement: no domain code exists. One touched module counts as one unit.

| Change                                         | Modules touched | Crates touched |
|------------------------------------------------|-----------------|----------------|
| New matching-rules version                     | 2               | 1              |
| Translation change (A-2 or A-4 false)          | 1–2             | 1              |
| New profile-directory source (A-5 false)       | 1               | 1              |
| Restore operation (Q-5)                        | 5               | 3              |
| Alternative-profile audit operation (Q-2)      | 5–6             | 3              |
| Store structure change                         | 3               | 1              |
| Failure classification and exit statuses       | 2–3             | 1–2            |
| Command-line or result-format change           | 1–2             | 1–2            |
| New configuration setting                      | 2–3             | 1–2            |
| New detection signal (N-5)                     | 6               | 3              |

A single crate with the same modules yields the same counts; the crate split changes enforcement, not change cost.
Result-format changes in `rollcall_core::report` recompile all four crates; the build-time cost is unmeasured.
