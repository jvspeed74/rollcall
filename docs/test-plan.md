# Rollcall: Preliminary Test Plan

| ---        | ---                                                                                                                                              |
|------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Status** | Preliminary; properties reviewed by `rust-property-tester` on 2026-12-11 (Section 4.8); placement reviewed by `rust-architect` on 2026-12-11 (Section 10) |
| **Date**   | 2026-12-11                                                                                                                                       |
| **Basis**  | [`technical-proposal.md`](technical-proposal.md), [`codebase-design.md`](codebase-design.md), and [`store-design.md`](store-design.md) at `5fc3919` |
| **Scope**  | Test levels, traceability, per-crate tests, test doubles, continuous integration, and ordering against scaffolding steps S1–S7                  |

The technical proposal defers "the testing strategy" to detailed design
([§19](technical-proposal.md#19-deferred-to-detailed-design)). This document supplies it. It is written for the
implementer of scaffolding steps S4–S7 ([codebase-design §10](codebase-design.md#10-scaffolding-order)). It says which
tests to write, at which level, in which crate, on which hosts, and what each test proves. It restates the three design
documents only where a test needs the detail.

**References.** "§N" cites a section of the technical proposal. "codebase-design §N" and "store-design §N" cite those
documents. "Section N" cites a section of this document. S1–S7, O1, and D1–D19 come from codebase-design. I1–I19 and
O-1 to O-5 come from store-design. SC-n, A-n, R-n, and Q-n come from the proposal. T-n, PT-n, and AR-n are this
document's objections (Section 11; PT-n were raised by `rust-property-tester`, AR-n by `rust-architect`), P-n its
properties and S-n their strategies (Section 4.8), and F-n its fuzz targets (Sections 4.8.5 and 8.8).

**Evidence.** Factual claims carry the store-design labels **executed**, **measured**, **source**, and **inferred**,
defined in Section 13. No Rollcall domain code exists at the basis. Every statement about the run time of the planned
suite is therefore an estimate or an inference, never a measurement.

---

## 1. Summary

- **Starting point.** The workspace contains 0 tests. `cargo test --workspace --locked` passes with 0 tests run
  (executed, 3 runs). Branch protection on `main` requires three Windows checks that only the unmerged
  `ci/windows-matrix` branch defines. `main`'s own workflow runs one Linux job, which no rule requires (T-1).
- **Levels.** The plan uses eight test levels (Section 3). Every rule that reaches a conclusion is tested at unit level
  in `rollcall-core` on every host. The store is tested against real SQLite in a temporary directory, with no double.
  The eleven operations are tested end to end through `rollcall::run()` with a fixed clock and a fake network, on every
  host. Windows-only tests cover four things: the network reader, the system clock, network, and environment sources,
  share-mode pinning of the backup destination, and the composition root.
- **Traceability.** Section 4 maps each of the following to named tests: SC-1 to SC-6, I1 to I19, the five record
  guarantees of §9.2, the backup guarantees of §9.4, the six failure principles of §14, and the eleven operations of
  §5. Five items are exhaustive tables rather than properties: SC-3's 27 combinations, §5.5's resource-access matrix,
  daily qualification over counts up to 16, the 40,000 quarters of 0000–9999, and the ISO text of all 3,652,425 dates
  of I19's range (Section 4.8.4).
- **Runner.** `cargo test`, the command that `AGENTS.md`, the pre-commit hook, and CI already use. A vacuity guard
  makes a CI test step fail when a test binary the plan expects to hold tests lists none (Section 8.5).
- **CI.** Four required jobs:
  - Windows ARM64, native;
  - Windows x64, emulated on ARM64;
  - Windows Server 2025 x64, native;
  - Linux x64 (O1).

  The dependency-edge check runs as an ordinary test from S2. Coverage is reported with no threshold. Mutation
  testing gates zero missed mutants in the *decision modules* (defined in Section 8.7) and covers only changed code.
  Four fuzz targets run daily (three before D2), and the scheduled job `properties-deep` runs every property at 16
  times its pull-request case count (Section 4.8.3).
- **Seams added for tests.** Section 10.5 adds two `pub(crate)` seams the designs lacked, both on the production path:
  - fault injection into backup steps, without which the "remove that file and no other" branches cannot be reached
    (T-3);
  - an override of the 10,000 ms invocation deadline, without which each contention test costs at least 10 s (T-4).

  Section 10.6 adds a `cfg(fuzzing)` entry point to the codec for F-1 and F-2 (T-13).
- **Blocked tests.** These tests cannot be written until a decision is made:
  - configuration-text tests, blocked on the configuration format (D2);
  - profile-reference and ambiguous-path tests, blocked on D6;
  - `TZ` handling tests, blocked on D16;
  - pattern-whitespace tests, blocked on D19;
  - translation of empty or doubled separators in a search list, blocked on T-6;
  - U+0000 at the start of a correction reason or a pattern, blocked on question 18 (PT-8).

---

## 2. Repository state at the basis

| Item                       | State                                                                                                                                                                                         | Basis                                                       |
|----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------|
| Workspace                  | One package, `rollcall`, at the root; `src/main.rs` prints `Hello, world!`. No `crates/`, `tests/`, `examples/`, `benches/`, or `fuzz/` directory                                             | executed: `git ls-tree -r 5fc3919`                          |
| Tests                      | 0 tests in 1 test binary (the unit-test binary of `src/main.rs`); 0 doc tests, because there is no library target                                                                             | executed: `cargo test --workspace --locked -- --list`       |
| Suite duration             | 117–125 ms wall clock per run, 3 warm runs, every run `ok`; no outcome differed between runs                                                                                                  | measured                                                    |
| Toolchain                  | `rust-toolchain.toml`: channel `1.100.0`, profile `minimal`, components `clippy` and `rustfmt`. No `rust-version` in any manifest                                                             | source                                                      |
| Locked packages            | 22. `windows-sys` 0.61.2 is already present, transitively, through `clap` → `anstream` → `anstyle-query` and `anstyle-wincon`. `jiff` and `thiserror` are declared but not locked             | executed: `cargo tree --locked -i windows-sys --target x86_64-pc-windows-msvc` |
| Runner configuration       | No `.config/nextest.toml`; `RUST_TEST_THREADS` unset                                                                                                                                          | executed                                                    |
| Tools on the authoring host | Not installed: `cargo-nextest`, `cargo-llvm-cov`, `cargo-mutants`, `cargo-hack`, `cargo-fuzz`, the `llvm-tools` component. Toolchains: `1.100.0` (active), `1.99.1`, `stable`, `nightly`  | executed                                                    |
| CI at the basis            | `.github/workflows/ci.yml` has one job, `lint-build-test (x86_64-unknown-linux-gnu)`, on `ubuntu-latest`: fmt, clippy, rustdoc, build, and test, each with `--locked` except fmt. Actions are pinned to full SHAs; `permissions: contents: read`; superseded pull-request runs are cancelled; no path filters. 22 s on run 48841737393 | source (`ci.yml:20–48`); measured (`gh run view`)           |
| `origin/ci/windows-matrix` | `6672700`, pull request #6 open. Three Windows jobs (`windows-11-arm` native ARM64, `windows-11-arm` emulated x64, `windows-2025` native x64) and no Linux job. 43–58 s per job on run 45204228064 | source (that branch's `ci.yml:21–34`); measured             |
| `ci/windows-platform-probe` | `df4d8c5`, pull request #5 closed. A probe workflow whose `set-dns` step configured known suffixes on hosted runners and read them back                                                      | source                                                      |
| `probes/store-design`      | `c711286`. Subcommands `constraints`, `locks`, `backup`, `final`, and `pin`. The strict snapshot decoder is not implemented                                                                  | source (`probes/store-design/README.md`)                    |
| Required checks on `main`  | The three Windows contexts of `ci/windows-matrix`, with `strict: true`. The Linux context is not required. Pull request #4 (`docs/technical-proposal`) reports `BLOCKED`                     | executed: `gh api …/branches/main/protection`, `gh pr list` |
| Hook and agent commands    | `.githooks/pre-commit` runs fmt, clippy, doc, build, and test with `--locked`. `AGENTS.md` lists Build and Test without `--locked` (T-9), and runs scaffolded tests with `-- --ignored`   | source                                                      |

---

## 3. Test levels

**Defined term: host requirement.**

- **Criterion.** A test is **any host** when it compiles, runs, and expects the same result on
  `x86_64-unknown-linux-gnu` and on the three Windows targets of Section 8.1. A test is **Windows** when it is compiled
  only under `cfg(windows)` or depends on a Windows facility.
- **Scope.** Every test in this plan.
- **Rationale.** SC-6 requires the rules and translation to pass "on every development computer", and O1 recommends a
  Linux job. A test marked "any host" is therefore run on Linux as evidence of host independence.

| Level                          | Definition in this workspace                                                                                       | Sees                                                    | Crates                                    |
|--------------------------------|--------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------|-------------------------------------------|
| L1 Unit                        | `#[cfg(test)] mod tests` inside a module                                                                           | Private and `pub(crate)` items                          | all four                                  |
| L2 Crate integration           | One integration binary per crate, `crates/<crate>/tests/<name>/main.rs` (Section 10.2)                                                    | The public API only                                     | core, persistence, shell                  |
| L3 Doc test                    | An example in a `///` comment on a public item, run by `cargo test`                                               | The public API                                          | core, persistence, shell                  |
| L4 Shell end to end            | `rollcall::run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource)` with `FixedClock`, `FakeNetwork`, a real store in a temporary directory, and a constructed `HostEnvironment` | Every stage of [§10.2](technical-proposal.md#102-order-of-work) except the system sources | shell                                     |
| L5 Binary end to end           | The built `rollcall` executable (`env!("CARGO_BIN_EXE_rollcall")`), run as a child process                        | Exit status and the composition root in `main.rs`       | shell                                     |
| L6 Windows-only                | A test at L1, L2, or L5 under `#[cfg(windows)]`                                                                    | Real Windows facilities                                 | inspection, persistence, shell            |
| L7 Property                    | A test at L1 or L2 whose inputs are generated; designed by `rust-property-tester`                                 | As its host level                                       | core, inspection, persistence, shell      |
| L8 Fuzz                        | A `cargo fuzz` target outside `cargo test`; each minimized crash becomes an L1 regression test                    | The public API (F-3, F-4) or a `#[cfg(fuzzing)]` entry point (F-1, F-2; T-13) | core, persistence                         |

Two consequences of the crate design follow:

- `rollcall-inspection` has no L2 tests on non-Windows hosts. Its only public function, `inspect`, is `cfg(windows)`
  ([codebase-design §3.2](codebase-design.md#32-rollcall-inspection)), and `translate` is `pub(crate)`, so translation
  is tested at L1.
- `rollcall-persistence` keeps the codec, the deadline, and the backup steps private. Tests that need them are L1 tests
  inside the crate.

The command-line contract is out of scope here and belongs to `rust-cli-engineer`. It covers the text written to the
output streams and the exit-status values ([§19](technical-proposal.md#19-deferred-to-detailed-design)). L5 asserts
only that an invocation succeeded or failed, and the unsupported-platform failure of D10.

---

## 4. Traceability

**Kind:** **E** is example-based, **X** is an exhaustive table, **P** is property-based (L7), **F** is fuzz (L8).
**Host:** "any" or "Win", as defined in Section 3. Test names are proposals; Section 5 gives inputs for the
non-obvious ones.

### 4.1 Success criteria ([§3.4](technical-proposal.md#34-success-criteria))

| ID   | Test(s)                                                                                                                                                                                         | Level  | Crate        | Host | Kind  |
|------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|--------------|------|-------|
| SC-1 | `stored_observations_replay_to_recorded_provenance` (P-1), which appends a generated sequence, decodes each stored snapshot and profile through the codec, reclassifies, and compares; `snapshot_codec_round_trips` (P-2); `classification_is_first_admissible_match` (P-5) | L1     | core; persistence | any  | P     |
| SC-2 | `sample_and_diagnose_agree_on_verdict_and_provenance`, the same `FakeNetwork` snapshot fed to both operations, over the classification table of Section 5.1, and P-12 over generated snapshots and profiles (after D2)        | L4     | shell        | any  | E, P  |
| SC-3 | `effective_attendance_all_27_combinations`; `daily_history_reports_27_combinations` over 27 dates in one store                                                                                 | L1; L4 | core; shell  | any  | X     |
| SC-4 | `backup_artifact_passes_integrity_check_with_concurrent_writer`; `backup_artifact_is_standalone`                                                                                              | L1     | persistence  | any  | E     |
| SC-5 | `concurrent_backups_receive_distinct_numbers`; `failed_backup_consumes_its_number`; `restore_rewinds_backup_sequence` (documents the §9.5 exception)                                         | L1, L2 | persistence  | any  | E     |
| SC-6 | Not a test: the job matrix of Section 8.1. Each job's name states native or emulated execution, as §13 requires                                                                              | CI     | —            | —    | —     |

### 4.2 Store invariants ([store-design §3.3](store-design.md#33-invariants-and-their-enforcement))

Each **D** test runs the violating statement through a raw `rusqlite` connection opened by the test inside
`rollcall-persistence`, which is the only crate allowed to use `rusqlite` (Section 8.3). Each **T** test calls the core
constructor or the decoder.

| ID  | T or R test(s)                                                                                          | D test(s)                                                                                                     | Crate             | Host | Kind |
|-----|---------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------|-------------------|------|------|
| I1  | `observation_number_rejects_zero`                                                                       | `ddl_rejects_observation_number_zero`, `ddl_rejects_duplicate_observation_number`                             | core; persistence | any  | E    |
| I2  | `append_assigns_strictly_increasing_numbers`; P-11, in which each append's number exceeds every earlier number                                                            | `trigger_rejects_observation_number_not_above_max`                                                            | persistence       | any  | E, P |
| I3  | —                                                                                                       | `triggers_reject_update_delete_and_replace`, over 5 tables × {`UPDATE`, `DELETE`, `INSERT OR REPLACE`}; `open_detects_dropped_trigger` (`IncompatibleStructure`) | persistence       | any  | X    |
| I4  | `recorded_instant_rejects_offset_outside_93599`                                                         | `ddl_rejects_offset_93600`                                                                                    | core; persistence | any  | E    |
| I5  | `recorded_instant_accepts_jiff_range_bounds`                                                            | `ddl_rejects_captured_second_outside_range`                                                                   | core; persistence | any  | E    |
| I6  | `local_date_agrees_with_reference` (P-4); `record_view_rejects_disagreeing_local_date`                  | — (T only, by design)                                                                                         | core; persistence | any  | P, E |
| I7  | `evidence_is_snapshot_xor_failure` (by type)                                                            | `ddl_rejects_snapshot_and_failure_together`, `ddl_rejects_neither_snapshot_nor_failure`                       | persistence       | any  | E    |
| I8  | `snapshot_decode_rejects_*` (structural)                                                                | `trigger_rejects_gap_in_pattern_positions`, `trigger_rejects_gap_in_exclusion_positions`                      | persistence       | any  | E, F |
| I9  | `new_observation_rejects_partial_provenance`, `new_observation_rejects_provenance_on_failure`           | `ddl_rejects_partial_matched_positions`, `ddl_rejects_match_without_snapshot`                                 | core; persistence | any  | E    |
| I10 | `new_observation_rejects_provenance_outside_snapshot`; `decode_rejects_provenance_outside_snapshot`     | — (BLOB is opaque; O-4)                                                                                       | core; persistence | any  | E    |
| I11 | —                                                                                                       | `ddl_rejects_matched_pattern_outside_profile` (composite foreign key)                                         | persistence       | any  | E    |
| I12 | Same as SC-1                                                                                            | —                                                                                                             | core; persistence | any  | P    |
| I13 | `profile_decode_rejects_unknown_rules_version`, `profile_decode_rejects_unparseable_pattern`            | `trigger_rejects_observation_with_patternless_profile`; `ddl_and_core_agree_on_pattern_beginning_with_u0000` (pending question 18, PT-8)                                                        | persistence       | any  | E    |
| I14 | `inspection_step_grammar` (1 and 64 bytes accepted, 0 and 65 rejected, `A` rejected); `win32_error_code_rejects_zero` | `ddl_rejects_failure_step_grammar`, `ddl_rejects_error_code_zero`, `ddl_rejects_error_code_without_step`     | core; persistence | any  | E    |
| I15 | `correction_reason_rejects_empty`                                                                       | `ddl_rejects_empty_reason`; `ddl_and_core_agree_on_reason_beginning_with_u0000` (pending question 18, PT-8); `set_correction_twice_keeps_one_row`                                              | core; persistence | any  | E    |
| I16 | `add_holiday_twice_keeps_one_row`                                                                       | primary key, exercised by the same test                                                                       | persistence       | any  | E    |
| I17 | `next_after_none_is_1`, `next_after_refuses_overflow` at $2^{63}-1$                                     | `trigger_rejects_reservation_decrease`, `trigger_rejects_second_reservation_row`, `trigger_rejects_reservation_delete`, `strict_column_rejects_overflowed_reservation` | core; persistence | any  | E    |
| I18 | `open_refuses_foreign_header`, `open_refuses_short_file`, `open_refuses_foreign_application_id`, `open_refuses_*` (Section 5.3); `schema_text_matches_constants_after_create_and_vacuum_into` | —                                         | persistence       | any  | E, X |
| I19 | `date_rejects_outside_0000_9999`                                                                        | `ddl_rejects_invalid_dates`, over `2026-02-30`, `2026-1-01`, `2026-01-01T00`, and the integer `20260101`; accepts `2024-02-29`; `iso_date_text_round_trips_and_sorts` over all 3,652,425 dates (Section 4.8.4) | core; persistence | any  | X    |

### 4.3 Record guarantees ([§9.2](technical-proposal.md#92-record-guarantees))

| Item | Guarantee                | Test(s)                                                                                                                                                       | Level  | Crate             | Host | Kind |
|------|--------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|-------------------|------|------|
| 1    | Append-only evidence     | I3 tests; `repeated_identical_samples_store_distinct_observations`; `calendar_operations_leave_observations_unchanged`; P-11 (record view after every calendar transition) | L1, L4 | persistence; shell | any  | E, P |
| 2    | Atomic changes           | `failed_append_leaves_no_rows`: a trigger aborts the observation insert after the profile and snapshot inserts, and no row of the three remains. `killed_appender_leaves_whole_observations` (Section 5.3) | L1     | persistence       | any  | E    |
| 3    | Consistent reports       | `record_view_sees_one_snapshot` (deterministic; needs the seam of T-3); `record_view_invariant_under_concurrent_calendar_writer` (Section 5.3)                | L1     | persistence       | any  | E    |
| 4    | Validation on read       | `record_view_rejects_disagreeing_local_date`; `list_corrections_rejects_invalid_stored_reason` (raw insert with DEFENSIVE off); decoder rejections (I8, I13)  | L1     | persistence       | any  | E, F |
| 5    | No repair or migration   | Every `open_refuses_*` test asserts that the file's bytes are unchanged and that no `-wal` file was created                                                   | L1     | persistence       | any  | E    |

### 4.4 Backup guarantees ([§9.4](technical-proposal.md#94-backup-guarantees); [store-design §9](store-design.md#9-backup))

| Guarantee                                                       | Test(s)                                                                                                                       | Level | Crate       | Host | Kind |
|-----------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------|-------|-------------|------|------|
| Step 1: reservation confirmed durable                           | `reservation_runs_under_synchronous_full`, which checks the mechanism only; durability itself is out of scope (Section 7)     | L1    | persistence | any  | E    |
| Step 2: exclusive creation; existing file untouched; number consumed | `backup_refuses_existing_destination_and_leaves_it_untouched`: `DestinationExists { path, seq: 1 }`, bytes unchanged, next backup gets 2 | L2    | persistence | any  | E    |
| Step 2: the file copied into is the file created                | `destination_is_pinned_during_copy`: rename and delete fail with OS error 32 between create and copy (needs T-3)              | L1    | persistence | Win  | E    |
| Step 3: consistent copy, standalone                             | SC-4 tests; `backup_includes_every_commit_before_copy`                                                                        | L1    | persistence | any  | E    |
| Step 4: release, then report                                    | `artifact_is_released_before_success`: rename of the artifact succeeds immediately after `Ok`                                 | L2    | persistence | Win  | E    |
| Failure after create: remove that file and no other             | `failed_copy_removes_only_created_file` (T-3); `unconfirmed_identity_leaves_file_in_place` (T-3)                              | L1    | persistence | any  | E    |
| Removal also fails: both causes and the path                    | `failed_removal_reports_both_causes_and_path`: the test holds a second handle without `FILE_SHARE_DELETE` (T-3)              | L1    | persistence | Win  | E    |
| Number never reissued                                           | SC-5 tests                                                                                                                    | L1    | persistence | any  | E    |
| Engine's temporary file not removed                             | Not tested deterministically; covered by `killed_backup_leaves_files_and_consumes_number` (Section 5.3)                      | L1    | persistence | any  | E    |
| Missing destination directory refused (D13)                     | `backup_refuses_missing_destination_directory`: the directory is still absent afterward                                       | L2    | persistence | any  | E    |

### 4.5 Failure principles ([§14](technical-proposal.md#14-failure-handling-principles))

| # | Principle                  | Test(s)                                                                                                                                                                                       | Level  | Crate        | Host | Kind |
|---|----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|--------------|------|------|
| 1 | No effect before validation | `invalid_configuration_touches_nothing` and `invalid_input_touches_nothing`, each over all 11 operations; `unresolvable_timezone_touches_nothing`. Each asserts zero clock and network reads and an absent store directory | L4     | shell        | any  | X    |
| 2 | No partial results          | `failed_backup_returns_no_report`; `failed_record_view_returns_no_report`; `backup_artifact_built_only_after_close` (type-level: `BackupArtifact` has no public constructor) | L4, L1 | shell; persistence | any  | E    |
| 3 | Inspection failure is evidence | `sample_stores_failed_inspection_before_reporting`; `sample_reports_storage_failure_when_failed_inspection_cannot_be_stored`                                                             | L4     | shell        | any  | E    |
| 4 | Refusal over repair         | I18 tests; §9.2 item 4 tests; `unusable_store_location_is_reported` (the store directory path is an existing file)                                                                           | L1, L4 | persistence; shell | any  | E    |
| 5 | Defects interrupt           | No runtime test: proving that no handler exists would mean triggering a defect in production code on purpose. Static check: add `std::panic::catch_unwind` to `disallowed-methods` in every `clippy.toml`; the clippy gate enforces it | CI     | all          | any  | —    |
| 6 | Failures are specific       | Every failure test asserts the variant's resource fields (`path`, `seq`, setting name, `InspectionStep`, `Win32ErrorCode`, observation number), not only the variant                           | all    | all          | any  | E    |

### 4.6 Operations ([§5](technical-proposal.md#5-operations))

Every operation is also a row of `resource_access_matches_section_5_5` (Section 5.4).

| Operation         | Shell test(s) (L4, shell, any host, E)                                                                                     | Supporting tests                                              |
|-------------------|----------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------|
| Sample            | `sample_reports_verdict_date_counts_and_qualification`; `sample_counts_include_new_observation`; §14 items 1 and 3         | persistence `append_returns_number_and_day_counts`            |
| Diagnose          | `diagnose_reports_every_adapter_exclusion_admission_and_match`; `diagnose_never_opens_store`; `diagnose_reports_inspection_failure_without_storing` | core `classification_trace_*`                                  |
| Quarter summary   | `quarter_summary_counts_days_left_from_invocation_date`; `quarter_summary_counts_future_weekday_holiday_and_correction`     | core quarter tests (Section 5.1)                              |
| Daily history     | `daily_history_includes_dates_without_observations`; `daily_history_rejects_inverted_range_before_store`; `daily_history_lists_regression_numbers` | core `timestamp_regressions_*`                                |
| Set correction    | `set_correction_replaces_status_and_reason`; `set_correction_without_reason_clears_reason`                                 | persistence `set_correction_upserts`                          |
| Remove correction | `remove_correction_reports_absent`                                                                                         | persistence `remove_correction_returns_removal`               |
| List corrections  | `list_corrections_ascending_with_inclusive_bounds`; `list_corrections_rejects_inverted_bounds_before_store`                | core `correction_bounds_*`                                    |
| Add holiday       | `add_holiday_is_idempotent`                                                                                                | persistence `add_holiday_twice_keeps_one_row`                 |
| Remove holiday    | `remove_holiday_reports_absent`                                                                                            | persistence `remove_holiday_returns_removal`                  |
| List holidays     | `list_holidays_ascending_possibly_empty`                                                                                   | —                                                             |
| Backup            | `backup_reports_path_and_number`; `backup_uses_invocation_destination_override`; `backup_name_is_utc_independent_of_offset` | Section 4.4                                                   |

### 4.7 Other rules a test must pin

| Rule                                                                                        | Test(s)                                                                                                                            | Level | Crate       | Host | Kind |
|---------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------|-------|-------------|------|------|
| [§6.1](technical-proposal.md#61-from-the-host-to-suffix-candidates) translation              | Section 5.2; P-10                                                                                                                  | L1    | inspection  | any  | E, P |
| [§6.6](technical-proposal.md#66-detection-without-side-effects) one inspection per sample   | `sample_inspects_exactly_once`                                                                                                     | L4    | shell       | any  | E    |
| [§7.4](technical-proposal.md#74-timestamp-regressions) timestamp regressions                | `timestamp_regressions_*` (Section 5.1); P-8                                                                                       | L1    | core        | any  | E, P |
| [§8](technical-proposal.md#8-time-model) one captured instant; local date; UTC artifact names | `capture_called_at_most_once`; `artifact_file_name_*`; P-4; P-9; P-14 (persistence)                                              | L4; L1 | shell; core; persistence | any  | E, P |
| [§9.6](technical-proposal.md#96-concurrent-invocations) concurrency and bounded wait        | Section 5.3, "Concurrency and the bounded wait"                                                                                    | L1    | persistence | any  | E    |
| [§10.3](technical-proposal.md#103-interruption) interruption                                | `killed_appender_leaves_whole_observations`; `killed_backup_leaves_files_and_consumes_number`                                      | L1    | persistence | any  | E    |
| [§11.2](technical-proposal.md#112-rules) rules 1–4                                          | rule 1: §14 item 1 tests; rule 3: `unknown_setting_rejected`; rule 4: `paths_*` and `relative_store_directory_resolves_against_working_directory` | L1; L4 | core; shell | any  | E    |
| [§11.2](technical-proposal.md#112-rules) rule 5 and [§6.3](technical-proposal.md#63-fixed-verdicts) | `changed_detection_settings_do_not_reclassify_past_samples`; `changed_threshold_reassesses_past_dates`                     | L4    | shell       | any  | E    |

### 4.8 Properties and fuzz targets

`rust-property-tester` reviewed the preliminary candidates on 2026-12-11 against the three basis documents. This
section fixes, for each property, its predicate, source, oracle, strategy, case count, and the mutation that must make
it fail. Placement follows Section 10.

**Defined term: independent oracle.**

- **Criterion.** A property's oracle calls no function of the code under test except value constructors, accessors,
  and `Eq`. Where an oracle calls another project function, the property's row names that function, and a named
  example, exhaustive, or property test pins it.
- **Scope.** P-1 to P-15.
- **Rationale.** An oracle that calls the function under test passes every deterministic defect of that function.

**Defined term: seen to fail.**

- **Criterion.** Before a property merges, the mutation in its "Must fail under" cell is applied by hand, the property
  fails with a minimized counterexample, and the mutation is reverted. The pull-request body records the
  counterexample. Regression seeds written under the mutation are deleted with it.
- **Scope.** P-1 to P-15.
- **Rationale.** A property never seen to fail may be vacuous. The `mutants` job (Section 8.7) covers only the decision
  modules and only changed code.

**Defined term: region coverage.**

- **Criterion.** In a throwaway run of 1,024 generated values with a tally counter, each region listed for a strategy
  in Section 4.8.2 is reached by at least its stated fraction. The measured fractions are recorded in the pull request
  that adds the strategy.
- **Scope.** Strategies S-1 to S-8.
- **Rationale.** A region reached with probability $p = 0.05$ is missed by all 1,024 cases with probability
  $0.95^{1024} \approx 1.6 \times 10^{-23}$ (derived). The thresholds are arbitrary; lowering one admits a strategy
  that reaches its region in fewer cases.

#### 4.8.1 Properties

Source labels: **stated** (technical proposal), **documented** (store or codebase design), **inferred** (this review).

| ID   | Predicate | Kind | Source | Oracle | Must fail under | Crate, level |
|------|-----------|------|--------|--------|-----------------|--------------|
| P-1  | SC-1 replay over a sequence. For $n \in [1, 24]$ appends drawn from pools of 3 snapshots (S-1) and 2 profiles (S-2), with inspection failures at weight $1/10$, each `NewObservation` built from `classify` output: for every stored observation, the decoded snapshot and profile equal the appended ones, and `classify` of the decoded pair yields the stored positions. Snapshot rows equal the number of runs among snapshot-bearing appends; profile rows equal the number of distinct profiles | Round trip through the store; model for row counts | SC-1, I12 (stated); store-design §4.5 run-length criterion (documented) | The appended values; run and distinct counts computed in the test. `classify` is pinned by P-5 and P-13 | Newest snapshot row reused without comparing bytes; exclusions omitted from `content_key` | persistence, L1 |
| P-2  | $\mathrm{decode}(\mathrm{encode}(s)) = s$ for every $s$ from S-1, and $\mathrm{decode_{key}}(\mathrm{encode_{key}}(p)) = p$ for every $p$ from S-2. Encoder injectivity, on which run-length deduplication depends, follows | Round trip | store-design §4.4 (documented) | The input | `ostext` length written in bytes instead of code units; candidate source byte dropped | persistence, L1 |
| P-3  | Decoder strictness. For $s$ from S-1 and each mutation $m$ of the set $M$, $\mathrm{decode}(m(\mathrm{encode}(s)))$ is `Err`. $M$: truncation to every proper prefix; one appended byte; one varint widened to a non-minimal form; the format byte replaced by `0x00` or `0x02`; one source byte replaced by `0x00` or `0x03`; one count replaced by the minimal 5-byte varint `80 80 80 80 10` ($2^{32}$). For a code-unit byte flip, which can yield another valid encoding, $\mathrm{decode}(b') = t \Rightarrow \mathrm{encode}(t) = b'$ | Error behavior; canonicality | store-design §4.4 rejection list (documented) | The mutation class | Minimality check removed; trailing bytes ignored; 5-byte varint truncated to `u32` | persistence, L1 |
| P-4  | For $(t, o)$ from S-3: `RecordedInstant::new(t, o)` is `Ok` exactly when $c(\lfloor (t_s + o) / 86{,}400 \rfloor) \in$ 0000-01-01..=9999-12-31, and then `local_date()` equals that date. $t_s$ is the floor-convention second; $c$ is the days-to-civil algorithm (proleptic Gregorian) written in the test. Offsets beyond $\pm 93{,}599$ s are unrepresentable in `jiff::tz::Offset` and stay with the example of I4 | Model; error behavior | §2.3, §8 (stated); I5, I6, I19 (documented) | $c$ and `i128::div_euclid` in test code; jiff is not called | Second taken from `Timestamp::as_second()` (truncation toward zero); `/` in place of `div_euclid` | core, L1 |
| P-5  | For $(s, p)$ from S-1 and S-2: if `matched` is $(a, c, q)$, then adapter $a$ is not excluded, candidate $c$'s source is admitted, `v1::matches` holds for pattern $q$ and candidate $c$, and no admissible triple lexicographically before $(a, c, q)$ matches; if `matched` is `None`, no admissible triple matches. Metamorphic: appending adapters or patterns leaves `matched` unchanged; prepending an excluded adapter, or an adapter with no admitted matching candidate, yields $(a + 1, c, q)$. The trace lists every adapter and candidate | Easy to verify; metamorphic | §2.4 classification, §6.2 (stated) | Brute force over every triple using `v1::matches`, which P-13 pins | Pattern loop outermost; exclusion by `starts_with`; last match returned | core, L1 |
| P-6  | Replaced by the exhaustive table `qualify_all_counts_to_16` (Section 4.8.4) | X | §2.5, §7.1 (stated) | — | `>` in place of `>=` at the threshold | core, L1 |
| P-7  | Quarter structure replaced by the exhaustive table `quarters_0000_to_9999` (Section 4.8.4). Retained property: for $q$ and invocation date $d_0$ from S-4, `days_left(q, d_0)` equals $\lvert\{ d \in q : d \ge d_0 \}\rvert$, counted by enumerating $q$ | Model by enumeration | §5.2 "on or after the invocation's local date" (stated) | Enumeration in test code | `>` in place of `>=` against $d_0$ | core, L1 |
| P-8  | For headers $h_1, \dots, h_n$ from S-5, the numbers reported for each date equal $\{\mathrm{num}(h_i) : \exists j < i,\ \mathrm{date}(h_j) = \mathrm{date}(h_i),\ \mathrm{inst}(h_j) > \mathrm{inst}(h_i)\}$. Metamorphic: removing every header of other dates leaves a date's set unchanged | Model | §2.5, §7.4 (stated) | Quadratic existential form in test code, which differs in form from a running maximum | Local clock readings compared; `>=` in place of `>`; index reported in place of observation number; maximum not reset between dates | core, L1 |
| P-9  | For seq from $[1, 2^{63} - 1]$ and $t$ from S-3: (a) the name is equal for every offset in $[-93{,}599, 93{,}599]$; (b) it contains no character of `<>:"/\|?*` or U+0000–U+001F and ends in neither `.` nor a space; (c) for fixed $t$, distinct seq values give distinct names, with pairs $(a, b)$ drawn as $b \in \{a + 1, 10a, 10a + 1\}$. Injectivity in $t$ awaits Section 12 question 17 | Metamorphic; invariant | §8 (stated); (b) inferred from Windows file-naming rules | The predicate | Local time formatted in place of UTC; no separator between seq and time; `:` in the time | core, L1 |
| P-10 | For a `RawReport` from S-6: the output adapters are the adapters with status up, in order, with name and kind equal by code unit; each adapter's candidates are the primary value, then the interface search tokens, then the enumeration tokens, in order, split on U+0020 only. Lists are built as single-space joins of nonempty tokens, which excludes the region of T-6 | Model | §6.1, §13.1, A-2 (stated) | The token lists from which the input was built | Split on `char::is_whitespace`; filter "not down" in place of "up"; `String::from_utf16_lossy` on names | inspection, L1 |
| P-11 | Store state machine (`proptest-state-machine`). Reference state: `BTreeMap<Date, ManualCorrection>`, `BTreeSet<Date>`, `Option<u64>` last reservation, and the list of appended headers. Transitions: set correction, remove correction, add holiday, remove holiday, list corrections with bounds, list holidays, record view, append, backup, plant a file at the next artifact name, reopen. After each transition the return value (`Removal`, list, `BackupArtifact` seq, or `DestinationExists { seq }`) equals the model's; a reservation is $\text{last} + 1$ whether the backup succeeds or collides; a record view equals the model restricted to its range | Stateful model | §5.3, §9.2 items 1–2, §9.4 step 2, §9.6 (stated); I15–I17 (documented) | The reference state machine | Upsert keeps the old reason when the new one is absent; `Removed` reported without `changes()`; reservation not consumed on collision; exclusive upper bound in `list_corrections` | persistence, L1 |
| P-12 | For $(s, p)$ from S-1 and S-2, the profile delivered through configuration text: sample and diagnose report the same verdict and provenance. Blocked on D2 | Differential | SC-2 (stated) | The other operation | Diagnose ignores the configured admitted sources | shell, L4 |
| P-13 | Matching rules v1. (a) For a valid exact pattern $d$ and $u = \tau(d)$, $\tau \in$ {identity, ASCII case flip by mask, one trailing `.` appended}: match. (b) For base $b$ and $k \ge 1$ generated labels $L$: `*.b` matches $\tau(L.b)$, and matches neither $\tau(b)$ nor $x \Vert b$ for $x$ nonempty and not ending in `.`. (c) For $u = \mu(d)$, $\mu \in$ {`..` appended; a label prepended to an exact pattern's text; `k` or `K` replaced by U+212A, `s` or `S` by U+017F, `i` by U+0131; one U+FFFD replaced by a lone surrogate; one lone surrogate inserted at any position; one empty label inserted}: no match. (d) The empty text matches nothing. (e) Grammar-generated patterns are accepted; each single mutation from {`*` other than as the whole leftmost label, `..`, a trailing `.`, one character from {U+0009, U+000A, U+000C, U+000D, U+0020}, the empty text} is rejected | Constructive oracle; error behavior | §2.4 (stated); D7, D19 (documented); the whitespace set is the intersection of the two D19 candidates, Unicode `White_Space` and Rust's `is_ascii_whitespace` (inferred) | The construction: each generated input carries its expected outcome | `to_lowercase` or `to_uppercase` in place of ASCII folding; `ends_with(base)` without a label boundary; every trailing dot stripped; lossy UTF-16 decoding | core, L1 |
| P-14 | For $t$ from S-3, with $T$ its value in nanoseconds: the stored pair is $(s, n) = (\lfloor T / 10^9 \rfloor,\ T - 10^9 s)$ with $n \in [0, 999{,}999{,}999]$; decoding $(s, n)$ returns $t$; and $t_1 < t_2 \iff (s_1, n_1) <_{\mathrm{lex}} (s_2, n_2)$ | Model; round trip; order | store-design §4.3 floor convention (documented) | `i128::div_euclid` and `rem_euclid` in test code | `as_second()` and `subsec_nanosecond()` written directly | persistence, L1 |
| P-15 | For inputs from S-8: the quarter summary's in-person count equals $\sum_{d \in q} [\mathrm{eff}(d) = \text{in-person}]$, where eff is the three-step precedence of §2.5 written in the test and the weekday is $(z + 3) \bmod 7$ for day number $z$ from 1970-01-01, Monday $= 0$; days still required equal $\max(0, Q - \text{in-person})$; entries outside $q$ do not change the result; listed holidays are the weekday holidays in $q$. Daily history over $[a, b]$, $b - a \le 62$ days, has one entry per date, ascending, including dates without observations | Model by enumeration; metamorphic | §2.5, §7.2, §7.3 (stated) | Enumeration in test code; `effective_attendance` is pinned by the SC-3 table | A holiday with an in-person correction counted twice; dates after $d_0$ excluded; quarter end compared with `<` | core, L1 |

#### 4.8.2 Strategies

No strategy uses `prop_flat_map`. A value that depends on another generated value, such as a candidate derived from a
pattern, is generated as a `prop::sample::Index` with a transform and built in a `prop_map` over the tuple, so that each
component shrinks independently.

| ID  | Generates | Construction and bounds | Regions and minimum fractions | Shrinks toward |
|-----|-----------|-------------------------|-------------------------------|----------------|
| S-1 | `Snapshot` | 0–4 adapters, 0–4 candidates each, 0–2 IPv4 addresses (`any::<u32>()`). `OsText` from four regions, weights 5:2:2:1: 0–8 units over {`a`, `b`, `A`, `B`, `-`, `.`}; `vec(any::<u16>(), 0..=8)`; ASCII mixed with units from {U+0000, U+D800, U+DBFF, U+DC00, U+DFFF, U+FFFD, U+FFFF, U+212A, U+017F, U+0130, U+0131, U+00DF}; 127–129 units (varint boundary; codec properties only). For classification properties each candidate is, at weight 1:1, free or derived from a pattern `Index` by a $\tau$ or $\mu$ of P-13 | Empty snapshot $\ge 5\%$; office verdict 30%–70%; match at adapter position $\ge 1$: $\ge 15\%$; at least one lone surrogate $\ge 10\%$; a 127–129-unit `OsText` $\ge 5\%$ (codec) | 1 adapter, 1 candidate, empty texts |
| S-2 | `DetectionProfile` | Rules version 1; 1–4 patterns from the v1 grammar (exact with 1–3 labels, or subdomain); labels over ASCII letters and digits, `-`, U+00DF, U+FFFD; admitted sources uniform over 3 values; 0–2 exclusions, target uniform, text copied from an adapter's name or kind by `Index` or free and nonempty (D17). U+0000 is held out until PT-8 is settled | Each admitted-sources value $\ge 25\%$; an exclusion naming an adapter of the snapshot $\ge 20\%$; a pattern containing `k`, `s`, or `i` $\ge 50\%$ | 1 exact pattern, both sources, no exclusion |
| S-3 | Instant and offset | Instant as (day relative to 1970-01-01, nanosecond of day), weights 2:4:1:1: uniform over jiff's range, seconds $[-377{,}705{,}023{,}201, 253{,}402{,}207{,}200]$; a local day uniform in 0000-01-01..=9999-12-31 with second of day in {0, 1, 86,399} and nanosecond in {0, 1, 499,999,999, 999,999,999}, converted to UTC by the offset; $\lvert T \rvert < 2 \times 10^9$ ns; the two range ends. Offset uniform in $[-93{,}599, 93{,}599]$ (weight 3) or from {0, ±1, ±3,600, ±93,599} (weight 1). Values beyond jiff's range are rejected locally | Local date before 0000-01-01 $\ge 10\%$ (12.5% expected: 50.0% of the uniform region, derived); negative instant with nonzero nanosecond $\ge 10\%$; local second of day 0 or 86,399 $\ge 20\%$; local rejection $< 1\%$ | 1970-01-01T00:00:00Z, offset 0 |
| S-4 | Date | Day number uniform in 0000-01-01..=9999-12-31 (3,652,425 dates), or from {0000-01-01, 0000-02-29, 1900-02-28, 1900-03-01, 2000-02-29, 9999-12-31, the first and last day of every quarter of 2026 and 2028} | Boundary list $\ge 20\%$ | 1970-01-01 |
| S-5 | Header sequence | 0–24 headers; observation numbers strictly increasing with gaps from $[1, 3]$; instants from a pool of 6 within 48 h, containing one equal pair and one pair 1 ns apart; offsets from {−18,000, −14,400, 0, 32,400}; local date from the P-4 oracle | At least one regression $\ge 30\%$; an equal-instant pair on one date $\ge 20\%$; two or more dates $\ge 50\%$; an offset change within one date $\ge 10\%$ | Empty sequence |
| S-6 | `RawReport` | 0–5 adapters; status from the seven `IF_OPER_STATUS` values, up at weight $1/2$; names, kinds, and primary from S-1's `OsText`; each list is 0–4 nonempty tokens joined by one U+0020, tokens free of U+0020 over an alphabet that includes U+0009, U+00A0, U+3000, and lone surrogates | Adapter not up $\ge 30\%$; a token holding non-space whitespace $\ge 10\%$ | No adapters |
| S-7 | Store transitions (P-11) | Date pool {0000-01-01, 2024-02-29, 2026-12-11, 2026-12-12, 2026-12-31, 9999-12-31}; list bounds from the pool or absent; reasons absent (weight 1) or 1–4 characters over {`a`, `é`, U+1F600} (weight 3), U+0000 held out until PT-8 is settled; snapshots and profiles from 3-value and 2-value pools; 1–24 transitions weighted set 4, remove correction 2, add holiday 3, remove holiday 2, list corrections 2, list holidays 1, record view 2, append 3, backup 1, plant 1, reopen 1. No transition has a state-dependent precondition, so every shrunk sequence remains valid | One date set twice in a sequence $\ge 50\%$; a backup after a plant $\ge 10\%$; a reopen followed by a read $\ge 20\%$ | Shortest failing transition list |
| S-8 | Report inputs (P-15) | Quarter $q$ and $d_0$ from S-4, $d_0$ within $[\mathrm{first}(q) - 30, \mathrm{last}(q) + 30]$; $k \in [1, 3]$; $Q \in [0, 92]$; for each date in $[\mathrm{first}(q) - 10, \mathrm{last}(q) + 10]$, 0–3 headers with independent office flags, a correction with probability 0.1, and a holiday with probability 0.1 | A date with both a holiday and a correction $\ge 20\%$ (about 67% expected over 112 dates, derived); in-person count above $Q$ $\ge 20\%$; $d_0$ inside $q$ $\ge 30\%$ | Empty calendar, $k = 1$, $Q = 0$ |

#### 4.8.3 Configuration and case counts

**Defined term: base case count.**

- **Criterion.** $N_0$ is `ProptestConfig::default().cases`: 256 unless `PROPTEST_CASES` is set (source: proptest
  1.12.0 `Config` documentation).
- **Scope.** Every P-n.
- **Rationale.** The documentation ties `PROPTEST_CASES` to the default only; a count written in source is a plain
  field and is not scaled (inferred). Expressing every count as a multiple of $N_0$ lets one variable scale the suite.
  `rollcall-core`'s `clippy.toml` bans `std::env::var`, and the gate's `--all-targets` applies that ban to tests
  (inferred), so a test cannot read a variable of its own.

| Properties | Cases | Rationale | Duration per property per job |
|------------|-------|-----------|-------------------------------|
| P-2, P-3, P-4, P-5, P-7, P-8, P-9, P-13, P-14, P-15 | $4N_0$ = 1,024 | No I/O; at most 24 headers, 16 candidates, or 112 dates per case | Unmeasured; inferred below 1 s in a debug build. Measured at S4 and S6 |
| P-10 | $N_0$ = 256 | No I/O; its oracle is the closest to a restatement, so its value is in the alphabet, not the depth | Unmeasured |
| P-1, P-11 | $N_0 / 4$ = 64; `max_shrink_iters` = 1,024 (arbitrary) | Each case creates a store: 15.5 ms in release (store-design §5.1, measured), plus at most 24 commits at p99 0.079 ms (store-design §10.1, measured) | 1.0–1.5 s in release (inferred from those figures); debug and Windows temporary-directory costs unmeasured. If the S6 measurement on the emulated x64 job, the slowest required job (Section 8.10), exceeds 10 s (arbitrary bound), the count drops to $N_0 / 8$ |
| P-12 | $N_0 / 8$ = 32 | Two shell invocations against a fresh store per case | Unmeasured |

- **Failure persistence.** Proptest's default file persistence. Regression files of L1 properties are written under
  `crates/<crate>/proptest-regressions/`, mirroring the source path; P-12's under
  `crates/rollcall/tests/proptest-regressions/` (Section 10.7). All are committed.
- **Failures on CI.** The minimized input in the log is the record. The developer reproduces it locally, where the
  seed is persisted, and commits the seed with the fix.
- **Scheduled deep run.** The daily job `properties-deep` (Section 8.1) runs `cargo test --workspace --locked` with
  `PROPTEST_CASES=4096`, which multiplies every count by 16, on the pinned 1.100.0 toolchain. It is separate from the
  fuzz job, so it needs no nightly toolchain and a property failure is reported apart from a fuzz crash. Its duration
  is unmeasured; it is not a required check.
- **Determinism.** No property reads a clock, the network, or an environment variable. Each store-backed case uses
  its own temporary directory, so no state survives between cases or shrink steps.

#### 4.8.4 Declined as properties

| Behavior | Tool instead | Reason |
|----------|--------------|--------|
| `classify_is_deterministic` | Removed | `classify` is pure and holds no hidden state, so two calls agree for every deterministic defect. P-5 checks the result itself |
| Daily qualification (former P-6) | Exhaustive: `qualify_all_counts_to_16` over $0 \le o \le t \le 16$ and $k \in [1, 17]$, 2,601 rows, asserting the three states of §2.5, monotonicity in $o$, and antitonicity in $k$ | The domain is enumerable; sampling it adds nothing |
| Quarter structure (former P-7) | Exhaustive: `quarters_0000_to_9999` over all 40,000 quarters, asserting first and last day, length ($90 + \mathrm{leap}(y)$ for Q1, 91 for Q2, 92 for Q3 and Q4, with the Gregorian leap rule written in the test), adjacency of consecutive quarters, and `containing` of each first and last day | Same |
| ISO date text (I19) | Exhaustive: `iso_date_text_round_trips_and_sorts` over all 3,652,425 dates, asserting $\mathrm{parse}(\mathrm{format}(d)) = d$ and that bytewise text order equals date order. Falls back to a $4N_0$-case property over S-4 if its debug run on the emulated x64 job exceeds 10 s at S6 (arbitrary bound) | Range queries depend on text order (store-design I19); the domain is enumerable |
| `next_after` (I17) | The existing examples | Three points define it |
| Pattern table of Section 5.1 | The existing examples | Each row explains one rule; P-13 generalizes them |
| Weekday classification | P-15's oracle | The classification comes from jiff, not project code |

#### 4.8.5 Fuzz targets

| ID  | Target | Input | Oracle | Crate | Status |
|-----|--------|-------|--------|-------|--------|
| F-1 | Snapshot decoder, format 1 | Raw bytes; corpus seeded with 256 encodings of S-1 values | No panic; on `Ok`, re-encoding returns the input; no allocation above `-malloc_limit_mb=64` (arbitrary), so that a declared count of $2^{32} - 1$ cannot reserve memory before its bytes exist | persistence | Kept |
| F-2 | Profile `content_key` decoder | Raw bytes; corpus seeded with 256 encodings of S-2 values | As F-1 | persistence | Kept |
| F-3 | `classify`, through the public API of `rollcall-core` | A byte layout decoded by the harness: one selector byte choosing 1 of 16 fixed profiles from the S-2 grammar, then records of (tag byte, `u16` little-endian unit count $n \le 4{,}096$, $n$ `u16` little-endian code units). Tag `0x00` starts an adapter with the record's text as its name, `0x01` sets its kind, `0x02` adds a primary candidate, `0x03` adds a search candidate; any other tag, or a truncated record, ends the input. 4,096 is an arbitrary bound above the 255-octet limit of a DNS name (RFC 1035) | No panic; `matched`, if present, names an existing adapter, candidate, and pattern | core | Kept, rescoped. Candidates are assigned by whichever network the host joins ([§13.1](technical-proposal.md#131-network-sources-and-their-translation), [§15.2](technical-proposal.md#152-retained-data)), and S-1 bounds classification `OsText` at 8 units. P-13 owns correctness; F-3 owns panics on lengths and content outside S-1. It needs no entry point of T-13 |
| F-4 | `config::parse_and_validate` | Raw text (after D2) | No panic; `Err` lists at least one violation | core | Kept |
| F-5 | — | — | — | — | Removed. `translate` consumes a structured `RawReport` and parses no bytes; P-10 with S-6 reaches the same inputs in every `cargo test` run, without a nightly toolchain or the entry point of T-13 |

---

## 5. Per-crate plan

### 5.1 `rollcall-core` (L1, L3, L7, L8; any host)

The core performs no I/O ([codebase-design §3.1](codebase-design.md#31-rollcall-core)), so every core test is a pure
function test with no fixtures beyond value builders. Dates used below (inferred, calendar arithmetic):

- 2026-12-09 is a Wednesday;
- 2026-12-11 is a Friday;
- 2026-12-12 is a Saturday;
- 2026-11-01 is a Sunday.

**`time`.**

| Test                                     | Input                                                                                   | Expected                                                    |
|------------------------------------------|-----------------------------------------------------------------------------------------|-------------------------------------------------------------|
| `local_date_west_of_utc_crosses_midnight` | `2026-12-11T04:30:00Z`, offset −05:00                                                   | 2026-12-10                                                  |
| `local_date_east_of_utc`                 | Same instant, offset +09:00                                                             | 2026-12-11                                                  |
| `recorded_instant_accepts_jiff_range_bounds` | second 253402207200 (`9999-12-30T22:00:00Z`, jiff's maximum), offset +93,599 s       | Accepted; local date 9999-12-31                             |
| `recorded_instant_rejects_local_year_before_0000` | `0000-01-01T00:00:00Z`, offset −1 s                                              | Rejected (I19)                                              |
| `recorded_instant_rejects_offset_outside_93599` | offset ±93,600 s                                                                 | Rejected (I4)                                               |

**`detection::rules::v1` and `detection::classify`.** These are table tests: one row per case, each with the pattern,
the suffix, and the expected match.

| Pattern            | Suffix (`OsText`)               | Match | Rule                                                            |
|--------------------|---------------------------------|-------|-----------------------------------------------------------------|
| `corp.example`     | `CORP.Example`                  | yes   | ASCII case folding                                              |
| `corp.example`     | `corp.example.`                 | yes   | One trailing dot removed                                        |
| `corp.example`     | `corp.example..`                | no    | Malformed after removal                                         |
| `*.corp.example`   | `a.b.corp.example`              | yes   | One or more labels                                              |
| `*.corp.example`   | `corp.example`                  | no    | Base name excluded                                              |
| `*.corp.example`   | `evil-corp.example`             | no    | Label boundary                                                  |
| `corp.example`     | `` (empty)                      | no    | Empty matches nothing                                           |
| `corp.example`     | `[0xD800]` (lone surrogate)     | no    | D7 and D19: ill-formed text is malformed                        |
| `ß.example`        | `SS.example`                    | no    | Only A–Z fold                                                   |

Invalid patterns, each rejected by validation:

- `*corp.example`, `a.*.example`, and `**.example`, where `*` is not a whole leftmost label;
- `corp..example`, which has an empty label;
- `corp.example.`, which ends in a dot;
- ` corp.example`, which contains whitespace (the definition is pending D19);
- the empty text.

Classification tests:

- `classify_first_adapter_wins`;
- `classify_first_candidate_within_adapter_wins`;
- `classify_first_pattern_in_list_order_wins`;
- `classify_skips_excluded_adapter_by_exact_name`;
- `classify_exclusion_is_exact_not_prefix`, where `Microsoft Hyper-V Network Adapter` does not exclude
  `Microsoft Hyper-V Network Adapter #3` ([§13.1](technical-proposal.md#131-network-sources-and-their-translation), R-1);
- `classify_ignores_unadmitted_source` for `PrimaryOnly` and `SearchOnly`;
- `classify_empty_snapshot_is_non_office`;
- `classification_trace_lists_every_adapter_and_candidate` (the diagnose result).

Matching-rules versioning gets two tests:

- `rules_version_try_from_rejects_0_and_unknown`;
- `stored_profile_reparsed_under_recorded_version`.

**`attendance`.**

- `effective_attendance_all_27_combinations` (SC-3) enumerates manual correction (none, in-person, remote) × holiday
  (none, weekday holiday on 2026-12-09, weekend holiday on 2026-12-12) × qualification (no observations, below
  threshold, qualifies). Expected totals: 14 in-person and 13 remote. The derivation is
  $9 + 3 + 1 + 1 = 14$: 9 corrected in-person, 3 weekday holidays without a correction, and 1 qualifying date each for
  a weekend holiday and for no holiday.
- `qualify_threshold_2`: 0 observations gives `NoObservations`; 3 observations with 1 office gives `BelowThreshold`;
  2 office gives `Qualifies`.
- `quarter_containing_boundaries`: 2026-03-31 is 2026-Q1 and 2026-04-01 is 2026-Q2.
- `quarter_lengths`: 2026-Q1 is 90 days, 2028-Q1 is 91, Q2 is 91, Q3 and Q4 are 92.
- `days_left`: with the invocation date 2026-12-11:
  - 2026-Q4 gives 21;
  - 2027-Q1 gives 90;
  - 2026-Q3 gives 0.
- `days_still_required_saturates_at_zero`: quota 13 with 15 in-person days gives 0.
- `timestamp_regressions_first_is_never`.
- `timestamp_regressions_equal_instant_is_not`.
- `timestamp_regressions_dst_repeated_hour_is_not`: `01:30-04:00` followed by `01:10-05:00` on 2026-11-01.
- `timestamp_regressions_backward_across_midnight` ([§7.4](technical-proposal.md#74-timestamp-regressions), last
  sentence).

**`calendar`, `paths`, `config`, `report`, `backup`.**

- `date_range_rejects_inverted` and `correction_bounds_rejects_inverted`. `correction_reason_empty_input_is_absent`
  (D18).
- `paths_*`, table-driven, with identical expected results on Linux and Windows (objection 2 of
  [codebase-design §8](codebase-design.md#8-objections-to-the-proposals-architecture)):
  - `C:\data`, `\\server\share\data`, and `\\?\C:\data` are absolute;
  - `data` resolves to `HostPaths.working_dir\data`;
  - `\data` and `C:data` are rejected (D6);
  - profile-reference cases are pending D6.
- `config_*`:
  - quota 0 and 92 accepted, 93 rejected;
  - threshold 0 rejected;
  - empty pattern list rejected;
  - empty admitted sources rejected;
  - empty exclusion text rejected (D17);
  - an unrecognized setting rejected ([§11.2](technical-proposal.md#112-rules) rule 3);
  - `config_reports_every_violation` (D3);
  - `config_validates_settings_the_operation_does_not_use` (rule 1).

  The configuration text of every test is pending D2.
- `report_*`: daily history is ascending and includes dates without observations; the quarter summary lists weekday
  holidays only.
- `next_after_none_is_1`, `next_after_refuses_overflow`.
- `artifact_file_name_is_utc` (the same instant at −05:00 and +09:00 gives the same name),
  `artifact_file_name_is_windows_legal`, and P-9.

**Exhaustive tables and properties.** `qualify_all_counts_to_16` and `quarters_0000_to_9999` (Section 4.8.4); P-4,
P-5, P-7, P-8, P-9, P-13, and P-15 (Section 4.8.1). `proptest` becomes a dev-dependency of `rollcall-core` for these
properties and also an optional dependency enabled by the `test-util` feature (Section 10.3), so
that inspection and persistence can use S-1 to S-3; both are added in a `build` commit.

**Doc tests (L3).** Each public constructor carries one example of an accepted and one of a rejected value. Doc tests
run in every job, because `cargo test` runs them (Section 8.4).

### 5.2 `rollcall-inspection`

**`translate` and `raw` (L1, any host).** Fixtures are hand-built `RawReport` values. They use values observed in
[§13.1](technical-proposal.md#131-network-sources-and-their-translation) and in the `set-dns` steps of
`ci/windows-platform-probe`: `Ethernet 5`, `Loopback Pseudo-Interface 1`, `Microsoft Hyper-V Network Adapter #3`,
`probe-c.rollcall.test probe-a.rollcall.test probe-b.rollcall.test`, `PROBE-UPPER.Rollcall.Test`, and
`probe-dot.rollcall.test.`.

| Test                                                    | Input                                                                        | Expected                                                                                  |
|---------------------------------------------------------|------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------|
| `translate_drops_adapters_that_are_not_up`              | 3 adapters, the middle one down                                              | 2 adapters, order kept                                                                    |
| `translate_preserves_adapter_order`                     | Adapters A, B, C                                                             | A, B, C                                                                                   |
| `translate_emits_primary_then_interface_search_then_enumeration_suffixes` | primary `p.test`; interface list `c.test a.test`; enumeration list `e.test` | `p.test`/primary, `c.test`/search, `a.test`/search, `e.test`/search (A-2)            |
| `translate_retains_empty_primary`                       | primary empty                                                                | One primary candidate with empty value                                                   |
| `translate_retains_repeated_values`                     | `dup.test dup.test`                                                          | Two search candidates                                                                     |
| `translate_preserves_case_and_trailing_dot`             | `PROBE-UPPER.Rollcall.Test probe-dot.rollcall.test.`                         | Values unchanged                                                                          |
| `translate_keeps_ill_formed_utf16`                      | name `[0x0045, 0xD800]`                                                      | Same code units                                                                           |
| `translate_empty_and_double_space` (pending T-6)        | interface list `` and `a.test  b.test`                                       | Undefined until T-6 is settled                                                            |
| `read_error_maps_to_inspection_failure`                 | `ReadError` with step and code 87                                            | `InspectionFailure { step, os_error: Some(87) }`; step passes I14                         |

**Property (L7).** P-10 over S-6. It excludes the empty and doubled-space lists of T-6 by construction and is extended
when T-6 is settled. F-5 is removed (Section 4.8.5).

**`reader` (L6, Windows).**

- `inspect_completes_on_this_host`: `inspect()` returns a completed snapshot with at least 1 adapter. Basis: every
  observed host reported the loopback adapter as up ([§13.1](technical-proposal.md#131-network-sources-and-their-translation);
  inferred to hold on every Windows 11 host).
- `reader_agrees_with_get_dnsclient`: a differential test that compares each adapter's name, primary suffix, and
  interface search list with `Get-NetAdapter` and `Get-DnsClient` run through `powershell.exe`. The oracle is the one
  the probe used. The cost of starting PowerShell is unmeasured.
- `reader_reports_injected_suffixes_in_order`: sets known suffixes through `SetInterfaceDnsSettings`, as the probe's
  "A-2 controlled" step did, and reads them back. This test changes the host's DNS settings. It is therefore built
  only under the feature `host-mutation-tests`, panics unless `ROLLCALL_HOST_MUTATION=1` is set (Section 10.7), and
  runs only in the non-required CI job `reader-controlled` (Section 8.1). It is never run by
  `cargo test --workspace -- --ignored` on a development computer.

The memory safety of the `unsafe` code in `reader`, and any sanitizer or Miri run over it, is outside this plan and
belongs to `rust-unsafe-engineer`. Miri cannot execute the Windows FFI calls (inferred from Miri's lack of foreign
function support), so `reader` has no Miri job here.

### 5.3 `rollcall-persistence`

Every test creates its own store in its own temporary directory, through `tempfile`, a new dev-dependency added in a
`build` commit. Creating a store took 15.5 ms in release mode (store-design §5.1, measured); the debug-build cost is
unmeasured. Raw-SQL tests use a second `rusqlite::Connection` opened by the test. That connection has
`SQLITE_DBCONFIG_DEFENSIVE` off where the test must write a value that Rollcall's own connection would refuse.

**Defined term: timing tolerance.**

- **Criterion.** A test that waits for a deadline $D$ asserts both $\text{elapsed} \ge D$ and
  $\text{elapsed} \le 1.5\,D + 1{,}000\ \text{ms}$. A test that asserts "fails at once" asserts
  $\text{elapsed} < D$.
- **Scope.** The tests in "Concurrency and the bounded wait" below, with $D = 3{,}000$ ms supplied through the override
  of T-4.
- **Rationale.** The measured overshoot is +491 ms over 5,000 ms, a factor of about 1.1 (store-design §7.2). The factor
  1.5 is arbitrary headroom for runner load. The upper bound must stay below $2D$, so that one invocation deadline can
  be told apart from two consecutive per-statement timeouts. $1.5D + 1000 < 2D$ holds exactly when $D > 2{,}000$ ms;
  hence $D = 3{,}000$ ms, which gives a lower bound of 3,000 ms and an upper bound of 5,500 ms. Raising the factor
  admits longer hangs as passes. Lowering it raises the failure rate under load.

**Codec (L1, any host; F-1, F-2).**

- `snapshot_codec_round_trips` and the profile half of P-2; `snapshot_decode_is_strict` (P-3);
  `captured_instant_columns_follow_floor_convention` (P-14).
- `empty_snapshot_encodes_as_0100`, which keeps the empty snapshot distinct from a failure.
- `snapshot_decode_rejects_*`, one test per rejection:
  - format byte `0x02`;
  - non-minimal varint `01 80 00`;
  - a 6-byte varint;
  - a minimal 5-byte varint whose value exceeds $2^{32} - 1$: `80 80 80 80 10`, which is $2^{32}$;
  - source byte `0x03`;
  - truncation at every prefix length of a valid encoding;
  - one trailing byte.
- `captured_instant_uses_floor_convention`: −1.5 s is stored as (`-2`, `500000000`) and read back as −1.5 s
  (store-design §4.3).
- `content_key_round_trips`, `content_key_disagreeing_with_child_rows_rejected`.
- `stored_observations_replay_to_recorded_provenance` (SC-1, P-1), over a generated sequence of up to 24 appends.

**Schema, constraints, and triggers (L1, any host).**

- `ddl_*` and `trigger_*` from Section 4.2, as one table-driven test. Each row holds a statement and the expected
  `RAISE` message or constraint name. The rows port the `constraints` subcommand of `probes/store-design`.
- `schema_text_matches_constants_after_create_and_vacuum_into`.
- `connection_settings_are_applied`: `foreign_keys` = 1, `trusted_schema` off, DEFENSIVE on, DQS off, `journal_mode`
  = `wal`, and `synchronous` = 1 after open (store-design §6).

**Open sequence (L1, any host).** Every refusal test asserts three things: the variant, unchanged file bytes, and no
`-wal` file created.

| Test                                       | Construction                                                                                                         | Expected                                  |
|--------------------------------------------|----------------------------------------------------------------------------------------------------------------------|-------------------------------------------|
| `open_creates_missing_directory_and_store` | Store directory absent                                                                                               | Created; identity `0x524F4C4C`, version 1 |
| `open_treats_zero_length_file_as_new`      | Empty `rollcall.sqlite3`                                                                                             | Created                                   |
| `open_refuses_short_file`                  | 50 bytes                                                                                                             | `NotARollcallStore`                       |
| `open_refuses_foreign_header`              | 100 bytes, no SQLite magic                                                                                           | `NotARollcallStore`                       |
| `open_refuses_foreign_application_id`      | A SQLite database with `application_id` `0x12345678`; another with 0 and one table                                  | `NotARollcallStore`                       |
| `open_refuses_wrong_user_version`          | Rollcall store, `user_version` 2                                                                                     | `IncompatibleStructure`                   |
| `open_refuses_extra_table`, `open_detects_dropped_trigger`, `open_refuses_utf16_encoding` | Altered through the raw connection                                     | `IncompatibleStructure`                   |
| `open_accepts_sqlite_stat1`                | `ANALYZE` run on a valid store                                                                                       | Opens                                     |
| `open_applies_stale_wal`                   | Store A holds 3 observations, not checkpointed. While A stays open, copy `rollcall.sqlite3` and `-wal` to directory B | B opens and reports 3 observations        |
| `open_detects_incompatibility_held_in_wal` | As above, with `user_version = 2` committed only in the WAL (the header still holds 1)                              | `IncompatibleStructure`                   |
| `concurrent_first_opens_create_once`       | Two threads open the same absent store                                                                               | Both succeed; schema created once         |
| `unusable_directory_reports_path`          | The store directory path names an existing file                                                                      | Failure carrying that path                |

The residual exposure of store-design §5.1, where a foreign companion file is applied before any check, is documented
by one test, `foreign_wal_beside_genuine_store_is_applied`. That test pins the current behavior; it does not claim the
behavior is safe.

**Concurrency and the bounded wait (L1, any host).** These tests need the deadline override of T-4 and apply the timing
tolerance.

| Test                                            | Other connection holds                                      | Expected                                                     |
|-------------------------------------------------|-------------------------------------------------------------|--------------------------------------------------------------|
| `live_mode_switch_fails_at_once_beside_writer`  | `BEGIN IMMEDIATE` and an uncommitted write, rollback mode   | `LiveModeBusy`, elapsed $< D$                                |
| `live_mode_switch_waits_then_fails_beside_reader` | `BEGIN; SELECT`, held, rollback mode                      | `LiveModeBusy` within tolerance                              |
| `live_mode_switch_proceeds_beside_idle_connection` | Open, no transaction                                     | Success                                                      |
| `write_reports_contention_after_deadline`       | Write lock, held                                            | `Contention` within tolerance                                |
| `write_waits_for_released_lock`                 | Write lock released after 200 ms                            | Success, elapsed $\ge 200$ ms and $< D$                      |
| `deadline_spans_all_waiting_statements`         | Write lock held across open and write                       | One failure within tolerance, not $k \times D$               |
| `wal_reader_does_not_wait_for_writer`           | Uncommitted write                                           | `record_view` returns in $< D$ and excludes the write        |
| `two_writers_interleave_without_loss`           | Two threads, 200 appends each                               | 400 distinct numbers, strictly increasing per thread        |
| `deadline_constant_is_10000_ms`                 | —                                                           | The production constant equals 10,000 ms (D12)               |

`record_view_invariant_under_concurrent_calendar_writer` runs a writer that alternately adds holiday $d_k$ and then
sets a correction for $d_k$. Every committed state then satisfies
$|\text{holidays}| - |\text{corrections}| \in \{0, 1\}$, and every `record_view` result must satisfy it as well. This
test detects a torn read only if an interleaving occurs during the run. The deterministic form,
`record_view_sees_one_snapshot`, needs a hook between the view's statements (T-3).

**Observations and calendar (L1 and L2, any host).**

- `append_returns_number_and_day_counts`.
- `run_length_reuses_identical_consecutive_snapshot`: snapshots A, A share one row; A, B, A store 3 rows.
- `profile_deduplicated_by_content_key`.
- `failed_append_leaves_no_rows`.
- `set_correction_upserts`.
- `remove_*_returns_removal`.
- `list_corrections_bounds`: none, lower bound only, upper bound only, and both; inclusive.
- `store_state_machine` (P-11). `proptest` and `proptest-state-machine` become dev-dependencies of
  `rollcall-persistence`, added in a `build` commit.
- `iso_date_text_round_trips_and_sorts` (Section 4.8.4).
- `read_only_invocation_leaves_store_file_unchanged`: after `close`, the bytes of `rollcall.sqlite3` are identical
  before and after `record_view`, `list_corrections`, and `list_holidays`, on a store already in live mode. This is a
  premise of Section 5.4 (open question 9).

**Backup (L1 and L2).** See Section 4.4. Notes on construction:

- `backup_artifact_passes_integrity_check_with_concurrent_writer`:
  - populate 10,000 observations;
  - start a writer thread that appends continuously;
  - after the writer's first commit, call `backup`;
  - stop the writer when `backup` returns.

  The test then asserts:
  - the artifact opens alone, read-only;
  - `PRAGMA integrity_check` returns `ok` and `PRAGMA foreign_key_check` returns no rows (`integrity_check` does not
    cover foreign keys, store-design §9.1);
  - header bytes 18 and 19 are 1;
  - no `-wal` file appears beside the artifact;
  - the artifact's highest observation number is at least the count committed before the call;
  - the writer committed at least 1 observation between the call and the return.

  If that last count is 0, the test fails with the message "no overlap". The test is never retried, so a missing
  overlap is diagnosed rather than hidden. The copy is expected to take about 23 ms in release mode: 247 ms for
  105,120 observations (store-design §9.1), scaled to 10,000 (inferred).
- `concurrent_backups_receive_distinct_numbers`: 2 threads with 25 backups each give 50 distinct numbers, 1 to 50.
- `restore_rewinds_backup_sequence`: take a backup with number 1, take 2 more, then copy artifact 1 into place after
  removing the companion files. The next backup receives number 2 (R-7).

**Interruption (L1, any host).**

- `killed_appender_leaves_whole_observations`: a child process started by self re-execution (Section 10.8) appends
  in a loop. The parent kills it after `record_view` shows at least 100 observations. On reopen, `integrity_check`
  returns `ok`, every header decodes, and the numbers strictly increase.
- `killed_backup_leaves_files_and_consumes_number`: the parent kills the child after the reservation is visible to a
  reader. The next backup then gets the next number, and later invocations do not remove the leftover files.

  The kill must land after the reservation commits and before the copy completes. The window between the reservation
  and the end of a copy of 10,000 observations is estimated at about 23 ms (inferred), so this test can miss the
  window. A miss is reported as a failure with a "window missed" message, and a missed window is never counted as a
  pass.

**Windows-only (L6).**

- `destination_is_pinned_during_copy` (T-3).
- `failed_removal_reports_both_causes_and_path` (T-3).
- `artifact_is_released_before_success`.

`share_mode` is compiled only under `cfg(windows)`
([codebase-design §6](codebase-design.md#6-containment-of-windows-specific-code)). Every other persistence test is any
host.

### 5.4 `rollcall` shell (L4 and L5)

**Harness.** One `Harness` value per test holds:

- a temporary directory;
- a configuration text, built by a fixture builder (pending D2);
- `HostEnvironment { working_dir: tmp/wd, profile_dir: Some(tmp/profile) }`;
- a `FixedClock`;
- a `FakeNetwork`.

`FixedClock` and `FakeNetwork` share one `Rc<RefCell<Vec<Event>>>` log:

- `FixedClock::capture` appends `Event::ClockCaptured` and returns a scripted `Result<ClockReading, ClockError>`;
- `FakeNetwork::inspect` appends `Event::NetworkInspected { store_file_existed: bool }` and returns the next scripted
  `Inspection`.

The `store_file_existed` flag is read with `Path::exists` on the configured store file at the moment of the call.

**Proving that an operation did not use a resource.**

| Resource                    | Proof                                                                                                                                                                       |
|-----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Clock                       | Count of `ClockCaptured` = 0; for operations marked "read", exactly 1 (an invocation captures at most one instant, §2.3)                                                     |
| Network                     | Count of `NetworkInspected` = 0; for sample and diagnose, exactly 1 ([§6.6](technical-proposal.md#66-detection-without-side-effects))                                       |
| Store not opened            | Run against a store directory that does not exist; afterward it still does not exist, because `Store::open` creates the directory first ([store-design §5.1](store-design.md#51-open-sequence) step 1) |
| Store opened, records unchanged | Public reads (`record_view` over 0000-01-01..=9999-12-31, `list_corrections`, `list_holidays`) are equal before and after, and so are the bytes of `rollcall.sqlite3` after close. The second relies on `read_only_invocation_leaves_store_file_unchanged` (Section 5.3) |
| Backup destination untouched | The configured backup directory is empty before and after                                                                                                                  |
| Stage order ([§10.2](technical-proposal.md#102-order-of-work)) | On a fresh store directory, a sample's log equals `[ClockCaptured, NetworkInspected { store_file_existed: false }]` and the store exists afterward, so capture preceded inspection and inspection preceded open |

`resource_access_matches_section_5_5` is one exhaustive table test with 11 rows, Set and Remove correction counted
separately. Each row runs its operation on a fresh store directory and asserts the five proofs above against the row of
[§5.5](technical-proposal.md#55-resource-access-by-operation).

**Stage-1 failures.** `invalid_configuration_touches_nothing` and `invalid_input_touches_nothing` iterate over all 11
operations and assert an empty log and an absent store directory. `unresolvable_timezone_touches_nothing` scripts
`ClockError::UnresolvableTimezone` and asserts the log `[ClockCaptured]`, the absent store directory, and an
`InvocationError` from the clock ([§8](technical-proposal.md#8-time-model)).

**Inspection failure.** `sample_stores_failed_inspection_before_reporting` scripts a failed `Inspection` and asserts:

- `InvocationError::InspectionFailed { observation: Some(n), .. }`;
- a daily history showing the date's total count raised by 1 with no office count;
- `n` matching that observation.

`sample_reports_storage_failure_when_failed_inspection_cannot_be_stored` makes the store directory path an existing
file. It asserts a storage failure, not `InspectionFailed`, and no store.

**Directories.**

- `relative_store_directory_resolves_against_working_directory`: the setting `data` produces the store under
  `tmp/wd/data`.
- `unusable_directory_does_not_fall_back`: after the failure, the temporary tree holds only the entries the test
  created ([§11.2](technical-proposal.md#112-rules) rule 4).

**System sources (L6, Windows).**

- `system_clock_captures_with_resolvable_timezone`.
- `host_environment_reads_userprofile`.
- `system_network_delegates_to_inspection`.

Tests that need `TZ` or `USERPROFILE` never modify the test process's environment. Each sets the variable on a child
started by self re-execution (Section 10.8), inside the `invocation` binary. Their expected results are pending D16.

**Binary (L5).**

- `binary_reports_unsupported_platform` (Linux; D10): a nonzero exit status.
- `binary_diagnose_runs_with_real_sources` (Windows): exit success, and the store directory is still absent.

The exit-status values and the output text belong to `rust-cli-engineer`.

---

## 6. Test doubles and fixtures

| Seam ([codebase-design §4](codebase-design.md#4-seams-between-the-core-and-inputoutput)) | In tests                                                                   | Double kind (Meszaros)            | Owned by the project |
|-------------------------------|---------------------------------------------------------------------------------------------|-----------------------------------|----------------------|
| `Clock`                       | `FixedClock`: scripted `ClockReading` or `ClockError`, call log                            | Stub and spy                      | yes                  |
| `NetworkSource`               | `FakeNetwork`: scripted `Inspection` sequence, call log, store-file probe                  | Stub and spy                      | yes                  |
| `HostEnvironment`             | A constructed value pointing into the temporary directory                                   | Real value                        | yes                  |
| Configuration text            | Fixture builder producing text (pending D2)                                                 | Real value                        | yes                  |
| `Store`                       | Real SQLite 3.55.0 in a temporary directory; no trait, no double                            | None                              | —                    |
| `RawReport`                   | Hand-built values from §13.1 data                                                           | Real value                        | yes                  |
| Database engine, file system  | Real                                                                                        | None                              | no                   |

- **Nothing the project does not own is doubled.** `rusqlite` and the file system are used for real, as
  [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) intends.
- **Real time inside persistence.** Persistence measures its deadline against the real monotonic clock, so the
  bounded-wait tests run in real time. T-4 reduces that time but does not remove it.
- **Fixture builders.** `SnapshotBuilder`, `ProfileBuilder`, and `instant(...)` are in `rollcall_core::test_util`;
  `StoreFixture` is in `rollcall-persistence::test_support` (Section 10.3):
  - `SnapshotBuilder` (adapters, candidates, IPv4);
  - `ProfileBuilder`;
  - `instant("2026-12-11T09:00:00-05:00")`;
  - `StoreFixture::with_observations(&[(instant, office)])`.
- **Deterministic time.** No test calls a `now` function except the Windows `SystemClock` smoke test. Fixture dates
  are fixed literals.
- **Process state.**
  - No test calls `std::env::set_current_dir`.
  - No test modifies its own process environment; a test that needs a variable sets it on a child process
    (Section 10.8).
  - Every store lives in a per-test temporary directory, so tests never share a store unless the test itself creates
    a second connection.
- **Windows file handles.** A temporary directory cannot be deleted on Windows while a handle inside it is open. Tests
  therefore call `Store::close` before the temporary directory is dropped, so that a leaked handle surfaces as a test
  failure rather than as a stray directory.

---

## 7. Tests and measurements

| Item                                                                                       | Treatment                       | Reason                                                                                                                                 |
|--------------------------------------------------------------------------------------------|---------------------------------|----------------------------------------------------------------------------------------------------------------------------------------|
| Bounded-wait behavior (D12)                                                                | Test, with $D = 3{,}000$ ms override | The mechanism is deterministic up to the timing tolerance                                                                         |
| The 10,000 ms value                                                                        | Test (`deadline_constant_is_10000_ms`) | A constant assertion; costs no wait                                                                                            |
| Wall-clock bound of about $1.1 \times 10$ s under real contention                         | Measurement                      | Depends on host sleep granularity (store-design §7.2)                                                                                 |
| Reservation durable across power loss; new `-wal` directory entry durable (A-6, store-design question 3); artifact durability (O-1) | Out of scope | Hosted runners cannot cut power. Only the mechanism is tested: `synchronous = FULL` set before `BEGIN IMMEDIATE`         |
| Operating-system crash                                                                     | Out of scope                     | As above                                                                                                                               |
| Process termination (§10.3)                                                                | Test                             | A child process can be killed on every host                                                                                           |
| SC-4 integrity of artifacts                                                                | Test                             | Section 5.3                                                                                                                            |
| Sample, report, and copy latency; store volume ([§15.3](technical-proposal.md#153-volume), store-design §4.5) | Measurement            | The benchmark job runs them. Thresholds and tracked benchmarks belong to `rust-performance-engineer`                                  |
| A-7 on file systems other than NTFS                                                        | Out of scope                     | Hosted runners provide NTFS only (§13.1)                                                                                               |
| A-1 and A-3 (office and VPN behavior)                                                      | Out of scope; manual acceptance  | Requires an office network                                                                                                             |
| A-5 in scheduled sessions; A-8                                                             | Out of scope; manual acceptance  | CI runs in one service session                                                                                                         |
| Native x64 on Windows 11                                                                   | Not covered (T-10)               | No such job in the matrix                                                                                                              |

---

## 8. Continuous integration

### 8.1 Job matrix

| Job                                                                | Runner           | Target                      | Execution | Answers                                        | Required |
|--------------------------------------------------------------------|------------------|-----------------------------|-----------|------------------------------------------------|----------|
| `lint-build-test (aarch64-pc-windows-msvc, windows-11-arm, native)` | `windows-11-arm` | `aarch64-pc-windows-msvc`   | native    | SC-6, ARM64                                    | yes      |
| `lint-build-test (x86_64-pc-windows-msvc, windows-11-arm, emulated)` | `windows-11-arm` | `x86_64-pc-windows-msvc`   | emulated  | SC-6, x64 on Windows 11                        | yes      |
| `lint-build-test (x86_64-pc-windows-msvc, windows-2025, native)`   | `windows-2025`   | `x86_64-pc-windows-msvc`    | native    | A-4 stand-in (Server 2025)                     | yes      |
| `lint-build-test (x86_64-unknown-linux-gnu)`                       | `ubuntu-latest`  | `x86_64-unknown-linux-gnu`  | native    | SC-6 "every development computer" (O1)         | yes      |
| `reader-controlled`                                                | both Windows runners | native target             | native    | A-2 mapping on each run                        | no       |
| `coverage`                                                         | `windows-2025`   | `x86_64-pc-windows-msvc`    | native    | Section 8.6                                    | no       |
| `mutants`                                                          | `ubuntu-latest`  | Linux                       | native    | Section 8.7                                    | no       |
| `fuzz` (scheduled)                                                 | `ubuntu-latest`  | Linux                       | native    | Section 8.8                                    | no       |
| `properties-deep` (scheduled)                                      | `ubuntu-latest`  | Linux                       | native    | Section 4.8.3                                  | no       |

The first three rows are `origin/ci/windows-matrix` as it stands. The fourth keeps `main`'s existing job name, so its
context string does not change. Clippy and rustdoc run on every target, because the `cfg(windows)` code in `reader`,
`sources`, and `share_mode`, and the `cfg(not(windows))` path of `main` (D10), are each compiled and linted only on
their own targets. `cargo fmt --all --check` runs once, in the Linux job.

`reader-controlled` becomes required after 20 consecutive successful runs on `main`. The count is arbitrary. The
probe needed up to 30 s for injected suffixes to become visible (`windows-platform-probe.yml:153–158`), which is the
nondeterminism this waiting period guards against.

### 8.2 Gates

Every job runs the commands of `AGENTS.md` and `.githooks/pre-commit` verbatim, with `--target` added on Windows
(`AGENTS.md` carries `--locked` since T-9 was resolved):

```
cargo fmt --all --check                                                   # Linux job only
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo build --workspace --locked
cargo test --workspace --locked
```

### 8.3 Dependency-edge check (S2)

The check is an ordinary test, `workspace_dependency_graph_matches_section_12_2`. It therefore runs in `cargo test`
locally, in the pre-commit hook, and in all four jobs with no separate CI step. The test runs
`cargo metadata --format-version 1 --no-deps --locked --offline` and applies these rules:

| Rule                                                                                                                      | Source                                                                        |
|---------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|
| Normal-kind workspace edges are exactly shell→persistence, shell→inspection, shell→core, persistence→core, inspection→core; dev-kind edges per Section 10.9           | [§12.2](technical-proposal.md#122-dependencies)                               |
| `rusqlite` (`=0.44.0`) and `libsqlite3-sys` (`=0.41.0`) are direct dependencies of `rollcall-persistence` only, in every dependency kind including `dev` | [codebase-design §3.3](codebase-design.md#33-rollcall-persistence)            |
| `windows-sys` is a direct dependency of `rollcall-inspection` only, and only under `cfg(windows)`. The rule is direct-only, because `windows-sys` already arrives transitively through `clap` (Section 2) | [codebase-design §3.2](codebase-design.md#32-rollcall-inspection); T-8        |
| `Cargo.lock` contains no package named `tokio`, `async-std`, `smol`, `rayon`, or `sqlx`                                    | [store-design §2](store-design.md#2-persistence-client)                       |

Section 10.9 adds rules on membership, dev-kind edges, the `test-util` feature, and test-only dependencies.

The rule function takes the metadata JSON as a value. A unit test feeds it fixtures, each holding one forbidden edge,
and asserts that each is reported. This proves the check can fail. The test locates Cargo through
`env!("CARGO")`, which Cargo sets for the crates it compiles and for `cargo test` runs (source: The Cargo Book,
"Environment variables"; Section 10.9).

### 8.4 Runner: `cargo test`

`cargo test` is recommended over cargo-nextest, for these reasons:

1. It is the command `AGENTS.md`, the hook, and CI already run, so a green job means the same as a green local run.
   cargo-nextest is not installed on the authoring host (executed).
2. Doc tests (L3) need `cargo test --doc` whichever runner is chosen.
3. The design isolates process state: `HostEnvironment` is injected, and the core bans `env::var` and `current_dir`.
   Per-test processes are therefore needed only for the tests that set an environment variable or kill a process,
   and those start their own child by self re-execution (Section 10.8) under either runner.

Costs of this choice:

- There is no per-test timeout. Each job keeps `timeout-minutes: 15`, and every wait inside a test is bounded (the
  timing tolerance).
- There is no zero-test failure. Section 8.5 adds one.

Revisit the choice if a nondeterministic test needs process isolation to diagnose. Retries are not configured under
either runner, and a test that passes on retry is recorded as flaky.

### 8.5 Vacuity guard

**Defined term: vacuous pass.**

- **Criterion.** A CI test step succeeds while either of these holds:
  - a test binary that this plan expects to hold tests on that job's target lists 0 tests under
    `cargo test --workspace --locked -- --list`;
  - a test required by this plan is ignored.
- **Scope.** Each required job.
- **Rationale.** The current test step passes with 0 tests (Section 2). Under `AGENTS.md` the scaffolded tests are
  `#[ignore]`, so CI does not run them (T-2).

The guard is a step after the tests:

1. List the tests and fail if any expected binary lists 0. The expected binaries are:
   - from S4 onward, the unit-test binary of every library crate;
   - on Windows, also at least 1 test under a `windows::` module path in each binary to which Section 10.7 gives a
     `#[cfg(windows)] mod windows`.
2. Write the count of `-- --list --ignored` entries and the `clippy::todo` count to the job summary.

Release gate, outside this plan's CI: 0 ignored tests and 0 `todo!()` sites.

### 8.6 Coverage

`cargo llvm-cov` reports line and region coverage on `windows-2025`, which is the only job where Windows-only code is
instrumented. The job runs weekly and on demand, and is not required. It has no threshold. Coverage shows which code
ran, not what was asserted. A percentage target would reward executing the `BackupError` and `StoreError` paths
without checking their fields. The report's use is to list unexecuted error variants, which become tests. Branch
coverage needs a nightly toolchain and is not used. The `llvm-tools` component is installed in the job only.

### 8.7 Mutation testing

**Defined term: decision module.**

- **Criterion.** Membership is by list. In `rollcall-core`:
  - `detection::classify`;
  - `detection::rules::*`;
  - `attendance::*`;
  - `time`;
  - `backup`.

  In `rollcall-persistence`: `codec`.
- **Scope.** The `mutants` job.
- **Rationale.** These modules decide fixed verdicts and permanent encodings ([§6.3](technical-proposal.md#63-fixed-verdicts)),
  so a defect there is written into append-only records. The list is a judgment, not a measurement.

On each pull request, `cargo mutants --in-diff` runs over the decision modules, with `--output` set to a temporary
directory. The gate is 0 missed mutants in the decision modules. Missed mutants elsewhere are reported but do not
block. The job starts as not required and becomes required once its p90 duration over 10 runs is at most 10 minutes;
that bound is arbitrary. Mutant counts and durations are unknown until S4 code exists.

### 8.8 Fuzzing

- **Schedule.** A daily scheduled workflow on `ubuntu-latest` installs a nightly toolchain. `rust-toolchain.toml`
  pins 1.100.0, and cargo-fuzz requires nightly.
- **Run.** F-1, F-2, and F-3 each run for `-max_total_time=300`, and F-4 does as well after D2: 900 s in all before
  D2 and 1,200 s after (derived). F-3 also runs with `-max_len=65536` (arbitrary). One record of 4,096 code units
  takes 8,195 bytes, so this bound admits 7 such records after the selector byte. Without it, libFuzzer limits inputs
  to 4,096 bytes when the corpus is empty, and F-3 would never reach the long-text region it exists for. F-5 is
  removed (Section 4.8.5).
- **Corpus seeds.** 256 encodings each of S-1 and S-2 values for F-1 and F-2, and 16 inputs (arbitrary count) for
  F-3, each holding one adapter with one candidate of 4,096 code units in the byte layout of Section 4.8.5. The
  `write_seeds` binary of the `fuzz` package writes all three seed sets (Section 10.6).
- **Deep property run.** Not part of this workflow: the separate scheduled job `properties-deep` (Sections 4.8.3 and
  8.1).
- **Corpus.** Kept through `actions/cache`, keyed per target, with a prefix restore key.
- **Crashes.** Crash artifacts are uploaded. Each crash is minimized with `cargo fuzz tmin` and added as an L1
  regression test in the owning crate.
- **Not a required check.** A scheduled run reports against no pull request.
- **Entry points.** F-1 and F-2 call `rollcall_persistence::fuzzing`, which exists only under `--cfg fuzzing`; the
  job first runs `RUSTFLAGS="--cfg fuzzing" cargo check -p rollcall-persistence --locked` (Section 10.6; T-13). F-3
  and F-4 use the public API of `rollcall-core`.

### 8.9 Required checks

- The four `lint-build-test` contexts are required. No workflow carrying a required context has a path filter. A
  required check skipped by a path filter never reports, and the pull request stays blocked.
- `ci/windows-matrix` must merge together with the Linux job, in one change, so that the required set and the defined
  jobs agree (T-1).

### 8.10 Cost

Measured with an empty crate:

- Linux: 22 s.
- Windows: 43–58 s per job.

Unmeasured:

- the build time of the bundled SQLite C source on each target;
- the debug-build cost of the persistence tests;
- the duration of the exhaustive tables and properties of Section 4.8 on the emulated x64 job. That job is the
  slowest required job with an empty crate: 58 s, against 55 s, 43 s, and 22 s for the other three (measured, runs
  45204228064 and 48841737393).

Inferred: the bounded-wait tests each take 3,000–5,500 ms, and they run in parallel within their binary. Measure all
of these at S6 before adjusting the matrix.

---

## 9. Ordering against S1–S7

| Step | Tests that land with it                                                                                                                                                             | Gate afterward                                     |
|------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------|
| S1   | None. The 0-test baseline is accepted for this step only                                                                                                                            | Existing gates                                     |
| S2   | `workspace_dependency_graph_matches_section_12_2` with its fixture tests and the rules of Section 10.9. The check lands at S2, not S3 as first drafted in codebase-design §10, because "`cargo tree` equals the Section 12.2 graph" is S2's postcondition | Edge test passes on Linux and Windows              |
| S3   | Four required jobs (Section 8.1); vacuity guard; required-check update (T-1)                                                                                                        | No vacuous pass                                    |
| S4   | All of Section 5.1, including SC-3, the exhaustive tables of Section 4.8.4 in the core, and P-4, P-5, P-7, P-8, P-9, P-13, and P-15; doc tests; `test_util` and the `test-util` feature (Section 10.3); the `fuzz` package, outside the workspace, with F-3 (F-4 after D2); `mutants` and `properties-deep` jobs | Core binaries list $\ge 1$ test on all four jobs   |
| S5   | Section 5.2: `translate` and `raw` first, under `cfg(any(windows, test))` (Section 10.7), with P-10, then `reader` (L6) and `reader-controlled`                                                                                  | Translation tests on all jobs; reader on Windows   |
| S6   | Section 5.3 in this order, each seam of Sections 10.5 and 10.6 landing with the code it exposes: codec (P-2, P-3, P-14, F-1, F-2), schema, open sequence, concurrency, observations and calendar (P-1, P-11, ISO date table), backup, interruption, Windows-only; `fuzz` and `coverage` jobs | Store tests on all jobs                            |
| S7   | Section 5.4: harness (Section 10.4) and `HostEnvironment::new`, `resource_access_matches_section_5_5`, stage-order and stage-1 tests, the 11 operations, SC-2 (P-12 after D2), L5, system-source tests                      | All 11 operations at L4 on all jobs                |

---

## 10. Placement in the workspace

`rust-architect` settled the placement of every test level on 2026-12-11, against the dependency rules of
[§12.2](technical-proposal.md#122-dependencies) and the visibility rules of
[codebase-design §3](codebase-design.md#3-per-crate-design). Section 10.10 lists the amendments to codebase-design that
this placement needs.

**Evidence.** Claims about Cargo and rustc marked **executed** were run on 2026-12-11 in a scratch workspace outside
the repository: rustc and Cargo 1.100.0, edition 2024, `resolver = "3"`, path dependencies only, `--offline`.

### 10.1 Rules

1. **Narrowest visibility.** A test lives in the crate and module whose items it needs. A test that needs a private or
   `pub(crate)` item is L1. A test that needs only the public API is L2 when it checks that API as another crate uses
   it.
2. **No widening for tests.** No item becomes more visible than `pub(crate)` for a test. The one exception is
   `rollcall_persistence::fuzzing` (Section 10.6), which exists only when `--cfg fuzzing` is passed.
3. **Seams on the production path.** A seam added for tests is a `pub(crate)` function or trait that production code
   calls with its production argument. No production code is compiled only under `#[cfg(test)]` or a test feature, so
   the code a test exercises is the code the release build contains.
4. **No new normal edge.** Test code adds no normal-kind workspace edge and no normal-kind third-party dependency. The
   one exception is `proptest` as an optional dependency of `rollcall-core`, enabled only by `test-util`
   (Section 10.3).

### 10.2 Location of each level

| Level | Location | Crates |
|-------|----------|--------|
| L1 | `#[cfg(test)] mod tests { … }` at the end of the module's file. When the test module exceeds 300 lines (arbitrary), its body moves to `<module>/tests.rs`, declared `#[cfg(test)] mod tests;`; visibility is identical. A test whose subject spans two or more modules of one crate lives in the crate-level `#[cfg(test)] mod scenarios;` (`src/scenarios/`). Shared L1 helpers of a crate live in `#[cfg(test)] pub(crate) mod test_support;` | all four |
| L2 | One integration binary per crate, in directory form `crates/<crate>/tests/<name>/main.rs`, one module per subject: `store_api` (persistence) and `invocation` (shell). Core gets `core_api` only when its first L2 test exists | persistence, shell |
| L3 | `///` examples on public items | core, persistence, shell |
| L4, L5 | Modules of the `invocation` binary: `harness`, `operations`, `least_access`, `failures`, `binary`, and the host-gated modules of Section 10.7. `CARGO_BIN_EXE_rollcall` is set only for integration tests and benchmarks (source: The Cargo Book, "Environment variables"), so L5 cannot be L1 | shell |
| L6 | A `#[cfg(windows)] mod windows` inside the L1 test module or L2 binary that holds the other tests of the same subject (Section 10.7) | inspection, persistence, shell |
| L7 | Beside its host level; strategies per Section 10.3 | as Section 4.8.1 |
| L8 | `fuzz/`, outside the workspace (Section 10.6) | core, persistence |

Two binaries exist beyond one per crate, each for a stated reason: `crates/rollcall/tests/architecture.rs`, which lands
at S2 before any harness exists (Section 10.9), and `crates/rollcall-inspection/tests/reader_controlled.rs`, which
needs `required-features` (Section 10.7). Every further file under `tests/` is a separate crate linked against the
package's whole dependency graph, which for persistence and the shell includes the bundled SQLite library; the link
time per binary is unmeasured (measure at S6). One binary per crate also gives the vacuity guard one expected name per
crate.

**Private items and how tests reach them.**

| Item | Visibility | Tests | Reached by |
|------|------------|-------|------------|
| `rollcall-persistence::codec` | Private module; items `pub(crate)` | P-2, P-3, `snapshot_decode_rejects_*`, P-1 | L1 in `codec::tests`; P-1 in `scenarios`; F-1 and F-2 through Section 10.6 |
| `rollcall-persistence::schema` | Private | `ddl_*`, `trigger_*`, `schema_text_*` | L1 in `schema::tests`, with a raw `rusqlite::Connection` from `test_support` |
| Invocation deadline | `pub(crate)` (Section 10.5) | "Concurrency and the bounded wait" (Section 5.3) | L1 in `scenarios::concurrency` |
| Backup steps | `pub(crate)` trait `BackupSteps` (Section 10.5) | Rows marked T-3 in Section 4.4 | L1 in `backup::tests` |
| Statement boundary inside `record_view` | `pub(crate)` hook (Section 10.5) | `record_view_sees_one_snapshot` | L1 in `view::tests` |
| `rollcall-inspection::raw`, `translate` | `pub(crate)`, compiled under `cfg(any(windows, test))` (Section 10.7) | Section 5.2, P-10 | L1 in `translate::tests`, any host |
| `rollcall-inspection::reader` | `cfg(windows)` | Section 5.2, L6 | L1 in `reader::tests`, Windows |
| `rollcall-core::config::document` | Private | `config_*` | L1 in `config::tests` |

The persistence tests marked L2 in Section 4.4 use only `Store`, `BackupError`, and `BackupArtifact`, and live in
`store_api`.

### 10.3 Shared test support

**Decision.** A `test-util` feature on `rollcall-core`.

| Criterion | `test-util` feature (adopted) | Dev-only crate `rollcall-test-support` | Copy per crate |
|-----------|-------------------------------|----------------------------------------|----------------|
| Usable by core's own L1 properties; P-4, P-5, P-7, P-9, and P-15 use S-1 to S-4 | Yes, through `cfg(test)` | No. A value from the support crate has a type of a second compilation of `rollcall-core`; a core unit test that receives it fails with E0308 (executed) | Yes |
| Nodes in the S2 graph | 4 | 5, with a dev edge from core to a crate that depends on core | 4 |
| Edge-check change | One rule on feature requests (Section 10.9) | A fifth member and its edges | None |
| Copies of each strategy whose region coverage must be measured (Section 4.8) | 1 | 1 | Up to 3: core, inspection, persistence |
| Compiler confines construction to public constructors | No: inside core the module can reach `pub(crate)` items (rule 1 below) | Yes | Yes, outside core |
| Effect on `cargo build --release` | None (executed, below) | None | None |

**Contents.** `#[cfg(any(test, feature = "test-util"))] pub mod test_util;` in `rollcall-core` holds `SnapshotBuilder`,
`ProfileBuilder`, `instant(&str) -> RecordedInstant`, and strategies S-1 to S-4. Strategies and helpers with one
consumer stay private to it: S-5 and S-8 in `rollcall-core` under `#[cfg(test)]`; S-6 in `rollcall-inspection`; S-7
and `StoreFixture` in `rollcall-persistence::test_support`. The shell harness seeds stores through the public `Store`
API (Section 10.4).

```toml
# crates/rollcall-core/Cargo.toml
[features]
test-util = ["dep:proptest"]

[dependencies]
proptest = { workspace = true, optional = true }

[dev-dependencies]
proptest = { workspace = true }

# crates/rollcall-inspection, crates/rollcall-persistence, crates/rollcall: Cargo.toml
[dev-dependencies]
rollcall-core = { path = "../rollcall-core", features = ["test-util"] }
```

**Rules for `test_util`.**

1. Every value is built through the public fallible constructors, ending in `expect` with the rejected input in the
   message. Nothing compiles this rule in; review enforces it.
2. The feature is additive: `cfg(feature = "test-util")` appears only on the `test_util` declaration and the optional
   dependency. No existing item changes under the feature, and no `cfg(not(feature = "test-util"))` exists.
3. The feature is requested only by dev-kind dependency entries (Section 10.9).

**Feature unification.**

| Command | `test-util` on `rollcall-core` |
|---------|--------------------------------|
| `cargo build --release -p rollcall` | No (executed; the optional dependency is not compiled) |
| `cargo build --release --workspace`; `cargo build --workspace --locked`, the CI build step | No (executed) |
| Any command that builds the test targets of a package that dev-depends on `rollcall-core/test-util`: `cargo test`, `cargo clippy --all-targets`, `cargo build --all-targets` | Yes, for the one compilation of `rollcall-core` shared by every target of that command, including the `rollcall` binary that L5 runs (executed) |

The release artifact therefore never contains `test_util` or `proptest`. Every required job compiles both states: the
build step without the feature, clippy and test with it. Every crate has `publish = false`, so the feature is no
promise to a consumer outside the workspace.

### 10.4 Test doubles and the shell harness

`FixedClock`, `FakeNetwork`, `Event`, and `Harness` live in `crates/rollcall/tests/invocation/harness.rs`. They are not
`pub` in `rollcall::sources` behind a feature: their only consumer is that binary, and a feature would add public items
to the shell and a further feature request to check.

Least access (Section 5.4) needs no production instrumentation. The doubles log clock and network reads; store and
destination use are observed through the file system. `run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource)
-> Outcome` suffices under these conditions:

| # | Condition | Status at the basis |
|---|-----------|---------------------|
| 1 | `Clock`, `NetworkSource`, `ClockError`, and `InvocationError` are public, and a test can construct every `ClockError` and `Inspection` it scripts | Implied by their appearance in public signatures (inferred) |
| 2 | `HostEnvironment` has a public constructor taking the working and profile directories | Amended: [codebase-design §3.4](codebase-design.md#34-rollcall-invocation-shell) now names `HostEnvironment::new` (Section 10.10) |
| 3 | `Outcome` exposes the typed `Result` carrying `InvocationError` before presentation, so L4 asserts `InspectionFailed { observation: Some(n), .. }` without parsing text | Codebase-design §3.4 now requires the typed result; the rest of `Outcome`'s shape belongs to `rust-cli-engineer` |
| 4 | The configuration document is located from `args` and `HostEnvironment` only | [§11](technical-proposal.md#11-configuration): "The caller identifies the configuration document when it starts an invocation"; its default location is deferred ([§19](technical-proposal.md#19-deferred-to-detailed-design)). A default read from an environment variable would need a parameter of `run` |

### 10.5 Persistence seams (T-3, T-4)

| Seam | Form | Production use |
|------|------|----------------|
| Deadline (T-4) | `pub(crate) fn Store::open_with_deadline(dir: &ResolvedDirectory, deadline: Duration) -> Result<Store, StoreError>`; `pub(crate) const INVOCATION_DEADLINE: Duration` of 10,000 ms. `Store` keeps the deadline, so the backup reservation waits against the same deadline | `Store::open(dir)` is `open_with_deadline(dir, INVOCATION_DEADLINE)` |
| Backup steps (T-3) | `pub(crate) trait BackupSteps`, one method per step of [store-design §9.1](store-design.md#91-mechanism) and the removal of §9.2: reserve, create, copy, confirm identity, check integrity, remove, release. Each method's default body performs the production step. `pub(crate) fn backup_with<S: BackupSteps>(…, steps: &mut S)` | `Store::backup` calls `backup_with` with `SystemSteps`, which overrides nothing |
| View interleaving (§9.2 item 3) | `pub(crate) fn record_view_with_hook(&mut self, range: DateRange, after_statement: &mut dyn FnMut(ViewStatement)) -> Result<RecordView, StoreError>` | `record_view` passes a closure that does nothing |

A test implementation of `BackupSteps` overrides one method and keeps the defaults for the rest. That reaches
`CopyFailed` cleanup, `CopyAndRemovalFailed`, `ArtifactUnconfirmed`, `ReservationNotConfirmed`, `Release`, and the
pinned-path window. Because the seams are `pub(crate)`, their signatures may carry `rusqlite` and `std::fs::File` types
without breaking "No `rusqlite` type appears in a public signature". Two alternatives are rejected:

- A `#[cfg(test)]` hook: test builds would compile a different backup function from the release build (rule 3).
- A `test-support` feature exposing these items: features unify, so the items would be public in every build that also
  compiles persistence's tests.

Cost: one trait with one production implementation. A defect in the branches it exposes deletes a file Rollcall did
not create (O-3).

### 10.6 Fuzz targets (T-13)

**Location.** `fuzz/` at the root, a separate workspace: `fuzz/Cargo.toml` carries its own `[workspace]` table, and the
root manifest lists `exclude = ["fuzz"]`. Not a member, for three reasons:

- Its seed generator requests `rollcall-core/test-util` as a normal dependency. As a member, that request would unify
  into `cargo build --workspace` (inferred from Section 10.3's measurements).
- `libfuzzer-sys` and the sanitizer flags of `cargo fuzz` need the nightly toolchain, which the required gates do not
  install.
- A fifth member would enter the edge check.

`fuzz/Cargo.lock` is committed.

**Entry points for F-1 and F-2.**

| Option | Public surface in a release build | "No `rusqlite` type in a public signature" | Private fields and fallible constructors | Compiled by the required gates | Decision |
|--------|-----------------------------------|--------------------------------------------|------------------------------------------|--------------------------------|----------|
| `#[cfg(fuzzing)] #[doc(hidden)] pub mod fuzzing` of wrapper functions | None: the cfg is absent | Holds: signatures use `&[u8]`, `Vec<u8>`, and core types | Holds: decoding still goes through core constructors | No; mitigated below | Adopted |
| `pub use crate::codec::…` under `cfg(fuzzing)`, as T-13 was drafted | — | — | — | — | Does not compile for `pub(crate)` items: E0364 (executed) |
| A `fuzzing` Cargo feature | Present in every build that enables it, including any `--all-features` run | Holds | Holds | Only under `--all-features` | Rejected: features unify and appear in `cargo metadata` as a declared interface |
| `#[doc(hidden)] pub mod codec` | Permanent; the shell could call it, and nothing enforces non-use | Holds only while the codec stays free of `rusqlite` traits | Holds | Yes | Rejected: makes the encoding, which [store-design §4.4](store-design.md#44-canonical-encodings) assigns to persistence, a cross-crate interface |

```rust
// crates/rollcall-persistence/src/lib.rs
#[cfg(fuzzing)]
#[doc(hidden)]
pub mod fuzzing {
    pub fn decode_snapshot(bytes: &[u8]) -> Option<Snapshot>;
    pub fn encode_snapshot(snapshot: &Snapshot) -> Vec<u8>;
    pub fn decode_content_key(bytes: &[u8]) -> Option<DetectionProfile>;
    pub fn encode_content_key(profile: &DetectionProfile) -> Vec<u8>;
}
```

- **Lint.** `[workspace.lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ['cfg(fuzzing)'] }`. Without it,
  `cfg(fuzzing)` raises `unexpected_cfgs` (executed), which the clippy gate's `-D warnings` turns into a failure.
- **Compile check.** No required gate passes `--cfg fuzzing`. The daily fuzz job therefore first runs
  `RUSTFLAGS="--cfg fuzzing" cargo check -p rollcall-persistence --locked`, which compiled without warning in the
  scratch workspace (executed). It moves into the Linux job if its added time, measured at S6, is at most 60 s
  (arbitrary bound).
- **Seeds.** The binary `write_seeds` of the `fuzz` package writes the seed sets of Section 8.8, using
  `rollcall_core::test_util` and `rollcall_persistence::fuzzing`. It is not a `cargo test` test, because it writes into
  `fuzz/corpus/`.
- **Crashes.** Each minimized input becomes an L1 test in the owning module, with the bytes as a literal. No artifact
  file is committed.

### 10.7 Regression files, fixtures, and host gating

- **Regression files.** Proptest's default `SourceParallel("proptest-regressions")` walks up from the source file to
  the nearest `lib.rs` or `main.rs` and writes into a sibling directory (source: proptest `FileFailurePersistence`
  documentation). L1 seeds land in `crates/<crate>/proptest-regressions/<module path>.txt`. P-12's seeds land in
  `crates/rollcall/tests/proptest-regressions/<module>.txt` (derived; observed at P-12's first seen-to-fail run). Both
  are committed. `.gitattributes` holds `* text=auto`. Whether proptest parses a regression file checked out with CRLF
  endings is unverified; the line `**/proptest-regressions/** text eol=lf` removes the question.
- **Fixtures.** No fixture files. Byte-exact inputs are literals in the test. Configuration text, after D2, is built in
  code by the harness. If files become necessary, they go in `crates/rollcall/tests/invocation/fixtures/`, located
  through `env!("CARGO_MANIFEST_DIR")`.
- **Windows gating.** Windows-only tests sit in `#[cfg(windows)] mod windows`. Tests for other hosts, such as
  `binary_reports_unsupported_platform`, sit in `#[cfg(not(windows))]` modules. `#[cfg_attr(not(windows), ignore)]`
  is rejected for three reasons:
  - the bodies call `cfg(windows)` items and would not compile on Linux;
  - an ignored test counts against the release gate of Section 8.5;
  - `cargo test --workspace -- --ignored` (`AGENTS.md`) would run them on Linux.
- **Inspection on other hosts.** `raw` and `translate` are declared `#[cfg(any(windows, test))]`. On a non-Windows
  build without tests they have no caller. rustc reports an unused `pub(crate)` function as `dead_code` (executed),
  which fails the Linux clippy gate. Under `cfg(test)` they compile and run on every host.
- **SC-6.** Core contains no target-dependent `cfg`, and translation tests compile on every host. Both therefore run
  in all four required jobs.
- **Host-mutating reader test.** `[[test]] name = "reader_controlled"` with `required-features =
  ["host-mutation-tests"]` in `rollcall-inspection`. Its test also panics unless `ROLLCALL_HOST_MUTATION=1` is set,
  because `--all-features` enables every feature (AR-8). The `reader-controlled` job sets the variable, enables the
  feature, and runs clippy on that target, which `--all-targets` alone does not build.

### 10.8 Process isolation

**Defined term: self re-execution.**

- **Criterion.** A test starts `std::env::current_exe()` with the arguments `--exact <its own test path> --nocapture`,
  and sets `ROLLCALL_TEST_CHILD=<role>` and any other variable through `std::process::Command::env`. The same test
  function, seeing the marker, performs the child role. The parent asserts on the child's exit status and output, or
  kills it.
- **Scope.** `killed_appender_leaves_whole_observations` and `killed_backup_leaves_files_and_consumes_number`
  (persistence, `scenarios::interruption`), and the shell tests that need `TZ` or `USERPROFILE`
  (`invocation::windows`).
- **Rationale.** Three alternatives are worse:
  - Under edition 2024, `std::env::set_var` is `unsafe` (source: the Rust 2024 edition guide). Setting variables in
    the test process would put `unsafe` blocks in shell test code, against
    [§12.3](technical-proposal.md#123-rationale) item 4.
  - An `examples/` program has no `CARGO_BIN_EXE_*` path (source: The Cargo Book), and its location moves under
    `--target`.
  - One binary per test multiplies link steps.

### 10.9 Dependency-edge check

`workspace_dependency_graph_matches_section_12_2` lives in `crates/rollcall/tests/architecture.rs`. It runs
`env!("CARGO")` with `metadata --format-version 1 --no-deps --locked --offline --manifest-path` set to the workspace
manifest, found from `env!("CARGO_MANIFEST_DIR")`. Cargo sets `CARGO` for the crates it compiles and for `cargo test`
runs (source: The Cargo Book, "Environment variables"), which settles open question 8. The JSON is parsed with
`serde_json`, a new dev-dependency of `rollcall`. An `xtask` is rejected: it adds a member and does not run under
`cargo test`. The rules of Section 8.3 are extended with those below.

| Rule | Reason |
|------|--------|
| `workspace_members` are exactly `rollcall`, `rollcall-core`, `rollcall-inspection`, `rollcall-persistence` | `fuzz/` stays outside (Section 10.6) |
| Normal-kind workspace edges are exactly the five of §12.2. A dev-kind workspace edge is allowed only where a normal-kind edge has the same direction | Without the second clause, a dev edge from core to persistence would pass; §12.2: "The decision core depends on no other component" |
| The feature `test-util` of `rollcall-core` is requested only by dev-kind entries | Section 10.3, rule 3 |
| `rollcall-core`'s `test-util` lists only `dep:proptest`. `proptest` appears in a normal-kind entry only in `rollcall-core`, with `optional: true`. `proptest-state-machine`, `tempfile`, and `serde_json` appear in no normal-kind entry | Section 10.1, rule 4 |
| No file under `crates/rollcall-core/src/` contains a `cfg` predicate other than `test` and `feature = "test-util"` | Amended codebase-design §3.1 (Section 10.10). A text scan, so a predicate produced by a macro escapes it |

### 10.10 Amendments to codebase-design

These amendments were applied to [`codebase-design.md`](codebase-design.md) on 2026-12-11, in the change that added
this document.

| Section | Amendment |
|---------|-----------|
| §2 | Root manifest: `exclude = ["fuzz"]`; `[workspace.lints.rust]` declares `check-cfg = ['cfg(fuzzing)']`; `fuzz/` added to the layout |
| §3.1 | "contains no `cfg` attributes" becomes "contains no target-dependent `cfg` attribute; its only `cfg` predicates are `test` and `feature = "test-util"`"; module `test_util` added |
| §3.2 | `raw` and `translate`: compiled under `cfg(any(windows, test))` instead of "every host" |
| §3.3 | `pub(crate)` seams `Store::open_with_deadline`, `BackupSteps`, `record_view_with_hook`; `#[cfg(fuzzing)] pub mod fuzzing` |
| §3.4 | `HostEnvironment::new`; `Outcome` exposes the typed result; `tests/` holds `invocation/` and `architecture.rs` |
| §6 | Core row: "no target-dependent `cfg`"; inspection row: `raw` and `translate` under `cfg(any(windows, test))` |

### 10.11 Costs and open items

**Costs.**

- A new integration subject touches two files: the module and its `mod` line.
- Rule 1 of Section 10.3 is enforced by review only.
- Rot in the `fuzzing` wrappers is detected up to 24 h late until the compile check joins the Linux job.
- `serde_json` adds packages to `Cargo.lock`; the count is measured at S2.

**Open items.**

| Item | What settles it |
|------|-----------------|
| Whether `cargo fuzz` forwards `--locked` to Cargo for `fuzz/Cargo.lock` | The `cargo fuzz` documentation for the version the fuzz job installs |
| Link time per integration binary with bundled SQLite, per target | A measurement at S6 |
| Whether proptest accepts CRLF regression files | One run at S4 on Windows, or the `.gitattributes` line of Section 10.7 |
| The shape of `Outcome` (condition 3 of Section 10.4) | `rust-cli-engineer` |
| The default location of the configuration document (condition 4) | D2 and the proposal owner |

---

## 11. Objections

| ID   | Flaw | Basis | Premise | Consequence | Reversibility | Status |
|------|------|-------|---------|-------------|---------------|--------|
| T-1  | Branch protection on `main` requires three Windows contexts that `main`'s workflow does not define. `main`'s only job, the Linux job, is not required. | Verified: `gh api repos/…/branches/main/protection` (executed); `ci.yml:20–21` at `5fc3919`; pull request #4 `BLOCKED` (executed; cause inferred) | Protection as read on 2026-12-11 | Every pull request based on `main` other than #6 waits on checks that never report. Once #6 merges, no Linux job exists, because that branch's `ci.yml:25–34` has none, so SC-6's first clause goes unchecked (codebase-design objection 4). | Reversible | Open: merge the matrix and the Linux job together, and require all four |
| T-2  | The required test step can pass vacuously: with 0 tests today, and with `#[ignore]` scaffolds through S4–S7. | Verified: 0 tests in 3 runs (executed); `AGENTS.md:7–8`; `ci.yml:48` does not run ignored tests | Scaffolds are `#[ignore]`, as `AGENTS.md` describes | Green required checks assert no behavior. | Reversible | Open: Section 8.5 |
| T-3  | Persistence has no fault-injection or interleaving seam. The backup failure branches cannot be reached through the public API: `CopyFailed` cleanup, `CopyAndRemovalFailed`, `ArtifactUnconfirmed`, `ReservationNotConfirmed`, and `Release`. Neither can the pinned-path window, nor a deterministic test of §9.2 item 3. | Inferred: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) runs the backup steps in one function, and [§4](codebase-design.md#4-seams-between-the-core-and-inputoutput) lists no persistence seam; `VACUUM INTO` and `integrity_check` cannot be made to fail from outside on demand | No test-only hook is added | The branches that implement "remove that file and no other" ship untested. A defect there deletes a file Rollcall did not create (O-3: irreversible). | Reversible | Resolved in design (Section 10.5): `pub(crate)` trait `BackupSteps` and `record_view_with_hook`, both on the production path |
| T-4  | The 10,000 ms invocation deadline is a constant with no override. | Inferred from [store-design §7.2](store-design.md#72-bounded-wait-d12) ("a persistence constant") | Tests reach the deadline through the public API | Each of the 4 deadline-reaching tests of Section 5.3 waits at least 10,000 ms, and up to about 11,000 ms by the measured overshoot: about 44 s in all instead of about 13 s with $D = 3{,}000$ ms (inferred). The alternative is fewer contention tests. | Reversible | Resolved in design (Section 10.5): `pub(crate) Store::open_with_deadline` |
| T-5  | No operation decodes a stored snapshot or profile. SC-1 over stored records, and the decode-time T checks of I10, I12, and I13, run only in tests. The strict decoder has never been executed. | Verified: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) public surface; [store-design §4.4](store-design.md#44-canonical-encodings) ("the strict decoder has not been executed"); O-4 | Q-2 is deferred | A codec defect that writes bytes the decoder rejects, or decodes differently, stays invisible in the field until an audit reads permanent records. | Costly to reverse (append-only records) | Mitigated by P-1 over appended sequences, by P-2 and P-3, and by F-1. Whether to add a verify operation is open for the proposal owner (Q-2) |
| T-6  | The translation of an empty search-list text, and of consecutive spaces, is unspecified. "Reports every value, including empty" and "space split" admit at least two outputs. The translation carries no version. | Inferred: [§6.1](technical-proposal.md#61-from-the-host-to-suffix-candidates); [§13.1](technical-proposal.md#131-network-sources-and-their-translation) ("no other separator was observed"); [codebase-design §3.2](codebase-design.md#32-rollcall-inspection) | A Windows report contains `""` or a doubled space | The test oracle is undefined. Snapshots stored by two plausible implementations differ permanently, and a later correction changes new snapshots without any recorded marker. | Costly to reverse (append-only records) | Open, for the proposal owner |
| T-7  | The pre-open header check runs before SQLite recovers a hot rollback journal, including after an interrupted creation transaction. | Inferred: [store-design §5.1](store-design.md#51-open-sequence) steps 2 and 6; creation runs in rollback mode; a power loss can persist pages out of order | A power loss during creation leaves a file of 100 bytes or more whose bytes 68–71 are not `ROLL`, beside a hot journal | That store is refused as `NotARollcallStore` on every later open, although it holds no records. The user must delete it. | Reversible (no records exist) | Open, for `rust-sqlite-engineer`; recorded as store-design question 10. Test: `open_after_interrupted_creation`, with a fabricated file and journal |
| T-8  | The rules of the dependency-edge check do not specify direct versus transitive dependencies, or dev-dependencies. | Verified: `windows-sys` is transitive through `clap` today (`cargo tree -i`, executed); [codebase-design §10](codebase-design.md#10-scaffolding-order) S2 | The check is written from the prose | A full-graph `windows-sys` rule fails at S2. A direct-only rule silent on dev-dependencies admits `rusqlite` in the shell's tests. | Reversible | Proposed in Section 8.3 |
| T-9  | `AGENTS.md` Build and Test omit `--locked`, while CI and the hook use it. | Verified: `AGENTS.md:5–6`; `ci.yml:45,48`; `.githooks/pre-commit:15–16` | A developer follows `AGENTS.md` | A local run may rewrite `Cargo.lock` and pass where CI fails. | Reversible | Resolved: `AGENTS.md` Build and Test carry `--locked` |
| T-10 | No job runs x64 natively on Windows 11. x64 on Windows 11 runs only under emulation, and native x64 runs on Server 2025. | Verified: `origin/ci/windows-matrix` `ci.yml:26–34`; A-4 | SC-6 allows emulation with disclosure | A-4 stays an assumption, and a native-x64-only reader defect is not caught. | Reversible | Accepted under SC-6. Whether a hosted Windows 11 x64 image exists is open question 7 |
| T-11 | The public API does not expose stored evidence or the backup reservation. "An operation marked read never changes its records" can therefore be proved only by a file-byte comparison, whose premise is unverified. | Inferred: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) public surface; WAL checkpoint on close ([store-design §8](store-design.md#8-durability)) | A read-only open leaves the main file's bytes unchanged after close | If the premise fails, the least-access test of Section 5.4 can show records only through headers, corrections, and holidays. | Reversible | Open question 9 |
| T-12 | `.gitignore` does not ignore `*.sqlite3`, the store's file extension (D11). | Verified: `.gitignore:27–35` | A developer sets the store directory inside the clone | A store holding location history (R-3) can be committed. | Costly to reverse (published history) | Open |
| T-13 | Fuzz targets F-1 and F-2 need entry points that are private: the codec module is private. (F-5 is removed and F-3 uses the public API, Section 4.8.5.) | Verified: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) ("`codec` (private)") | Fuzz targets live in a separate crate | The decoder, whose injectivity carries run-length deduplication, cannot be fuzzed. | Reversible | Resolved in design (Section 10.6): `#[cfg(fuzzing)] #[doc(hidden)] pub mod fuzzing` of wrapper functions; a `pub use` of the `pub(crate)` codec items fails with E0364 (executed) |
| PT-1 | P-3 as drafted named the wrong defect. Deduplication merging distinct snapshots requires a non-injective encoder, which P-2 detects; P-3 detects decoder leniency. Over arbitrary bytes it is vacuous: the shortest decodable input, `01 00`, occurs with probability $2^{-16}$ among 2-byte strings. | Inferred from the definitions; [store-design §4.4](store-design.md#44-canonical-encodings) states encoder injectivity and decoder strictness together | P-3 is implemented as drafted | The rejection limit aborts the test, or it passes having checked about 0 decodable inputs | Reversible | Resolved: P-3 mutates valid encodings (Section 4.8.1) |
| PT-2 | P-1 as drafted used `classify` as its oracle, appended one snapshot per case, and did not control the office share. | Inferred: the draft's P-1 row; [store-design §4.5](store-design.md#45-why-one-blob-per-snapshot-and-run-length-deduplication) | No constructed-match strategy | The SC-1 test passes while provenance and deduplication paths are never exercised | Costly to reverse (append-only records) | Resolved: P-1 over sequences of up to 24 appends; S-1 office share 30%–70% |
| PT-3 | `classify_is_deterministic` cannot fail for a pure function, and the SC-1 row cited P-1 for two different tests. | Verified: Section 4.1, SC-1 row, in the draft of 2026-12-11 | — | One test asserts no behavior | Reversible | Resolved: test removed (Section 4.8.4) |
| PT-4 | The I6 row cited P-5; the local-date property is P-4. | Verified: Sections 4.2 and 4.8 of the draft of 2026-12-11 | — | Traceability points at the classification property | Reversible | Resolved |
| PT-5 | P-6 and P-7 sampled domains that can be enumerated: 2,601 qualification rows and 40,000 quarters. | Inferred from the domain sizes | — | Boundary cases are reached only by chance | Reversible | Resolved: exhaustive tables (Section 4.8.4), timed on the emulated x64 job |
| PT-6 | P-8's first clause was satisfied by reporting nothing, and its second checked only the reported numbers, not that every regression is reported. | Verified: the P-8 row of the draft of 2026-12-11 | — | A function that misses regressions passes | Reversible | Resolved: P-8 is a complete existential model |
| PT-7 | P-9 checked injectivity on random pairs, which almost never form a near-collision, and the artifact name's format and instant resolution are unspecified. | Verified: [codebase-design §3.1](codebase-design.md#31-rollcall-core) names `artifact_file_name` only; [§8](technical-proposal.md#8-time-model) | — | A concatenation of seq and time without a separator passes | Reversible | Narrowed: P-9 (a)–(c) adopted; injectivity in the instant awaits question 17 |
| PT-8 | The DDL CHECKs `length(reason) >= 1` and `length(pattern_text) >= 1` reject nonempty text that begins with U+0000, which the core constructors accept. | Verified: executed on SQLite 3.47.1 (Section 13); SQLite documents that `length(X)` counts characters "prior to the first NUL character" (source); not executed on 3.55.0; [store-design §4.1](store-design.md#41-tables-and-index) | U+0000 is valid in a reason (I15) and in a pattern (§2.4) | A set-correction with such a reason fails with a store error; a configured pattern beginning with U+0000 makes every sample fail to store its profile | Reversible | Open: question 18; recorded as store-design O-5 and question 9; tests `ddl_and_core_agree_on_*_beginning_with_u0000` (Section 4.2) |
| PT-9 | No property covered matching rules v1, and F-3's drafted oracle was weak. | Verified: Section 4.8 of the draft of 2026-12-11; [codebase-design §3.1](codebase-design.md#31-rollcall-core) ("frozen once a release stores observations") | v1 stores observations | A folding or boundary defect becomes permanent verdicts ([§6.3](technical-proposal.md#63-fixed-verdicts)) | Costly to reverse (append-only records) | Resolved: P-13; F-3 rescoped to a no-panic target (Section 4.8.5) |
| PT-10 | P-4's oracle did not state floor or truncation, and no property checked the floor convention. | Verified: the P-4 row of the draft of 2026-12-11; [store-design §4.3](store-design.md#43-encoding-decisions) | Truncation is used | Instants with negative fractional seconds receive the wrong local date at midnight, stored permanently | Costly to reverse (append-only records) | Resolved: P-4, P-14 |
| PT-11 | F-5 and F-3 repeated property coverage at the cost of nightly runs and an entry point. | Inferred: [codebase-design §3.2](codebase-design.md#32-rollcall-inspection) (`translate(RawReport)`) | — | 600 s per day and T-13's re-export, with no added coverage | Reversible | Narrowed: accepted for F-5, which is removed. Rejected for F-3: its candidates are assigned by whichever network the host joins ([§13.1](technical-proposal.md#131-network-sources-and-their-translation), [§15.2](technical-proposal.md#152-retained-data)), S-1 bounds classification `OsText` at 8 units, and F-3 reaches `classify` through the public API, with no entry point of T-13, at 300 s per day |
| PT-12 | `PROPTEST_CASES` scales only the default case count, not a count written in source. | Source: proptest 1.12.0 `Config` documentation; the explicit-value case is inferred | Counts are written as literals | The planned deep run changes nothing | Reversible | Resolved: counts are multiples of $N_0$ (Section 4.8.3) |
| PT-13 | No property covered how reports add up per date (§7.3 "at most once"; future dates count). | Inferred: Section 4.6 lists examples only | — | Double counting a holiday that also has a correction passes the 27-row SC-3 table | Reversible | Resolved: P-15 |
| PT-14 | P-12 varied only the snapshot, but wiring divergence depends on the profile, and the test is blocked on D2. | Verified: the P-12 row of the draft of 2026-12-11; question 1 | — | Divergent admission handling is missed | Reversible | Resolved in design: P-12 varies both; still blocked on D2 |
| PT-15 | The rescoped F-3 sets no libFuzzer `-max_len`. With an empty corpus libFuzzer limits inputs to 4,096 bytes, while one `OsText` of 4,096 code units needs at least 8,192 bytes. | Source: libFuzzer documentation of `-max_len` (recalled, not re-fetched); the size follows from 2 bytes per code unit | F-3 runs with libFuzzer defaults and an empty corpus | F-3 never generates the long values it was rescoped to cover, and its 300 s per day tests only the region S-1 already samples | Reversible | Resolved: `-max_len=65536` and 16 long seeds (Section 8.8); F-3 decodes a documented byte layout instead of `arbitrary`, so the seeds can be constructed (Section 4.8.5) |
| AR-1 | The drafted Section 10 puts each environment-variable test in its own binary. That needs `std::env::set_var`, which is `unsafe` under edition 2024. | Verified: `Cargo.toml:16` `edition = "2024"`; Rust 2024 edition guide (source, not re-fetched) | Tests set the variable in their own process | `unsafe` blocks in shell test code, against §12.3 item 4; one more linked binary per test | Reversible | Resolved: self re-execution (10.8) |
| AR-2 | codebase-design says core "contains no `cfg` attributes". L1 tests in core are `#[cfg(test)]`, and `test_util` is `cfg(any(test, feature))`. | Verified: codebase-design.md:79 and §6 core row; the draft of 2026-12-11 | The sentence is read literally | Either the design statement is false or core cannot have unit tests; a reviewer applying it literally blocks S4 | Reversible | Resolved: codebase-design §3.1 and §6 amended (Section 10.10) |
| AR-3 | `raw` and `translate` have no caller on non-Windows, non-test builds and raise `dead_code`. The Linux clippy gate fails. | Verified: executed (rustc 1.100.0 warns on an unused `pub(crate)` fn); codebase-design.md:162–164; `ci.yml:37` `-D warnings` | `translate` is called only by `cfg(windows)` `inspect` | The Linux job fails from S5 onward, or someone adds a blanket `allow` | Reversible | Resolved by `cfg(any(windows, test))` (Section 10.7; codebase-design §3.2 amended) |
| AR-4 | T-13's "`#[cfg(fuzzing)] pub` re-exports" does not compile for `pub(crate)` codec items. An undeclared `cfg(fuzzing)` warns under `-D warnings`. No required gate compiles the cfg. | Verified: executed, E0364 and `unexpected_cfgs` | T-13 is implemented as worded | Codec visibility is raised to `pub` to make re-export legal; or the clippy gate fails; or the entry point rots unseen | Reversible | Resolved: wrappers, check-cfg, compile check in the fuzz job (10.6) |
| AR-5 | The drafted Section 10's alternative, a dev-only `rollcall-test-support` crate, cannot serve core's own L1 properties. | Verified: executed, E0308 "expected `Thing`, found `core_x::Thing`" | Core properties stay at L1 as Section 4.8.1 assigns | P-4, P-5, P-7, P-9 and P-15 must move to L2 (which changes the agreed plan and needs every item they touch to be public), or the strategies are copied | Reversible | Alternative rejected (10.3) |
| AR-6 | `test-util` is on for every target of a command that builds dev targets, including the `rollcall` binary that L5 runs. L5's binary has a different feature set from the release binary. | Verified: executed, `cargo build --workspace --all-targets` compiled core once with `feature="test-util"`; `--release -p` and `--release --workspace` without it | `test_util` changes an existing item's behavior | L5 passes on a binary that behaves differently from the shipped one | Reversible | Accepted with the additivity rule (10.3 rule 2) and the edge rule (10.9) |
| AR-7 | Inside `rollcall-core`, `test_util` can reach `pub(crate)` items. Nothing in the compiler confines builders to the public fallible constructors. | Inferred from Rust privacy: a module sees its own crate's `pub(crate)` items | A builder bypasses a constructor | Strategies produce values production code cannot create; persistence tests pass on impossible records or miss rejections | Reversible | Accepted; review rule (10.3 rule 1) |
| AR-8 | `reader_controlled` is gated only by a feature. `--all-features` (a developer's `cargo test --workspace --all-features`, cargo-hack) enables it. | Inferred from the meaning of `--all-features` in The Cargo Book (source, not re-fetched); the draft of 2026-12-11 | A developer runs `--all-features` on a Windows computer | The host's DNS suffix settings change on a development computer, which Section 5.2 forbids | Reversible (settings can be restored; the procedure is unstated) | Resolved: runtime guard `ROLLCALL_HOST_MUTATION=1` (10.7) |
| AR-9 | The drafted Section 10's `examples/` child helper has no `CARGO_BIN_EXE_*` path. | Verified: The Cargo Book, "only set when building an integration test or benchmark" for binary targets | The helper is an example | The test guesses `target/[<triple>/]debug/examples/…`, which breaks under CI's `--target` | Reversible | Rejected in favor of self re-execution (10.8) |
| AR-10 | `run()` is sufficient for L4 only if `HostEnvironment` has a public constructor, `Outcome` exposes the typed `InvocationError`, and the configuration document's location comes only from `args` and `HostEnvironment`. None of the three is stated. | Verified: codebase-design.md:206, :209; the draft of 2026-12-11; technical-proposal.md:805, :1056 | Any of the three is decided otherwise | The `InspectionFailed { observation: Some(n), .. }` assertions and least-access tests cannot be written as Section 5.4 specifies | Reversible before S7; costly after | Narrowed: codebase-design §3.4 amended with `HostEnvironment::new` and a typed `Outcome` (Section 10.10); the rest of `Outcome`'s shape belongs to `rust-cli-engineer`; the default location to D2 |
| AR-11 | The edge-check rules in Section 8.3 say nothing about dev-kind workspace edges, feature requests, or membership. | Inferred from the draft of 2026-12-11 | Rules are checked on normal-kind edges only | A dev edge core→persistence, a normal-kind request for `test-util`, or `fuzz` as a member merges unflagged | Reversible | Resolved: rules in 10.9 |
| AR-12 | Section 4.8.3 gives the regression location for L1 only. P-12 (L4) writes elsewhere. | Inferred from proptest's `SourceParallel` documentation (source) | The default persistence is kept | P-12's seeds land in `crates/rollcall/tests/proptest-regressions/` unnoticed and may go uncommitted | Reversible | Resolved: Sections 4.8.3 and 10.7 |
| AR-13 | Section 8.5 expects "Windows-only binaries", which this placement does not create. | Verified: the draft of 2026-12-11 | L6 lives in `cfg(windows)` modules | The guard checks for binaries that never exist, or passes without checking Windows tests | Reversible | Resolved: Section 8.5 |
| AR-14 | T-3 suggests a `#[cfg(test)]` hook trait. | Inferred: with `cfg(test)`, the production instantiation is compiled only in non-test builds | The hook is cfg-gated | Tests exercise a different backup function from the release build | Reversible | Rejected: `pub(crate)` generic on the production path (10.5) |

**The strongest objection to this plan.** "It specifies tests for code that does not exist, against four undecided
decisions, and it asks for seams that complicate the design for the sake of tests."

The answer has three parts:

1. The plan names each blocked test and its blocking decision instead of guessing at an oracle.
2. The two seams it asks for (T-3, T-4) are `pub(crate)`, on the production path, and change no public API
   (Section 10.5). The branches T-3 exposes decide whether Rollcall deletes a file it did not create.
3. Without T-4, the same tests cost about 31 s more per job (inferred). That figure is the difference between the
   two totals in T-4.

---

## 12. Open questions

| #  | Question                                                                                                                                   | What would settle it                                    | Blocks                                          |
|----|--------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------|-------------------------------------------------|
| 1  | The format of the configuration document (D2)                                                                                             | Decision D2                                             | `config_*`, F-4, the shell fixture builder      |
| 2  | Profile-reference syntax and ambiguous path forms (D6)                                                                                    | Decision D6                                             | Part of `paths_*`                                |
| 3  | Treatment of `TZ` (D16)                                                                                                                    | Decision D16                                            | System-clock tests                              |
| 4  | The definition of whitespace in patterns (D19)                                                                                            | Decision D19                                            | Part of the pattern table                        |
| 5  | Translation of `""` and doubled spaces (T-6)                                                                                               | The proposal owner                                       | `translate_empty_and_double_space`, P-10        |
| 6  | Is contention during the reservation `StoreError::Contention` or `BackupError::ReservationNotConfirmed`?                                  | `rust-sqlite-engineer`                                  | The reservation-failure test                    |
| 7  | Does a hosted Windows 11 x64 runner image exist?                                                                                           | The hosted-runner image list                            | T-10                                            |
| 8  | Is `CARGO` set in the test process environment by `cargo test`?                                                                           | Resolved: yes, and at compile time (source: The Cargo Book; Section 10.9) | —                                               |
| 9  | Does a read-only invocation leave `rollcall.sqlite3` byte-identical after close?                                                          | `read_only_invocation_leaves_store_file_unchanged` at S6 | One proof in the least-access test (T-11)       |
| 10 | Placement of shared fixtures and seams                                                                                                    | Resolved: Section 10 (`rust-architect`, 2026-12-11)     | —                                               |
| 11 | Does `Swatinem/rust-cache` key on the toolchain and `Cargo.lock`, as the matrix assumes?                                                  | That action's documentation for the pinned SHA          | Cache correctness                                |
| 12 | Build time of the bundled SQLite C source and debug-mode persistence test time, per target                                                | A measurement at S6                                     | Section 8.10                                    |
| 13 | Is the Linux job required (O1)?                                                                                                           | Decision O1                                             | Section 8.1, T-1                                |
| 14 | Property generators, case counts, and oracles for P-1 to P-15                                                                             | Resolved: Section 4.8 (`rust-property-tester`, 2026-12-11) | —                                               |
| 15 | Command-line contract: exit-status values and output                                                                                      | `rust-cli-engineer`                                     | L5 assertions beyond success or failure         |
| 16 | Soundness testing of `reader`'s `unsafe` code                                                                                             | `rust-unsafe-engineer`                                  | None in this plan                                |
| 17 | Format of `artifact_file_name`, and the resolution at which it carries the instant                                                        | Proposal owner (§8) or `rust-architect`                 | P-9, injectivity in the instant (PT-7)           |
| 18 | Is U+0000 valid in a correction reason and in a pattern? The DDL `length()` CHECKs reject text that begins with it (PT-8)                 | `rust-sqlite-engineer` with the proposal owner           | U+0000 in S-2 and S-7; `ddl_and_core_agree_on_*_beginning_with_u0000` |

---

## 13. Method and evidence

**Preparation.** `rust-test-strategist` prepared this document from the three design documents at `5fc3919`. Its
measurements were taken in a worktree at `f47cddb` (`main`). Outside `docs/` and `.claude/`, `git diff --stat f47cddb
5fc3919` lists no file, so those measurements apply to `5fc3919`.

**Property review.** `rust-property-tester` revised Section 4.8 on 2026-12-11 in a worktree at `f47cddb`. Executed:
on SQLite 3.47.1 (Python's bundled copy), `CHECK (length(r) >= 1)` in a `STRICT` table rejected `'\x00'` and
`'\x00abc'` and accepted `'a\x00b'`, whose `length` was 1. The pinned SQLite 3.55.0 was not available on the host.
`rust-test-strategist` ruled on that review the same day. It kept F-3, rescoped (PT-11 and PT-15), took the source of
P-7's oracle from §5.2, and moved the deep property run into its own job. `rust-property-tester` accepted those
rulings.

**Placement review.** `rust-architect` settled Section 10 on 2026-12-11 from a worktree at `f47cddb`, reading the
documents in the checkout at `5fc3919`. Cargo and rustc behavior was executed in a scratch workspace outside the
repository with rustc and Cargo 1.100.0, edition 2024, `resolver = "3"`, path dependencies only. The amendments of
Section 10.10 were applied to codebase-design in the same change as this document.

**Labels.**

| Label        | Meaning                                                                                                    |
|--------------|------------------------------------------------------------------------------------------------------------|
| **executed** | A command run for this document, with its output read                                                      |
| **measured** | Executed and quantified, with its conditions stated                                                        |
| **source**   | Read from a tracked file, a cited branch, or a design document                                             |
| **inferred** | Derived from other facts, with the inference stated                                                        |

**Host.** Windows 11 Home 10.0.26300, rustc 1.100.0 (`0ef1bc386 2026-11-09`), cargo 1.100.0.

**Commands.**

- `cargo test --workspace --locked -- --list`
- `cargo test --workspace --locked`, 3 runs, timed
- `cargo tree --locked -i windows-sys --target x86_64-pc-windows-msvc -e normal`
- `cargo <tool> --version` for nextest, llvm-cov, mutants, hack, and fuzz
- `rustup toolchain list`
- `rustup component list --installed`
- `gh api repos/{owner}/{repo}/rulesets`, which returned an empty list
- `gh api repos/{owner}/{repo}/branches/main/protection`
- `gh run list`
- `gh run view`, for runs 48841737393 and 45204228064
- `gh pr list --state all`
- `git show` of the workflows on `origin/ci/windows-matrix` and `ci/windows-platform-probe`

Each `cargo` command ran with `RUSTUP_AUTO_INSTALL=0`. No tool or component was installed. No measurement of the
planned suite exists, because its code does not exist.
