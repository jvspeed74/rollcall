# Rollcall: Preliminary Codebase Design

| ---          | ---                                                                                     |
|--------------|-----------------------------------------------------------------------------------------|
| **Status**   | Preliminary; reviewed by `rust-data-modeler` ([Section 12](#12-data-model-review))      |
| **Date**     | 2026-12-10; revised 2026-12-11                                                          |
| **Basis**    | [`technical-proposal.md`](technical-proposal.md) at `de3eca4`; [`store-design.md`](store-design.md) |
| **Scope**    | Crate and module structure, seams, error types, invocation flow, and open decisions     |

Line references of the form "l.N" refer to lines of [`technical-proposal.md`](technical-proposal.md) at `de3eca4`.

---

## 1. Summary

The workspace has four crates, one per component of
[Section 12.1](technical-proposal.md#121-components), under a virtual manifest. The crate dependency graph is
edge-for-edge identical to [Section 12.2](technical-proposal.md#122-dependencies): five edges, no edge between persistence
and inspection. Four is the minimum compliant count, because Section 12.2 requires that "each component is built as a
separate unit" (l.865); within one crate, `pub(crate)` items are visible everywhere, so nothing prevents core code from
naming `crate::persistence::*`.

---

## 2. Workspace layout

```
Cargo.toml                      virtual manifest: [workspace] members = ["crates/*"], resolver = "3",
                                [workspace.package], [workspace.dependencies], [workspace.lints]
crates/rollcall-core/           Decision core        (§12.1 l.841)
crates/rollcall-inspection/     Network inspection   (§12.1 l.843)
crates/rollcall-persistence/    Persistence          (§12.1 l.842)
crates/rollcall/                Invocation shell     (§12.1 l.844), lib + bin "rollcall"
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

Performs no input or output, never reads the clock, and contains no `cfg` attributes.

| Module                                         | Contents                                                                                                                                                           | Proposal       |
|------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------|
| `time`                                         | `RecordedInstant`, `ClockReading`, `local_date()` (the single local-date rule) | §8 l.638–641   |
| `detection::snapshot`                          | `Snapshot`, `Adapter`, `SuffixCandidate`, `SuffixSource`, `OsText`, `Inspection`, `InspectionFailure`, `InspectionStep`, `Win32ErrorCode` | §2.4           |
| `detection::profile`                           | `DetectionProfile`, `OfficePattern`, `PatternList`, `AdmissionPolicy`, `AdmittedSources`, `AdapterExclusion` | §2.4           |
| `detection::classify`                          | `classify(&Snapshot, &DetectionProfile) -> Classification`: a trace per adapter and candidate, and `matched: Option<Provenance>`; `verdict()` is derived from `matched` | §6.2, SC-2     |
| `detection::rules::{mod, v1}`                  | `MatchingRulesVersion`, `CURRENT`, dispatch by version; each `vN` owns its pattern grammar, suffix normalization, comparison, and admission semantics, including its treatment of ill-formed `OsText` | §6.4, R-4      |
| `observation`                                  | `ObservationNumber`, `Evidence`, `Provenance`, `NewObservation`, `ObservationHeader` | §2.4           |
| `attendance::qualification`                    | `DayCounts`, `DailyQualification`, `qualify()`                                                                                                                     | §2.5, §7.1     |
| `attendance::effective`                        | `AttendanceStatus`, `effective_attendance()`                                                                                                                       | l.283–289, SC-3 |
| `attendance::quarter`                          | `Quarter`, `Quarter::containing()`, `days_left()`                                                                                                                  | §5.2, §7.3     |
| `attendance::regression`                       | `timestamp_regressions()` over headers in ingestion order                                                                                                          | §7.4           |
| `calendar`                                     | `ManualCorrection`, `CorrectionReason`, `DateRange` (rejects inverted ranges), `CorrectionBounds`; holidays are a `BTreeSet<civil::Date>` | §5.3           |
| `paths`                                        | `DirectorySetting`, `HostPaths { working_dir, profile_dir: Option<_> }`, `ResolvedDirectory`, `DirectoryError`                                                     | §11.2 rule 4   |
| `config`                                       | `Configuration`, `ReportingPolicy`, `QuarterlyQuota`, `DailyThreshold`, `DetectionSettings`, `ResolvedLocations`; `parse_and_validate(text, &HostPaths) -> Result<Configuration, ConfigError>` | §11            |
| `config::document` (private)                   | Deserialization mirror with `deny_unknown_fields`                                                                                                                  | §11.2 rule 3   |
| `report`                                       | `RecordView` (headers, corrections, and holidays from persistence; no snapshots); `SampleReport`, `DiagnoseReport`, `QuarterSummary`, `DailyHistory`, `CorrectionList`, `HolidayList`, `BackupReport`; `assemble_*()` | §5, §12.1 |
| `backup`                                       | `BackupSequenceNumber` (`next_after` refuses overflow), `artifact_file_name(seq, &RecordedInstant)` | §8 l.647–648   |

**Record types.** The types that carry the proposal's record invariants, as a sketch. Every field is private and every
constructor is fallible; the comments state what each constructor checks.

```rust
// time
pub struct RecordedInstant { timestamp: jiff::Timestamp, offset: jiff::tz::Offset } // stored; local date in 0000-01-01..=9999-12-31
pub struct ClockReading { instant: RecordedInstant, tz_name: Option<TimeZoneName> } // read by the shell; tz_name is never stored

// detection::snapshot
pub struct OsText(Box<[u16]>);               // lossless: may be empty or ill-formed UTF-16
pub struct Adapter { name: OsText, kind: OsText, candidates: Vec<SuffixCandidate>, ipv4: Vec<Ipv4Addr> }
pub struct SuffixCandidate { value: OsText, source: SuffixSource }
pub struct InspectionFailure { step: InspectionStep, os_error: Option<Win32ErrorCode> }
pub struct InspectionStep(String);           // 1–64 bytes of [a-z0-9_.-]; never renamed once emitted
pub struct Win32ErrorCode(NonZeroU32);       // 0 is NO_ERROR, so it is not a failure cause

// detection::profile; profile identity is equality of full content
pub struct DetectionProfile { rules: MatchingRulesVersion, patterns: PatternList, admission: AdmissionPolicy }
pub struct OfficePattern(String);            // the text exactly as supplied; rules::vN computes the normalized form
pub struct PatternList(Vec<OfficePattern>);  // nonempty
pub enum AdmittedSources { PrimaryOnly, SearchOnly, Both }
pub enum AdapterExclusion { Name(String), Kind(String) }

// observation
pub struct ObservationNumber(NonZeroU64);
pub struct Provenance { adapter: u32, candidate: u32, pattern: u32 } // 0-based positions; values are looked up, never copied
pub enum Evidence { Completed { snapshot: Snapshot, matched: Option<Provenance> }, Failed(InspectionFailure) }
pub struct NewObservation { at: RecordedInstant, profile: DetectionProfile, evidence: Evidence } // positions range-checked
pub struct ObservationHeader { number: ObservationNumber, at: RecordedInstant, local_date: civil::Date, office: bool }
                                             // decoding rechecks local_date against at

// calendar and config
pub struct ManualCorrection { status: AttendanceStatus, reason: Option<CorrectionReason> }
pub struct CorrectionReason(String);         // nonempty
pub struct QuarterlyQuota(u8);               // 0..=92
pub struct DailyThreshold(NonZeroU32);
```

The verdict is office exactly when `Evidence::Completed` has `matched: Some(_)`; no type stores it separately.
`rust-data-modeler` compiled the load-bearing parts of this sketch in a scratch crate; [store-design §3](store-design.md#3-logical-record-model)
states the invariants these types carry and which of them the database also enforces.

**Enforcement.**

- `#![forbid(unsafe_code)]`.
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
  `Path::is_absolute`, so its behavior does not depend on the build target.

### 3.2 `rollcall-inspection`

| Module      | Contents                                                                                                                                         | Compiled on    |
|-------------|--------------------------------------------------------------------------------------------------------------------------------------------------|----------------|
| `lib`       | `#[cfg(windows)] pub fn inspect() -> rollcall_core::detection::Inspection`; a partial read becomes an `InspectionFailure` (l.203–204)             | Windows        |
| `raw`       | `pub(crate) RawReport`, `RawAdapter` (operational status, names as `Vec<u16>`, interface search list, enumeration suffixes, IPv4), `ReadError` | every host     |
| `translate` | `pub(crate) fn translate(RawReport) -> Snapshot`: active filter, space split, source assignment, order preserved, empties and repeats retained | every host     |
| `reader`    | `GetAdaptersAddresses`, `GetInterfaceDnsSettings`, `FreeInterfaceDnsSettings` → `RawReport` or `ReadError`                                        | `cfg(windows)` |

- `[lints]`: `unsafe_code = "deny"` (so that `reader` can carry a module-level `allow`),
  `unsafe_op_in_unsafe_fn = "deny"`, `clippy::undocumented_unsafe_blocks = "deny"`,
  `clippy::multiple_unsafe_ops_per_block = "deny"`, matching the lints of branch `ci/windows-platform-probe`.
- `windows-sys` is declared only under `[target.'cfg(windows)'.dependencies]`.

### 3.3 `rollcall-persistence`

[`store-design.md`](store-design.md) specifies the store this crate owns: the record model, DDL, open sequence,
connection settings, transactions, backup mechanism, and queries.

- `#![forbid(unsafe_code)]`; `rusqlite = "=0.44.0"` with `bundled`, and `libsqlite3-sys = "=0.41.0"` (SQLite 3.55.0),
  pinned so that the engine behavior of [Section 13.3](technical-proposal.md#133-storage-facts) holds for the copy that
  runs ([Section 12.4](technical-proposal.md#124-technology-choices)). The persistence crate is synchronous: it uses no
  async runtime and spawns no thread ([store-design §2](store-design.md#2-persistence-client)).
  No `rusqlite` type appears in a public signature.
- Public surface: `Store` (private `Connection`; `Send`, not `Sync`), `StoreError`, `BackupError`, `BackupArtifact`,
  `Removal { Removed, Absent }`.
- Every transactional method of `Store` takes `&mut self` and uses `transaction_with_behavior`, never
  `unchecked_transaction`. Every write is `BEGIN IMMEDIATE`; every read is one `BEGIN DEFERRED` transaction.

| Module                   | Contents                                                                                                                         |
|--------------------------|----------------------------------------------------------------------------------------------------------------------------------|
| `store`                  | `Store::open(&ResolvedDirectory)`, `Store::close(self) -> Result<(), StoreError>`; on a failed close, `close` handles the connection that rusqlite returns and reports the failure |
| `open` (private)         | Directory and file creation; the pre-open header check with `std::fs`; the identity and `sqlite_schema` comparison; creation; the switch into live mode; connection settings; the invocation deadline (§9.1, §9.5, §9.6; [store-design §5–7](store-design.md#5-opening-the-store)) |
| `schema` (private)       | The identity constants (`application_id` `0x524F4C4C`, `user_version` 1), the file name `rollcall.sqlite3`, and the DDL of [store-design §4](store-design.md#4-physical-schema) as text constants, used both to create and to compare |
| `codec` (private)        | The canonical snapshot encoding (format 1) and the profile `content_key`; decoding goes only through core constructors and is aware of the matching-rules version |
| `observations`           | `append_observation(&NewObservation) -> (ObservationNumber, DayCounts)` in one write transaction: profile insert-or-find, run-length snapshot reuse, insert, then the date's headers, counted by the core |
| `calendar`               | `set_correction`, `remove_correction -> Removal`, `list_corrections(CorrectionBounds)`, `add_holiday`, `remove_holiday -> Removal`, `list_holidays` |
| `view`                   | `record_view(DateRange) -> RecordView` in one read transaction (§9.2 item 3); row queries only, each header decoded and its `local_date` rechecked |
| `backup`                 | `backup(&ResolvedDirectory, &RecordedInstant) -> Result<BackupArtifact, BackupError>`: reserve under `synchronous = FULL`, name via core, create exclusively with a share mode that forbids deletion and renaming, `VACUUM INTO`, confirm identity through the held handle, `integrity_check`, clean up, release (§9.4; [store-design §9](store-design.md#9-backup)) |

There is no trait over `Store`. Section 12.3 item 5 makes only the clock and the network replaceable; tests use a store
in a temporary directory.

### 3.4 `rollcall` (invocation shell)

| Module                                         | Contents                                                                                                                             |
|------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------|
| `main.rs`                                      | Composition root: `SystemClock`, `SystemNetwork`, `HostEnvironment::read()`, `run()`, mapping to `ExitCode`; on non-Windows targets, an unsupported-platform failure before stage 1 |
| `lib.rs`                                       | `pub fn run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource) -> Outcome`                                                  |
| `cli`                                          | clap derive `Cli` and `Command` (11 subcommands) → `OperationRequest`                                                                |
| `sources`                                      | `trait Clock`, `trait NetworkSource`; `SystemClock` (`Timestamp::now` with `TimeZone::try_system`); `#[cfg(windows)] SystemNetwork` |
| `environment`                                  | `HostEnvironment { working_dir, profile_dir: Option<_> }`; reads `USERPROFILE` (A-5)                                                 |
| `invocation`                                   | Stage ordering of [Section 10.2](technical-proposal.md#102-order-of-work)                                                           |
| `ops::{evidence, reports, calendar, protection}` | One module per operation group of [Section 5](technical-proposal.md#5-operations)                                                 |
| `present`, `error`                             | Presentation of results and failures; `InvocationError`, `ClockError`                                                                |
| `tests/`                                       | Every operation, with a fixed clock, a fake network, and a temporary store, on any host                                              |

`#![forbid(unsafe_code)]`. A root `clippy.toml` bans `jiff::ZonedDateTime::now` and `jiff::tz::TimeZone::system`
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

| Crate       | Types                                                                                                                                                                                                      | Conversion                                                   |
|-------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------|
| core        | Per module: `ConfigError { violations: Vec<SettingViolation> }`, `ValueError`, `DirectoryError`, `InputError`, `UnknownRulesVersion`                                                                       | No umbrella type                                             |
| inspection  | None public; the internal `ReadError` becomes the core value `InspectionFailure`                                                                                                                           | —                                                            |
| persistence | `StoreError { Open, NotARollcallStore, IncompatibleStructure, LiveModeBusy, Contention, InvalidStoredValue { record, field, cause }, Engine(_), Io }`; `BackupError { ReservationNotConfirmed, DestinationExists { path, seq }, CopyFailed { path, seq, cause }, CopyAndRemovalFailed { path, seq, copy, removal }, ArtifactUnconfirmed { path, seq }, Release }`; `CopyFailed` includes a failed `integrity_check` of the artifact, and `ArtifactUnconfirmed` leaves the file in place ([store-design §9.2](store-design.md#92-failure-cleanup)) | `From` core errors                                           |
| shell       | `ClockError::UnresolvableTimezone`; `InvocationError`, one variant per source, plus `ConfigDocument { path, io }` and `InspectionFailed { observation: Option<ObservationNumber>, failure }`               | `From` every source error **except** `InspectionFailure`     |

`thiserror` is used in the three library crates. No type-erased error crosses a crate boundary. No error enum is
`#[non_exhaustive]`, because every crate has `publish = false` and exhaustive matches in the shell force every new
failure to be presented.

| [Section 14](technical-proposal.md#14-failure-handling-principles) principle | Mechanism                                                                                                                         |
|----------------------------|-----------------------------------------------------------------------------------------------------------------------------------|
| 1. No effect before validation | `Store::open` takes a `ResolvedDirectory`, which only a validated `Configuration` provides                                      |
| 2. No partial results      | Operations return `Result<Report, InvocationError>`; `BackupArtifact` is built only after `close()` succeeds                      |
| 3. Inspection failure is evidence | No `From<InspectionFailure> for InvocationError`; the failure variant carries the observation number, so `?` cannot report it before it is stored |
| 4. Refusal over repair     | Decoding goes only through core constructors; core value types do not implement `Default`                                        |
| 5. Defects interrupt       | No `catch_unwind`, no "internal error" variant; invariant breaches panic                                                         |
| 6. Failures are specific   | Every variant carries its resource: path, setting, observation number, or step with operating-system code                         |

---

## 6. Containment of Windows-specific code

| Crate       | Windows-specific content                              | Gating                                       | Testable on any host                       |
|-------------|-------------------------------------------------------|----------------------------------------------|--------------------------------------------|
| core        | None                                                  | `forbid(unsafe_code)`, no `cfg`, `disallowed-methods` | All                                  |
| inspection  | `reader`                                              | `cfg(windows)` module and target dependency   | `raw`, `translate`                         |
| persistence | Share mode of the backup destination ([store-design §9](store-design.md#9-backup)) | `cfg(windows)` around `OpenOptionsExt::share_mode` only | All except the facts of assumption A-7 |
| shell       | `SystemNetwork`, `USERPROFILE`, system time-zone read | `cfg(windows)` in `sources` and `main`        | All of `run()` through the fakes           |

---

## 7. Invocation flow

| Stage ([Section 10.2](technical-proposal.md#102-order-of-work))       | Owner                                                                                      | Operations                                 |
|-----------------------------------------------------|--------------------------------------------------------------------------------------------|--------------------------------------------|
| 1a. Read the configuration document                 | `rollcall::invocation`                                                                     | all                                        |
| 1b. Read the working and profile directories        | `rollcall::environment`                                                                    | all                                        |
| 1c. Parse, validate, resolve every directory        | `rollcall_core::config`, `rollcall_core::paths`                                            | all                                        |
| 1d. Validate operation inputs                       | `rollcall::cli` → `rollcall_core::calendar`, `rollcall_core::paths`                        | per operation                              |
| 2. Capture the instant                              | `rollcall::sources::Clock`; `rollcall_core::time::local_date`                              | sample, diagnose, quarter summary, backup  |
| 3. Inspect, then classify                           | `NetworkSource` → `rollcall_inspection::inspect` → `rollcall_core::detection::classify`    | sample, diagnose                           |
| 4. Open the store                                   | `rollcall_persistence::Store::open`                                                        | all except diagnose                        |
| 5. Perform the operation                            | `rollcall::ops::*` → `Store` methods and `rollcall_core::report::assemble_*`               | —                                          |
| 6. Release resources, deliver the result            | `Store::close`, `rollcall::present`, `main` → `ExitCode`                                   | all                                        |

Classification completes before the store opens, so a sample never holds the store open while waiting on the operating
system. In stage 5 of a sample, `append_observation` returns the observation number and the day's counts from one
transaction; on an inspection failure the shell then returns `InspectionFailed { observation: Some(n), .. }`.

---

## 8. Objections to the proposal's architecture

| # | Flaw                                                                                                                                                                         | Basis                                                                                                                                                   | Premise                                                                                     | Consequence                                                                                                                                 | Reversibility                               |
|---|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------|
| 1 | The declared time library substitutes a UTC-like zone instead of failing: `TimeZone::system()` falls back to `Etc/Unknown`, and `ZonedDateTime::now()` uses it.               | Verified: `jiff-1.1.1/src/tz/timezone.rs:334` and the fallback that follows; `try_system()` at l.402. `jiff = "1.0.1"` resolves to 1.1.1. Proposal l.382–383, l.642–643. | Any code path calls the API without the `try_` prefix.                                        | UTC offsets are stored permanently in append-only evidence, violating principle 5.                                                          | Costly to reverse (append-only records)     |
| 2 | Backup identity confirmation (l.696–697) conflicts with the restriction of `unsafe` code to the inspection component (l.843).                                                 | Verified by compile check: `std::os::windows::fs::MetadataExt::file_index` is unstable on 1.100.0 (E0658, feature `windows_by_handle`, rust-lang/rust#63010). | No third-party crate is accepted and no stable standard-library API is available.            | Persistence either contains `unsafe` code or skips the check on the only supported platform. SQLite reopens the destination by path, so a time-of-check gap remains (inferred). | Reversible                                  |
| 3 | Directory resolution is placed in the core (l.841), but `std::path` semantics depend on the build target; rule 4 (l.825–826) does not classify root-relative (`\dir`), drive-relative (`C:dir`), or UNC paths. | Inferred from the `std::path` documentation; l.397, l.386.                                                                                              | At least one development computer is not Windows, as SC-6's "every development computer" implies. | Core tests diverge by host, or ambiguous path forms are guessed, violating principle 5.                                                     | Reversible                                  |
| 4 | The step identifier of a stored inspection failure (l.202–203) is not stated to be opaque.                                                                                   | Inferred; l.930.                                                                                                                                        | The step is represented as a core or persistence enum.                                      | A reader change touches three crates, contradicting assumption A-4's statement that no other component changes.                            | Costly to reverse once observations are stored |
| 5 | The single local-date rule (l.640) has no stated path into persistence's selection of records by date.                                                                       | Inferred; l.668–669, l.1046.                                                                                                                            | Persistence derives the local date in SQL.                                                  | Two definitions of the local date; a divergence attributes observations to the wrong dates in every report.                                | Costly to reverse if a derived column is stored |
| 6 | The dependency rules (l.863–866) and component restrictions (l.842–843) are enforced only by review.                                                                         | Verified: Cargo allows any workspace member to declare any dependency.                                                                                  | No continuous-integration check exists.                                                     | A dependency on `rusqlite` outside persistence, or an edge between persistence and inspection, can merge.                                  | Reversible                                  |
| 7 | Neither continuous-integration configuration covers both clauses of SC-6: `main` runs Linux only, and `origin/ci/windows-matrix` runs Windows only.                          | Verified: `.github/workflows/ci.yml:20–21` (`runs-on: ubuntu-latest`); branch listing.                                                                   | Same as objection 3.                                                                        | Either the Windows reader or the host independence of the core goes untested.                                                              | Reversible                                  |
| 8 | `TimeZone::try_system()` consults the `TZ` environment variable before the Windows timezone setting, so the offset depends on the process environment as well as the host's timezone rules (l.159–160). | Verified: `jiff-1.1.1/src/tz/system/mod.rs:184–195`. | A scheduled task's environment and a terminal's environment differ in `TZ`. | Samples from one host are assigned to different local dates, permanently. | Costly to reverse (append-only records) |

**Status after review (2026-12-11).**

| # | Status   | Ground                                                                                                                                                                                       |
|---|----------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 1 | Stands, widened by objection 8 | `rust-data-modeler` verified the fallback in `timezone.rs`; `try_system()` also succeeds on a `TZ` value, which is not a host setting                                     |
| 2 | Withdrawn | Its premise, that no stable standard-library mechanism exists, is contradicted: the safe, stable `OpenOptionsExt::share_mode` pins the path for the whole copy (executed: rename and delete failed with OS error 32; [store-design §9](store-design.md#9-backup)) |
| 3 | Stands   | No new fact                                                                                                                                                                                  |
| 4 | Stands, narrowed | The cost that matters is stored data: a closed enum makes every observation holding a retired step undecodable. D5 resolves it                                                       |
| 5 | Narrowed | A stored local date is safe when only the core computes it and every read rechecks it; the defect remains only if SQL derives it. D8 resolves it. Consequence becomes "Costly to reverse if derived outside the core" |
| 6 | Stands   | S3 adds the dependency-edge check, which also rejects `tokio`, `async-std`, `smol`, `rayon`, and `sqlx` ([store-design §2](store-design.md#2-persistence-client))                           |
| 7 | Stands   | No new fact                                                                                                                                                                                  |
| 8 | Open     | D16                                                                                                                                                                                          |

---

## 9. Open decisions

| ID  | Decision                                                                                 | Proposal        | Recommended default                                                                                   |
|-----|------------------------------------------------------------------------------------------|-----------------|-------------------------------------------------------------------------------------------------------|
| O1  | Operating systems of the development computers                                           | SC-6 l.397      | One Linux test job in addition to the three Windows jobs                                              |
| O2  | Third-party crate for file identity, or omission of the check                            | l.696–697, l.843 | **Resolved:** neither. Hold the created file open with `FILE_SHARE_READ \| FILE_SHARE_WRITE` (safe `std::os::windows::fs::OpenOptionsExt::share_mode`) for the whole copy, and check its header through that handle ([store-design §9](store-design.md#9-backup)) |
| D1  | Component that reads the timezone rules                                                  | l.638–643, l.844 | The shell's `SystemClock`, as part of reading the clock                                              |
| D2  | Component that parses the configuration text, and its format                             | l.844, l.1050   | The core parses; format undecided                                                                     |
| D3  | Report every configuration violation or only the first                                   | l.820           | Every violation                                                                                       |
| D4  | Encoding of the matching-rules version                                                   | l.237–238       | **Resolved:** positive `u32` mapped to `enum MatchingRulesVersion` through `TryFrom<u32>`, no wildcard; never reused; an unknown value is an invalid stored value. A new version needs no store structure change ([store-design §13](store-design.md#13-evolution)) |
| D5  | Representation of inspection step identifiers                                            | l.202–203       | **Resolved:** opaque text owned by the inspection crate, validated by core newtype `InspectionStep`: 1–64 bytes of `[a-z0-9_.-]` (bounds arbitrary; they give decoding a rule to check). A step once emitted is never renamed; the grammar is only ever widened |
| D6  | Root-relative, drive-relative, and UNC directory settings; profile-reference syntax       | l.825–826       | Reject root-relative and drive-relative settings; syntax undecided                                    |
| D7  | Operating-system text that is not valid UTF-16                                           | l.188           | **Resolved:** `OsText(Box<[u16]>)`, stored as UTF-16LE code units; never substitute U+FFFD. Matching-rules v1 must state that ill-formed text is malformed (D19) |
| D8  | Local date stored, or derived at read                                                    | l.640, l.1046   | **Resolved:** stored as ISO-8601 text; computed only by `rollcall_core::time::local_date`; rechecked on every read, including reports; never derived in SQL |
| D9  | Result of a sample whose inspection failed                                               | l.441, l.569–572 | The failure and its observation number. `append_observation` returns the counts in either case; whether the result shows them is a result-format decision |
| D10 | Behavior of the binary on hosts other than Windows                                       | N-7 l.372, SC-6 l.397 | Libraries compile everywhere; `main` exits with an unsupported-platform failure                  |
| D11 | Store file name within the store directory                                               | l.656–660       | **Resolved:** the persistence constant `rollcall.sqlite3`                                            |
| D12 | Bounded waiting time for store access                                                    | l.1051          | **Resolved:** an invocation deadline of 10,000 ms, a persistence constant; SQLite's busy timeout is per statement, so it is reset to the remaining time before each statement that can wait ([store-design §7.2](store-design.md#72-bounded-wait-d12)) |
| D13 | Creation of a missing backup destination directory                                       | l.472, l.659    | Refuse; Section 9.1 creates only the store directory                                                  |
| D14 | Application of rule 4 to a per-invocation backup destination                             | l.816, l.825    | Yes, through `rollcall_core::paths`                                                                   |
| D15 | Library selection                                                                        | l.890, l.1052   | Keep `clap`, `thiserror`, `jiff`; add `rusqlite = "=0.44.0"` (`bundled`), `libsqlite3-sys = "=0.41.0"`, and `windows-sys`. sqlx is rejected ([store-design §2](store-design.md#2-persistence-client)) |
| D16 | Treatment of the `TZ` environment variable (objection 8)                                 | l.159–160, l.642 | Undecided: refuse an invocation in which `TZ` is set, or record the timezone name with each observation (a proposal amendment, because l.252 excludes it) |
| D17 | Validity of an empty adapter-exclusion text                                              | l.228–230       | Reject: it would exclude every adapter whose name or kind is empty                                    |
| D18 | Empty manual-correction reason                                                           | l.280           | Normalize empty input to an absent reason                                                             |
| D19 | Matching-rules v1 treatment of ill-formed UTF-16 suffixes, and the definition of whitespace in patterns | l.219–222 | Ill-formed text is malformed and matches no pattern; whitespace definition undecided (Unicode `White_Space` or ASCII). Fix both before v1 stores observations (R-4) |

---

## 10. Scaffolding order

Each step leaves `cargo build --workspace --locked` and `cargo test --workspace --locked` passing.

| Step | Action                                                                                         | Property that holds afterward                               |
|------|------------------------------------------------------------------------------------------------|-------------------------------------------------------------|
| S1   | Convert to a virtual manifest; move the package to `crates/rollcall`                           | Binary name `rollcall` unchanged                            |
| S2   | Add the three library crates with the Section 12.2 edges, lints, and `clippy.toml`             | `cargo tree` equals the Section 12.2 graph                  |
| S3   | Continuous integration: Windows matrix, a Linux test job, and a dependency-edge check          | Forbidden edges fail the build                              |
| S4   | Core types and rules, with `todo!()` scaffolds                                                 | Core tests pass on Linux and Windows                        |
| S5   | Inspection: `raw` and `translate`, then `reader`                                               | Translation tests pass on every host                        |
| S6   | Persistence per [`store-design.md`](store-design.md); adding `rusqlite` changes `Cargo.lock` in a `build` commit | Store tests pass on every host                              |
| S7   | Shell operations with fake clock and network                                                   | All eleven operations exercised on any host                 |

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

---

## 12. Data-model review

`rust-data-modeler` reviewed this document on 2026-12-11. "CD" cites the pre-review lines of this document, at
`a432871`. Its findings, and what became of each:

| ID  | Flaw                                                                                                                                                                   | Basis                                                       | Consequence if unaddressed                                                                                                   | Reversibility                     | Disposition                                                                                                        |
|-----|------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|-----------------------------------|--------------------------------------------------------------------------------------------------------------------|
| F1  | `Classification` held the verdict and `Option<Provenance>` independently, so office without provenance, or non-office with it, was representable                       | Verified: CD:86; l.551–552                                  | An office verdict without provenance can be stored, violating SC-1                                                          | Costly to reverse                 | Applied: `matched: Option<Provenance>`, `verdict()` derived ([Section 3.1](#31-rollcall-core))                                                 |
| F2  | `NewObservation` and `ObservationHeader` had no contents; nothing encoded snapshot ⊕ failure, or failure ⇒ non-office                                                  | Verified: CD:88; l.202–206, l.245                           | (failed, office) representable                                                                                               | Costly to reverse                 | Applied: `Evidence` enum ([Section 3.1](#31-rollcall-core))                                                                                    |
| F3  | `Provenance` fields unspecified; copying the candidate value, source, and pattern text would duplicate dependent facts                                                 | Inferred: CD:86; l.247–249                                  | Copies can disagree with their originals                                                                                     | Costly to reverse                 | Applied: three positions only ([Section 3.1](#31-rollcall-core))                                                                               |
| F4  | Whether a pattern keeps the supplied text or a normalized form was unspecified                                                                                         | Verified: CD:87, CD:112; l.248                              | The supplied text is lost, so provenance cannot be reproduced                                                                | Irreversible for stored observations | Applied: `OfficePattern` keeps the supplied text only ([Section 3.1](#31-rollcall-core))                                                    |
| F5  | The core text type for adapter name, kind, and suffix was unspecified; the core has no `cfg`, so `OsStringExt` is unavailable                                          | Verified: CD:79, CD:121, CD:269; l.188                      | Rejection or U+FFFD substitution alters evidence                                                                             | Irreversible for altered observations | Applied: `OsText(Box<[u16]>)` ([Section 3.1](#31-rollcall-core), D7)                                                                        |
| F6  | `CapturedInstant` merged the clock reading with the stored evidence; the observation holds instant and offset only                                                     | Verified: CD:83; l.252, l.442                               | A stored field the proposal does not list, or a silent drop by the codec                                                     | Reversible                        | Applied: `RecordedInstant` and `ClockReading` ([Section 3.1](#31-rollcall-core))                                                               |
| F7  | `InspectionFailure` fields and error-code domain unspecified; Win32 codes are `u32`, and 0 means success                                                               | Verified: windows-sys 0.61.2 `IpHelper/mod.rs:79,118`        | A stored 0 accepted as a cause; a signed type misreads codes ≥ $2^{31}$                                                      | Costly to reverse                 | Applied: `Win32ErrorCode(NonZeroU32)` ([Section 3.1](#31-rollcall-core))                                                                       |
| F8  | Observation-number semantics unstated; a number can be reissued after power loss (l.681–683) or restore (l.739), yet numbers are reported                              | Inferred                                                    | A number quoted before a power loss can name another observation afterward                                                   | Reversible                        | Documented in [store-design §3.2](store-design.md#32-observation-number)                                          |
| F9  | Profile identity, the nonempty set of admitted sources, and empty exclusion text unspecified                                                                           | Verified: CD:85; l.226–230, l.811–812                       | Per-observation profile copies; an empty exclusion excludes every unnamed adapter                                            | Costly to reverse                 | Applied: identity by content, `AdmittedSources` ([Section 3.1](#31-rollcall-core)); profiles deduplicated in the store; empty exclusion is D17 |
| F10 | Types the proposal implies were missing: `OfficePattern`, `PatternList`, `AdmittedSources`, `QuarterlyQuota`, `DailyThreshold`, `TimeZoneName`, `InspectionStep`, `Win32ErrorCode`, `CorrectionReason`, `Evidence`, `RecordedInstant` | Verified: CD:81–98; l.808–812 | Invariants fall back to scattered primitive checks                                                                 | Reversible                        | Applied ([Section 3.1](#31-rollcall-core))                                                                                                     |
| F11 | `RecordView` contents unspecified; reports need headers only                                                                                                           | Inferred: l.441–449                                         | Up to 26,496 snapshots decoded per quarter for no use (derived: 92 × 288)                                                    | Reversible                        | Applied: headers, corrections, holidays ([Section 3.1](#31-rollcall-core))                                                                     |
| F12 | Matching rules v1 define neither ill-formed UTF-16 in a suffix nor which characters count as whitespace in a pattern                                                   | Inferred: l.219–222                                         | Two code paths classify one snapshot differently; a fix needs a new rules version                                            | Costly to reverse                 | Open: D19                                                                                                          |
| F13 | jiff consults `TZ` before the Windows setting                                                                                                                          | Verified: `jiff-1.1.1/src/tz/system/mod.rs:184–195`         | Samples from one host assigned to different local dates                                                                      | Costly to reverse                 | Open: objection 8, D16                                                                                             |
| F14 | `Holiday` is a type with no attribute besides its date                                                                                                                 | Verified: CD:93; l.274                                      | Ceremony with no invariant                                                                                                   | Reversible                        | Applied: `BTreeSet<civil::Date>` ([Section 3.1](#31-rollcall-core))                                                                            |
