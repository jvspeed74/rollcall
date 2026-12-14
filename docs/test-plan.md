# Rollcall: Test Plan

| ---        | ---                                                                                                                                              |
|------------|--------------------------------------------------------------------------------------------------------------------------------------------------|
| **Status** | Approved                                                                                                                                          |
| **Date**   | 2026-12-13                                                                                                                                       |
| **Basis**  | [`technical-proposal.md`](technical-proposal.md), [`codebase-design.md`](codebase-design.md), and [`store-design.md`](store-design.md) |
| **Scope**  | Test levels, traceability, per-crate tests, test doubles, continuous integration, and ordering against the scaffolding steps and slices       |

The technical proposal defers "the testing strategy" to detailed design
([§19](technical-proposal.md#19-deferred-to-detailed-design)). This document supplies it. It is written for the
implementer of the slices ([codebase-design §10](codebase-design.md#10-scaffolding-order)). It says which
tests to write, at which level, in which crate, on which hosts, and what each test proves. It restates the three design
documents only where a test needs the detail.

**References.** "§N" cites a section of the technical proposal. "codebase-design §N" and "store-design §N" cite those
documents. "Section N" cites a section of this document. S1–S3, the slice names, O1, and D1–D20 come from
codebase-design. I1–I19 and O-1 to O-5 come from store-design. SC-n, A-n, R-n, and Q-n come from the proposal. T-n,
PT-n, and AR-n are this document's objections (Section 11; PT-n concern properties, AR-n placement), P-n its properties
and S-n their strategies (Section 4.8), and F-n its fuzz targets (Section 4.9).

**Evidence.** Factual claims carry the store-design labels **executed**, **measured**, **source**, and **inferred**,
defined in Section 13. Section 2 records the repository at the basis date, 2026-12-11, when no Rollcall domain code
existed. Every statement about the run time of the planned suite is therefore an estimate or an inference, never a
measurement.

---

## 1. Summary

**Defined term: keep criterion.**

- **Criterion.** A test or practice is in this plan when the compiler, the types, or an existing lint does not already
  prevent the defect it catches, that defect is reachable from inputs the program can receive, and the defect would do
  one of these:
  - **(a)** change what the user sees;
  - **(b)** write wrong data into the append-only records;
  - **(b′)** fail to write a record that should be written;
  - **(c)** destroy a file Rollcall did not create, or change the host's settings.

  Among tests that catch the same defect, the cheapest is kept.
- **Scope.** Every test, CI job, and testing practice in this document.
- **Rationale.** Rollcall has one developer and one user. Checks whose value lies in coordinating many authors, such as
  rules about which crate may name which dependency, are left to review. Records cannot be repaired after they are
  written, so tests that protect them are kept even when no operation exposes their subject directly. A test that
  fails the criterion and has a stated condition under which it would pass is listed in Section 4.9 with that
  condition.

**The plan at a glance.**

- **Levels.** The plan uses seven test levels (Section 3). Every rule that reaches a conclusion is tested at unit level
  in `rollcall-core` on every host, except the comparisons of resolved directories. The store is tested against real
  SQLite in a temporary directory, with no double. The eleven operations are tested end to end through `rollcall::run()`
  with a fixed clock and a fake network. A test that needs a directory to resolve passes only on Windows (Section 3).
  Windows-only tests cover three things: the network reader, the system clock and environment sources, and the
  composition root.
- **Traceability.** Section 4 maps each of the following to named tests: SC-1 to SC-6, I1 to I19, the record
  guarantees of §9.2, the backup guarantees of §9.4, the failure principles of §14, and the eleven operations of
  §5. Four items are exhaustive tables rather than properties: SC-3's 27 combinations, daily qualification over counts
  up to 16, the 40,000 quarters of 0000–9999, and the ISO text of all 3,652,425 dates of I19's range (Section 4.8.4).
- **Runner.** `cargo test`, the command that `AGENTS.md`, the pre-commit hook, and CI already use. The release gate of
  Section 8.5 is checked by hand.
- **CI.** Three required jobs, all on Windows (O1), and no other job:
  - Windows ARM64, native;
  - Windows x64, emulated on ARM64;
  - Windows Server 2025 x64, native.

  The dependency-edge check runs as an ordinary test from S2. Mutation testing runs once on the developer's computer
  per decision module, at the end of the slice that completes it (Section 8.7). Coverage runs once on the developer's
  computer at the end of the Backup slice (Section 8.6).
- **Seams added for tests.** Section 10.5 adds two `pub(crate)` seams the designs lacked, both on the production path:
  - fault injection into backup steps, without which the "remove that file and no other" branches cannot be reached
    (T-3);
  - an override of the 10,000 ms invocation deadline, without which each deadline test costs at least 10 s (T-4).
- **Blocked tests.** These tests cannot be written until a decision is made:
  - pattern-whitespace tests, blocked on D19;
  - translation of empty or doubled separators in a search list, blocked on T-6;
  - U+0000 at the start of a correction reason or a pattern, blocked on question 18 (PT-7).
- **Deferred tests.** Section 4.9 lists each test that is not written, with the condition under which it is added.

---

## 2. Repository state at the basis

The rows below record the repository on 2026-12-11.

| Item                       | State                                                                                                                                                                                         | Basis                                                       |
|----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------|
| Workspace                  | One package, `rollcall`, at the root; `src/main.rs` prints `Hello, world!`. No `crates/`, `tests/`, `examples/`, `benches/`, or `fuzz/` directory                                             | executed: `git ls-tree -r HEAD`                          |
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
| Hook and agent commands    | `.githooks/pre-commit` runs fmt, clippy, doc, build, and test with `--locked`. `AGENTS.md` lists Build and Test with `--locked`, and runs scaffolded tests with `-- --ignored`   | source                                                      |

---

## 3. Test levels

**Defined term: host requirement.**

- **Criterion.** A test is **any host** when it is not gated on the target. A test is **Windows** when it is compiled
  only under `cfg(windows)` or depends on a Windows facility.
- **Scope.** Every test in this plan.
- **Rationale.** The label records which tests every target compiles. CI runs every test on the three Windows targets of
  Section 8.1 only (O1).

An **any host** test that needs a directory to resolve passes only on Windows. `paths` accepts only Windows absolute
paths and joins with the target's separator
([codebase-design §3.1](codebase-design.md#31-rollcall-core)), so elsewhere a temporary directory is rejected and a
joined path differs. This covers the resolved-directory comparisons of `paths_*` and `config_*`, every test that opens a
store, and every `run()` test that goes past the reading of the configuration.

| Level                          | Definition in this workspace                                                                                       | Sees                                                    | Crates                                    |
|--------------------------------|--------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------|-------------------------------------------|
| L1 Unit                        | `#[cfg(test)] mod tests` inside a module                                                                           | Private and `pub(crate)` items                          | all four                                  |
| L2 Crate integration           | One integration binary per crate, `crates/<crate>/tests/<name>/main.rs` (Section 10.2)                                                    | The public API only                                     | core, persistence, shell                  |
| L3 Doc test                    | An example in a `///` comment on a public item, run by `cargo test`. Written where an example helps a reader; not required | The public API                                          | core, persistence, shell                  |
| L4 Shell end to end            | `rollcall::run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource)` with `FixedClock`, `FakeNetwork`, a real store in a temporary directory, and a constructed `HostEnvironment` | Every stage of [§10.2](technical-proposal.md#102-order-of-work) except the system sources | shell                                     |
| L5 Binary end to end           | The built `rollcall` executable (`env!("CARGO_BIN_EXE_rollcall")`), run as a child process                        | Exit status and the composition root in `main.rs`       | shell                                     |
| L6 Windows-only                | A test at L1, L2, or L5 under `#[cfg(windows)]`                                                                    | Real Windows facilities                                 | inspection, shell                         |
| L7 Property                    | A test at L1 or L2 whose inputs are generated; designed by `rust-property-tester`                                 | As its host level                                       | core, persistence                         |

No fuzz level exists. Fuzz targets are deferred (Section 4.9).

Two consequences of the crate design follow:

- `rollcall-inspection` has no L2 tests on non-Windows hosts. Its only public function, `inspect`, is `cfg(windows)`
  ([codebase-design §3.2](codebase-design.md#32-rollcall-inspection)), and `translate` is `pub(crate)`, so translation
  is tested at L1.
- `rollcall-persistence` keeps the codec, the deadline, and the backup steps private. Tests that need them are L1 tests
  inside the crate.

The command-line contract is out of scope here and belongs to `rust-cli-engineer`. It covers the text written to the
output streams and the exit-status values ([§19](technical-proposal.md#19-deferred-to-detailed-design)). L5 asserts
only that an invocation succeeded or failed.

---

## 4. Traceability

**Kind:** **E** is example-based, **X** is an exhaustive table, **P** is property-based (L7).
**Host:** "any" or "Win", as defined in Section 3. Test names are proposals; Section 5 gives inputs for the
non-obvious ones. A cell that names no test states why none is written, or points to Section 4.9.

### 4.1 Success criteria ([§3.4](technical-proposal.md#34-success-criteria))

| ID   | Test(s)                                                                                                                                                                                         | Level  | Crate        | Host | Kind  |
|------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|--------------|------|-------|
| SC-1 | `stored_observations_replay_to_recorded_provenance`, which appends a fixed sequence, decodes each stored snapshot and profile through the codec, reclassifies, and compares (Section 5.3); `snapshot_codec_round_trips` (P-2); `classification_is_first_admissible_match` (P-5) | L1     | core; persistence | any  | E, P  |
| SC-2 | `sample_and_diagnose_agree_on_verdict_and_provenance`, the same `FakeNetwork` snapshot fed to both operations, over the classification table of Section 5.1                                   | L4     | shell        | any  | E     |
| SC-3 | `effective_attendance_all_27_combinations`                                                                                                                                                     | L1     | core         | any  | X     |
| SC-4 | `backup_artifact_is_standalone` (Section 5.3)                                                                                                                                                  | L1     | persistence  | any  | E     |
| SC-5 | `failed_backup_consumes_its_number`; `backup_refuses_existing_destination_and_leaves_it_untouched`, whose next backup receives number 2                                                       | L1, L2 | persistence  | any  | E     |
| SC-6 | Not a test: the job matrix of Section 8.1. Each job's name states native or emulated execution, as §13 requires                                                                              | CI     | —            | —    | —     |

### 4.2 Store invariants ([store-design §3.3](store-design.md#33-invariants-and-their-enforcement))

Each **D** test runs the violating statement through a raw `rusqlite` connection opened by the test inside
`rollcall-persistence`, the only crate that depends on `rusqlite`
([codebase-design §3.3](codebase-design.md#33-rollcall-persistence)). Each **T** test calls the core constructor. The
**D** tests form one table-driven test (Section 5.3).

| ID  | T or R test(s)                                                                                                                                                                                                 | D test(s)                                                                                                                                                                                                      | Crate             | Host | Kind |
|-----|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------|------|------|
| I1  | `observation_number_rejects_zero`                                                                                                                                                                              | `ddl_rejects_observation_number_zero`, `ddl_rejects_duplicate_observation_number`                                                                                                                              | core; persistence | any  | E    |
| I2  | `append_assigns_strictly_increasing_numbers`                                                                                                                                                                   | `trigger_rejects_observation_number_not_above_max`                                                                                                                                                             | persistence       | any  | E    |
| I3  | —                                                                                                                                                                                                              | `triggers_reject_update_delete_and_replace`, over 5 tables × {`UPDATE`, `DELETE`, `INSERT OR REPLACE`}; `open_detects_dropped_trigger` (`IncompatibleStructure`)                                               | persistence       | any  | X    |
| I4  | —: `jiff::tz::Offset` cannot represent ±93,600 s                                                                                                                                                               | `ddl_rejects_offset_93600`                                                                                                                                                                                     | persistence       | any  | E    |
| I5  | — (Section 4.9)                                                                                                                                                                                                | `ddl_rejects_captured_second_outside_range`                                                                                                                                                                    | persistence       | any  | E    |
| I6  | `local_date_west_of_utc_crosses_midnight`, `local_date_east_of_utc`; `record_view_rejects_disagreeing_local_date`                                                                                              | — (T only, by design)                                                                                                                                                                                          | core; persistence | any  | E    |
| I7  | — (`Evidence` is an enum of the two cases)                                                                                                                                                                     | `ddl_rejects_snapshot_and_failure_together`, `ddl_rejects_neither_snapshot_nor_failure`                                                                                                                        | persistence       | any  | E    |
| I8  | — (decoder; Section 4.9)                                                                                                                                                                                       | `trigger_rejects_gap_in_pattern_positions`, `trigger_rejects_gap_in_exclusion_positions`                                                                                                                       | persistence       | any  | E    |
| I9  | `new_observation_rejects_partial_provenance`, `new_observation_rejects_provenance_on_failure`                                                                                                                  | `ddl_rejects_partial_matched_positions`, `ddl_rejects_match_without_snapshot`                                                                                                                                  | core; persistence | any  | E    |
| I10 | `new_observation_rejects_provenance_outside_snapshot`                                                                                                                                                          | — (BLOB is opaque; O-4)                                                                                                                                                                                        | core              | any  | E    |
| I11 | —                                                                                                                                                                                                              | `ddl_rejects_matched_pattern_outside_profile` (composite foreign key)                                                                                                                                          | persistence       | any  | E    |
| I12 | Same as SC-1                                                                                                                                                                                                   | —                                                                                                                                                                                                              | core; persistence | any  | E, P |
| I13 | — (decoder; Section 4.9)                                                                                                                                                                                       | `trigger_rejects_observation_with_patternless_profile`; `ddl_and_core_agree_on_pattern_beginning_with_u0000` (blocked on question 18, PT-7)                                                                    | persistence       | any  | E    |
| I14 | `inspection_step_grammar` (1 and 64 bytes accepted, 0 and 65 rejected, `A` rejected); `win32_error_code_rejects_zero`                                                                                          | `ddl_rejects_failure_step_grammar`, `ddl_rejects_error_code_zero`, `ddl_rejects_error_code_without_step`                                                                                                       | core; persistence | any  | E    |
| I15 | `correction_reason_rejects_empty`                                                                                                                                                                              | `ddl_rejects_empty_reason`; `ddl_and_core_agree_on_reason_beginning_with_u0000` (blocked on question 18, PT-7); `set_correction_upserts`                                                                       | core; persistence | any  | E    |
| I16 | `add_holiday_twice_keeps_one_row`                                                                                                                                                                              | primary key, exercised by the same test                                                                                                                                                                        | persistence       | any  | E    |
| I17 | `next_after_none_is_1`                                                                                                                                                                                         | `trigger_rejects_reservation_decrease`, `trigger_rejects_second_reservation_row`, `trigger_rejects_reservation_delete`, `strict_column_rejects_overflowed_reservation`                                         | core; persistence | any  | E    |
| I18 | `open_refuses_foreign_header`, `open_refuses_short_file`, `open_refuses_foreign_application_id`, `open_refuses_wrong_user_version` (Section 5.3); `schema_text_matches_constants_after_create_and_vacuum_into` | —                                                                                                                                                                                                              | persistence       | any  | E    |
| I19 | `date_rejects_outside_0000_9999`; `calendar_date_try_from_rejects_outside_0000_9999`; `parse_date_accepts_only_yyyy_mm_dd`                                                                                     | `ddl_rejects_invalid_dates`, over `2026-02-30`, `2026-1-01`, `2026-01-01T00`, and the integer `20260101`; accepts `2024-02-29`; `iso_date_text_round_trips_and_sorts` over all 3,652,425 dates (Section 4.8.4) | core; persistence | any  | X    |

### 4.3 Record guarantees ([§9.2](technical-proposal.md#92-record-guarantees))

| Item | Guarantee                | Test(s)                                                                                                                                                       | Level  | Crate             | Host | Kind |
|------|--------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|-------------------|------|------|
| 2    | Atomic changes           | `failed_append_leaves_no_rows`: a trigger aborts the observation insert after the profile and snapshot inserts, and no row of the three remains              | L1     | persistence       | any  | E    |
| 3    | Consistent reports       | No test. `record_view` runs in one `BEGIN DEFERRED` transaction, which review checks. A torn report would be transient and corrected by rerunning the operation | —      | —                 | —    | —    |
| 4    | Validation on read       | `record_view_rejects_disagreeing_local_date`. Stored values reach the core only through its fallible constructors, because their fields are private     | L1     | persistence       | any  | E    |
| 5    | No repair or migration   | Every `open_refuses_*` test asserts that the file's bytes are unchanged and that no `-wal` file was created                                                   | L1     | persistence       | any  | E    |

### 4.4 Backup guarantees ([§9.4](technical-proposal.md#94-backup-guarantees); [store-design §9](store-design.md#9-backup))

| Guarantee                                                       | Test(s)                                                                                                                       | Level | Crate       | Host | Kind |
|-----------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------|-------|-------------|------|------|
| Step 1: reservation confirmed durable                           | No test. Durability needs a power loss (Section 7); the mechanism, `synchronous = FULL` before `BEGIN IMMEDIATE`, is checked by review | —     | —           | —    | —    |
| Step 2: exclusive creation; existing file untouched; number consumed | `backup_refuses_existing_destination_and_leaves_it_untouched`: `DestinationExists { path, seq: 1 }`, bytes unchanged, next backup gets 2 | L2    | persistence | any  | E    |
| Step 2: the file copied into is the file created                | Section 4.9                                                                                                                   | —     | —           | —    | —    |
| Step 3: consistent copy, standalone                             | SC-4 test; `backup_includes_every_commit_before_copy`                                                                         | L1    | persistence | any  | E    |
| Step 4: release, then report                                    | No test. The process exits after a backup, which releases every handle                                                       | —     | —           | —    | —    |
| Failure after create: remove that file and no other             | `failed_copy_removes_only_created_file` (T-3); `unconfirmed_identity_leaves_file_in_place` (T-3)                              | L1    | persistence | any  | E    |
| Number never reissued                                           | SC-5 tests                                                                                                                    | L1    | persistence | any  | E    |
| Missing destination directory refused (D13)                     | `backup_refuses_missing_destination_directory`: the directory is still absent afterward                                       | L2    | persistence | any  | E    |

### 4.5 Failure principles ([§14](technical-proposal.md#14-failure-handling-principles))

| # | Principle                  | Test(s)                                                                                                                                                                                       | Level  | Crate        | Host | Kind |
|---|----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|--------------|------|------|
| 2 | No partial results          | No test. Operations return `Result`, and `BackupArtifact` has no public constructor, so the types rule out a partial result                                                                | —      | —            | —    | —    |
| 3 | Inspection failure is evidence | `sample_stores_failed_inspection_before_reporting`; `sample_reports_storage_failure_when_failed_inspection_cannot_be_stored`                                                             | L4     | shell        | any  | E    |
| 4 | Refusal over repair         | I18 tests; §9.2 item 4 tests; `unusable_store_location_is_reported` (the store directory path is an existing file)                                                                           | L1, L4 | persistence; shell | any  | E    |
| 5 | Defects interrupt           | No runtime test: proving that no handler exists would mean triggering a defect in production code on purpose. Static check: add `std::panic::catch_unwind` to `disallowed-methods` in every `clippy.toml`; the clippy gate enforces it | CI     | all          | any  | —    |
| 6 | Failures are specific       | Every failure test asserts the variant's resource fields (`path`, `seq`, setting name, `InspectionStep`, `Win32ErrorCode`, observation number), not only the variant                           | all    | all          | any  | E    |

### 4.6 Operations ([§5](technical-proposal.md#5-operations))

| Operation         | Shell test(s) (L4, shell, E; they pass only on Windows)                                                                                             | Supporting tests                                              |
|-------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------|
| Sample            | `sample_reports_verdict_date_counts_and_qualification`; `sample_counts_include_new_observation`; §14 items 1 and 3                                  | persistence `append_returns_number_and_day_counts`            |
| Diagnose          | `diagnose_reports_every_adapter_exclusion_admission_and_match`; `diagnose_never_opens_store`; `diagnose_reports_inspection_failure_without_storing` | core `classification_trace_lists_every_adapter_and_candidate` |
| Quarter summary   | `quarter_summary_counts_days_left_from_invocation_date`; `quarter_summary_counts_future_weekday_holiday_and_correction`                             | core quarter tests (Section 5.1)                              |
| Daily history     | `daily_history_includes_dates_without_observations`; `daily_history_lists_regression_numbers`                                                       | core `timestamp_regressions_*`, `date_range_rejects_inverted` |
| Set correction    | `set_correction_replaces_status_and_reason`; `set_correction_without_reason_clears_reason`                                                          | persistence `set_correction_upserts`                          |
| Remove correction | `remove_correction_reports_absent`                                                                                                                  | persistence `remove_*_returns_removal`                        |
| List corrections  | `list_corrections_ascending_with_inclusive_bounds`                                                                                                  | core `correction_bounds_rejects_inverted`                     |
| Add holiday       | `add_holiday_is_idempotent`                                                                                                                         | persistence `add_holiday_twice_keeps_one_row`                 |
| Remove holiday    | `remove_holiday_reports_absent`                                                                                                                     | persistence `remove_*_returns_removal`                        |
| List holidays     | `list_holidays_ascending_possibly_empty`                                                                                                            | —                                                             |
| Backup            | `backup_reports_path_and_number`; `backup_uses_invocation_destination_override`                                                                     | Section 4.4; core `artifact_file_name_is_utc`                 |

### 4.7 Other rules a test must pin

| Rule                                                                                        | Test(s)                                                                                                                            | Level | Crate       | Host | Kind |
|---------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------|-------|-------------|------|------|
| [§6.1](technical-proposal.md#61-from-the-host-to-suffix-candidates) translation              | Section 5.2                                                                                                                        | L1    | inspection  | any  | E    |
| [§6.6](technical-proposal.md#66-detection-without-side-effects) one inspection per sample   | `sample_inspects_exactly_once`                                                                                                     | L4    | shell       | any  | E    |
| [§7.4](technical-proposal.md#74-timestamp-regressions) timestamp regressions                | `timestamp_regressions_*` (Section 5.1)                                                                                            | L1    | core        | any  | E    |
| [§8](technical-proposal.md#8-time-model) one captured instant; local date; UTC artifact names | `capture_called_at_most_once`; `local_date_*`; `artifact_file_name_*`                                                            | L4; L1 | shell; core | any  | E    |
| [§9.6](technical-proposal.md#96-concurrent-invocations) concurrency and bounded wait        | Section 5.3, "Concurrency and the bounded wait"                                                                                    | L1    | persistence | any  | E    |
| [§10.3](technical-proposal.md#103-interruption) interruption                                | Section 4.9                                                                                                                        | —     | —           | —    | —    |
| [§11.2](technical-proposal.md#112-rules) rules 1–4                                          | rule 1: §14 item 1 tests; rule 3: `unknown_setting_rejected`; rule 4: `paths_*`, `relative_store_directory_resolves_against_config_directory`, and `relative_config_path_resolves_against_working_directory` | L1; L4 | core; shell | any  | E    |
| [§11.2](technical-proposal.md#112-rules) rule 5 and [§6.3](technical-proposal.md#63-fixed-verdicts) | `changed_detection_settings_do_not_reclassify_past_samples`; `changed_threshold_reassesses_past_dates`                     | L4    | shell       | any  | E    |

### 4.8 Properties and fuzz targets

This section fixes, for each property, its predicate, source, oracle, strategy, case count, and the mutation that
must make it fail. They are designed against the three basis documents. Placement follows Section 10.

**Defined term: independent oracle.**

- **Criterion.** A property's oracle calls no function of the code under test except value constructors, accessors,
  and `Eq`. Where an oracle calls another project function, the property's row names that function, and a named
  example, exhaustive, or property test pins it.
- **Scope.** Every property of Section 4.8.1.
- **Rationale.** An oracle that calls the function under test passes every deterministic defect of that function.

Whether each property can fail is checked by the local mutation run of Section 8.7, which applies, among others, the
mutations in each property's "Must fail under" cell.

#### 4.8.1 Properties

Source labels: **stated** (technical proposal), **documented** (store or codebase design), **inferred** (this document).

| ID   | Predicate | Kind | Source | Oracle | Must fail under | Crate, level |
|------|-----------|------|--------|--------|-----------------|--------------|
| P-2  | $\mathrm{decode}(\mathrm{encode}(s)) = s$ for every $s$ from S-1, and $\mathrm{decode_{key}}(\mathrm{encode_{key}}(p)) = p$ for every $p$ from S-2. Encoder injectivity, on which run-length deduplication depends, follows | Round trip | store-design §4.4 (documented) | The input | `ostext` length written in bytes instead of code units; candidate source byte dropped | persistence, L1 |
| P-5  | For $(s, p)$ from S-1 and S-2: if `matched` is $(a, c, q)$, then adapter $a$ is not excluded, candidate $c$'s source is admitted, `v1::matches` holds for pattern $q$ and candidate $c$, and no admissible triple lexicographically before $(a, c, q)$ matches; if `matched` is `None`, no admissible triple matches. Metamorphic: appending adapters or patterns leaves `matched` unchanged; prepending an excluded adapter, or an adapter with no admitted matching candidate, yields $(a + 1, c, q)$. The trace lists every adapter and candidate | Easy to verify; metamorphic | §2.4 classification, §6.2 (stated) | Brute force over every triple using `v1::matches`, which P-13 pins | Pattern loop outermost; exclusion by `starts_with`; last match returned | core, L1 |
| P-6  | Daily qualification is the exhaustive table `qualify_all_counts_to_16` (Section 4.8.4), not a sampled property | X | §2.5, §7.1 (stated) | — | `>` in place of `>=` at the threshold | core, L1 |
| P-7  | Quarter structure is the exhaustive table `quarters_0000_to_9999` (Section 4.8.4), not a sampled property. `days_left` is pinned by the examples of Section 5.1 | X | §5.2 (stated) | — | Q1 length computed without the leap rule | core, L1 |
| P-13 | Matching rules v1. (a) For a valid exact pattern $d$ and $u = \tau(d)$, $\tau \in$ {identity, ASCII case flip by mask, one trailing `.` appended}: match. (b) For base $b$ and $k \ge 1$ generated labels $L$: `*.b` matches $\tau(L.b)$, and matches neither $\tau(b)$ nor $x \Vert b$ for $x$ nonempty and not ending in `.`. (c) For $u = \mu(d)$, $\mu \in$ {`..` appended; a label prepended to an exact pattern's text; `k` or `K` replaced by U+212A, `s` or `S` by U+017F, `i` by U+0131; one U+FFFD replaced by a lone surrogate; one lone surrogate inserted at any position; one empty label inserted}: no match. (d) The empty text matches nothing. (e) Grammar-generated patterns are accepted; each single mutation from {`*` other than as the whole leftmost label, `..`, a trailing `.`, one character from {U+0009, U+000A, U+000C, U+000D, U+0020}, the empty text} is rejected | Constructive oracle; error behavior | §2.4 (stated); D7, D19 (documented); the whitespace set is the intersection of the two D19 candidates, Unicode `White_Space` and Rust's `is_ascii_whitespace` (inferred) | The construction: each generated input carries its expected outcome | `to_lowercase` or `to_uppercase` in place of ASCII folding; `ends_with(base)` without a label boundary; every trailing dot stripped; lossy UTF-16 decoding | core, L1 |

#### 4.8.2 Strategies

No strategy uses `prop_flat_map`. A value that depends on another generated value, such as a candidate derived from a
pattern, is generated as a `prop::sample::Index` with a transform and built in a `prop_map` over the tuple, so that each
component shrinks independently.

| ID  | Generates | Construction and bounds | Shrinks toward |
|-----|-----------|-------------------------|----------------|
| S-1 | `Snapshot` | 0–4 adapters, 0–4 candidates each, 0–2 IPv4 addresses (`any::<u32>()`). `OsText` from four regions, weights 5:2:2:1: 0–8 units over {`a`, `b`, `A`, `B`, `-`, `.`}; `vec(any::<u16>(), 0..=8)`; ASCII mixed with units from {U+0000, U+D800, U+DBFF, U+DC00, U+DFFF, U+FFFD, U+FFFF, U+212A, U+017F, U+0130, U+0131, U+00DF}; 127–129 units (varint boundary; codec properties only). For classification properties each candidate is, at weight 1:1, free or derived from a pattern `Index` by a $\tau$ or $\mu$ of P-13 | 1 adapter, 1 candidate, empty texts |
| S-2 | `DetectionProfile` | Rules version 1; 1–4 patterns from the v1 grammar (exact with 1–3 labels, or subdomain); labels over ASCII letters and digits, `-`, U+00DF, U+FFFD; admitted sources uniform over 3 values; 0–2 exclusions, target uniform, text copied from an adapter's name or kind by `Index` or free and nonempty (D17). U+0000 is not generated (PT-7, question 18) | 1 exact pattern, both sources, no exclusion |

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
| P-2, P-5, P-13 | $4N_0$ = 1,024 | No I/O; at most 16 candidates per case | Unmeasured; inferred below 1 s in a debug build. Measured in the Diagnose and Sample slices |

- **Failure persistence.** Proptest's default file persistence. Regression files are written under
  `crates/<crate>/proptest-regressions/`, mirroring the source path (Section 10.7). All are committed.
- **Failures on CI.** The minimized input in the log is the record. The developer reproduces it locally, where the
  seed is persisted, and commits the seed with the fix.
- **Determinism.** No property reads a clock, the network, or an environment variable.

#### 4.8.4 Declined tools

| Behavior | Tool instead | Reason |
|----------|--------------|--------|
| Determinism of `classify` | No test | `classify` is pure and holds no hidden state, so a test comparing two calls cannot fail. P-5 checks the result itself |
| Fuzzing `translate` | The examples of Section 5.2 | `translate` consumes a structured `RawReport` and parses no bytes |
| Fuzzing `classify` | `classify_accepts_4096_unit_candidate` (Section 5.1) | One example reaches text longer than S-1 generates, without a nightly toolchain |
| Daily qualification (P-6) | Exhaustive: `qualify_all_counts_to_16` over $0 \le o \le t \le 16$ and $k \in [1, 17]$, 2,601 rows, asserting the three states of §2.5, monotonicity in $o$, and antitonicity in $k$ | The domain is enumerable; sampling it adds nothing |
| Quarter structure (P-7) | Exhaustive: `quarters_0000_to_9999` over all 40,000 quarters, asserting first and last day, length ($90 + \mathrm{leap}(y)$ for Q1, 91 for Q2, 92 for Q3 and Q4, with the Gregorian leap rule written in the test), adjacency of consecutive quarters, and `containing` of each first and last day | Same |
| ISO date text (I19) | Exhaustive: `iso_date_text_round_trips_and_sorts` over all 3,652,425 dates, asserting $\mathrm{parse}(\mathrm{format}(d)) = d$ and that bytewise text order equals date order. Falls back to a $4N_0$-case property over dates if its debug run on the emulated x64 job exceeds 10 s in the Calendar slice (arbitrary bound) | Range queries depend on text order (store-design I19); the domain is enumerable |
| `next_after` overflow (I17) | No test | Overflow needs $2^{63} - 1$ backups, which no user reaches; the release profile sets `overflow-checks = true` |
| Pattern table of Section 5.1 | The existing examples | Each row explains one rule; P-13 generalizes them |
| Weekday classification | No test | The classification comes from jiff, not project code |
| Configuration parsing | No test beyond Section 5.1 | `toml` parses the document; the project's code validates values, which `config_*` covers |

#### 4.8.5 Fuzz targets

None. Fuzz targets F-1 and F-2 are deferred (Section 4.9), with their entry point (Section 10.6).

### 4.9 Deferred tests

Each row lists tests that fail the keep criterion, and the condition under which they meet it. A row's tests are
added when its condition holds.

| Test(s) | What it checks | Added when |
|---------|----------------|------------|
| P-1: the SC-1 replay over generated sequences of up to 24 appends from pools of 3 snapshots and 2 profiles; P-3: decoder strictness over mutations of valid encodings; `snapshot_decode_rejects_*`; `decode_rejects_provenance_outside_snapshot`; `profile_decode_rejects_unknown_rules_version`; `profile_decode_rejects_unparseable_pattern`; `content_key_disagreeing_with_child_rows_rejected`; `stored_profile_reparsed_under_recorded_version` | The decoder rejects every malformed stored value, and decoding reproduces what was appended | An operation decodes stored snapshots or profiles (Q-2). No operation does: reports read headers only (T-5) |
| F-1 (snapshot decoder) and F-2 (profile `content_key` decoder): fuzz targets over raw bytes; oracle: no panic, re-encoding an `Ok` returns the input, no allocation above 64 MB | Same | Same as the row above |
| P-4: `RecordedInstant::new` and `local_date` against a days-to-civil model over the whole jiff range; `recorded_instant_accepts_jiff_range_bounds`; `recorded_instant_rejects_local_year_before_0000` | Instants before 1970, and instants at the ends of jiff's range | An instant reaches Rollcall from a source other than the system clock |
| P-8: timestamp regressions against a quadratic model; P-15: quarter summary and daily history against an enumeration model; the `days_left` property of P-7 | The same rules as the examples of Section 5.1, over generated inputs | A defect in these rules is found that the examples miss |
| P-10: `translate` against a token-list model | Translation over generated reports | T-6 is settled |
| P-11: a `proptest-state-machine` model of the store's calendar, append, backup, and reopen transitions | The store over operation sequences | A store defect is found that only a sequence of operations reveals |
| P-12: sample and diagnose agree over generated snapshots and profiles | SC-2 over generated inputs | Sample and diagnose disagree in use |
| `backup_artifact_passes_integrity_check_with_concurrent_writer`; `concurrent_backups_receive_distinct_numbers` | A backup overlapping a writer; two backups at once | Backups are scheduled |
| `destination_is_pinned_during_copy` | Another process cannot rename or delete the artifact during the copy | A program other than Rollcall writes to the backup destination directory |
| `killed_appender_leaves_whole_observations`; `killed_backup_leaves_files_and_consumes_number` | Records after a killed process (§10.3) | A record is found damaged after an interrupted invocation |
| `concurrent_first_opens_create_once` | Two invocations creating the store at once | A store creation failure is reported in use |
| `live_mode_switch_fails_at_once_beside_writer`; `live_mode_switch_waits_then_fails_beside_reader`; `live_mode_switch_proceeds_beside_idle_connection` | The switch into WAL mode beside other connections | A contention failure is reported in use |
| `reader_agrees_with_get_dnsclient`; `reader_reports_injected_suffixes_in_order` | The reader against PowerShell, and against suffixes set on the host | The manual reader check of Section 5.2 disagrees, or `reader` changes after the Diagnose slice |

---

## 5. Per-crate plan

### 5.1 `rollcall-core` (L1, L3, L7; any host)

The core performs no I/O ([codebase-design §3.1](codebase-design.md#31-rollcall-core)), so every core test is a pure
function test with no fixtures beyond value builders. Dates used below (inferred, calendar arithmetic):

- 2026-12-09 is a Wednesday;
- 2026-12-11 is a Friday;
- 2026-12-12 is a Saturday;
- 2026-11-01 is a Sunday.

**`time`.**

| Test                                               | Input                                                                 | Expected                                            |
|----------------------------------------------------|-----------------------------------------------------------------------|-----------------------------------------------------|
| `local_date_west_of_utc_crosses_midnight`          | `2026-12-11T04:30:00Z`, offset −05:00                                 | 2026-12-10                                          |
| `local_date_east_of_utc`                           | Same instant, offset +09:00                                           | 2026-12-11                                          |
| `calendar_date_try_from_rejects_outside_0000_9999` | `-0001-12-31` and jiff's earliest date; `0000-01-01` and `9999-12-31` | The first two rejected, the last two accepted (I19) |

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
- ` corp.example`, `corp. example`, and a pattern holding a tab, line feed, form feed, or carriage return (the rest of
  the definition is blocked on D19);
- `.corp.example`, `*`, `*.`, and `*.*.example`;
- the empty text.

`corp`, `my-corp.example`, `host1.example`, and `ß.example` are accepted.
`pattern_list_new_reports_every_invalid_pattern` pins that one failure names every rejected text.

Classification tests:

- `classify_first_adapter_wins`;
- `classify_first_candidate_within_adapter_wins`;
- `classify_first_pattern_in_list_order_wins`;
- `classify_skips_excluded_adapter_by_exact_name`;
- `classify_exclusion_is_exact_not_prefix`, where `Microsoft Hyper-V Network Adapter` does not exclude
  `Microsoft Hyper-V Network Adapter #3` ([§13.1](technical-proposal.md#131-network-sources-and-their-translation), R-1);
- `classify_ignores_unadmitted_source` for `PrimaryOnly` and `SearchOnly`;
- `classify_empty_snapshot_is_non_office`;
- `classification_trace_lists_every_adapter_and_candidate` (the diagnose result);
- `classify_accepts_4096_unit_candidate`: long text cannot make a sample fail. Candidates are assigned by whichever
  network the host joins ([§13.1](technical-proposal.md#131-network-sources-and-their-translation)), and a panic in
  `classify` means the sample writes no record. Input: one adapter whose primary candidate is 4,096 code units, once
  of `a` and once of the lone surrogate U+D800, against the pattern `corp.example`. Expected: no panic, a non-office
  verdict, and a trace listing one adapter and one candidate. 4,096 is an arbitrary bound above the 255-octet limit
  of a DNS name (RFC 1035).

Matching-rules versioning gets one test: `rules_version_try_from_rejects_0_and_unknown`.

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

Each `timestamp_regressions_*` test asserts the full set of observation numbers reported for each date, not only that
each reported number is a regression (PT-5).

**`calendar`, `paths`, `config`, `report`, `backup`.**

- `date_rejects_outside_0000_9999` and `parse_date_accepts_only_yyyy_mm_dd` (I19): `parse_date` rejects a short or
  signed year, one-digit fields, the basic form `20261211`, and any time, offset, or zone annotation.
- `date_range_rejects_inverted` and `correction_bounds_rejects_inverted`.
- `correction_reason_rejects_empty` (I15) and `correction_reason_empty_input_is_absent` (D18).
- `paths_*`, table-driven over Windows paths. How a path is classified does not depend on the build target (objection 2
  of [codebase-design §8](codebase-design.md#8-objections-to-the-proposals-architecture)); the expected joined paths are
  Windows paths:
  - `C:\data`, `\\server\share\data`, and `\\?\C:\data` are absolute;
  - a setting `data` resolves to `HostPaths.config_dir\data`;
  - the empty text, `\data`, `/data`, `C:data`, and `\\.\C:\data` are rejected (D6);
  - `~\data`, `~/data`, `%USERPROFILE%\data`, and `%userprofile%/data` resolve to `HostPaths.profile_dir\data` (D6);
  - `~`, `%USERPROFILE%`, `~user\data`, `~data`, `%USERPROFILE%data`, and `data\~\x` with a literal `~` component
    are handled as D6 states: the first five are rejected, and the last is an ordinary relative path;
  - `%APPDATA%\data` and `data\%APPDATA%` are rejected, and the error names `~` and `%USERPROFILE%`;
  - a profile reference fails, with no fallback, when `profile_dir` is `None`, empty, or relative;
  - `\\server\share\data`, `//server/share/data`, and `\\?\UNC\server\share\data` are rejected as the store directory and
    accepted as the backup directory;
  - a UNC `config_dir` or `profile_dir` makes the store directory rejected;
  - a `config_dir` or `working_dir` that is not absolute is rejected.
- `config_*`:
  - `config_accepts_the_quota_bounds`, and `config_rejects_out_of_range_policy_values` for a quota of 93 and a
    threshold of 0;
  - `config_requires_each_required_setting` and `config_reports_the_settings_of_a_missing_table`;
  - `config_defaults_to_both_sources_and_no_exclusions`;
  - `config_rejects_empty_detection_settings` (empty pattern list, admitted sources, or exclusion text, D17) and
    `config_rejects_invalid_list_entries`;
  - `config_resolves_directories_against_the_document_directory` and
    `config_rejects_a_unc_store_but_accepts_a_unc_backup`;
  - `unknown_setting_rejected`, at the root and in each table ([§11.2](technical-proposal.md#112-rules) rule 3);
  - `config_reports_a_non_table_section_once` and `config_reports_a_malformed_document`;
  - `config_reports_every_violation` (D3), which fixes no order;
  - `config_validates_settings_the_operation_does_not_use` (rule 1).

  The configuration text of every test is TOML (D2).
- `report_*`: daily history is ascending and includes dates without observations; the quarter summary lists weekday
  holidays only.
- `next_after_none_is_1`.
- `artifact_file_name_is_utc` (the same instant at −05:00 and +09:00 gives the same name) and
  `artifact_file_name_is_windows_legal`: no character of `<>:"/\|?*` or U+0000–U+001F, and no trailing `.` or space.

**Exhaustive tables and properties.** `qualify_all_counts_to_16` and `quarters_0000_to_9999` (Section 4.8.4); P-5 and
P-13 (Section 4.8.1). `proptest` becomes a dev-dependency of `rollcall-core` for these properties and also an optional
dependency enabled by the `test-util` feature (Section 10.3), so that persistence can use S-1 and S-2 for P-2; both are
added in a `build` commit.

**Doc tests (L3).** Written where an example helps a reader of a public item. Doc tests run in every job, because
`cargo test` runs them (Section 8.4).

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
| `translate_empty_and_double_space` (blocked on T-6)     | interface list `` and `a.test  b.test`                                       | Undefined while T-6 is open                                                               |
| `read_error_maps_to_inspection_failure`                 | `ReadError` with step and code 87                                            | `InspectionFailure { step, os_error: Some(87) }`; step passes I14                         |

**`reader` (L6, Windows).**

- `inspect_completes_on_this_host`: `inspect()` returns a completed snapshot with at least 1 adapter, and prints it.
  Basis: every observed host reported the loopback adapter as up
  ([§13.1](technical-proposal.md#131-network-sources-and-their-translation); inferred to hold on every Windows 11
  host).
- **Manual reader check.** At the end of the Diagnose slice, the developer runs `inspect_completes_on_this_host` with
  `--nocapture` on their own computer, which runs Windows 11 x64 natively, and compares each adapter's name, primary
  suffix, and interface search list by hand with the output of `Get-NetAdapter` and `Get-DnsClient`. The check is
  repeated with `rollcall diagnose`. It covers T-10 for that computer and changes no host setting.

The memory safety of the `unsafe` code in `reader`, and any sanitizer or Miri run over it, is outside this plan and
belongs to `rust-unsafe-engineer`. Miri cannot execute the Windows FFI calls (inferred from Miri's lack of foreign
function support), so `reader` has no Miri job here.

### 5.3 `rollcall-persistence`

Every test creates its own store in its own temporary directory, through `tempfile`, a dev-dependency added in a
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

**Codec (L1, any host).**

- `snapshot_codec_round_trips` and the profile half of P-2.
- `empty_snapshot_encodes_as_0100`, which keeps the empty snapshot distinct from a failure.
- `content_key_round_trips`.
- Two golden-bytes tests pin the bytes written to the append-only records. A round trip cannot detect a change to
  the stored format, because the encoder and the decoder change together. Each expected value is a byte literal
  written in the test from the format-1 grammar of store-design §4.4:
  - `snapshot_encoding_matches_golden_bytes`: a fixed snapshot of 2 adapters, one with an empty primary candidate and
    one with a search candidate holding a lone surrogate and 1 IPv4 address;
  - `content_key_matches_golden_bytes`: a fixed profile with 2 patterns and 1 exclusion.
- `stored_observations_replay_to_recorded_provenance` (SC-1): append the sequence A, A, B, a failed inspection, A,
  where A and B are distinct snapshots, all under one profile, each `NewObservation` built from `classify` output.
  Assert that each stored observation's decoded snapshot and profile equal the appended ones, that `classify` of the
  decoded pair yields the stored positions, that 3 snapshot rows exist (the runs A, B, A), and that 1 profile row
  exists (PT-2).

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
| `open_detects_dropped_trigger`             | A trigger dropped through the raw connection                                                                         | `IncompatibleStructure`                   |
| `open_applies_stale_wal`                   | Store A holds 3 observations, not checkpointed. While A stays open, copy `rollcall.sqlite3` and `-wal` to directory B | B opens and reports 3 observations        |
| `unusable_directory_reports_path`          | The store directory path names an existing file                                                                      | Failure carrying that path                |

**Concurrency and the bounded wait (L1, any host).** These tests cover a scheduled sample that collides with a manual
command. They need the deadline override of T-4 and apply the timing tolerance.

| Test                                            | Other connection holds                                      | Expected                                                     |
|-------------------------------------------------|-------------------------------------------------------------|--------------------------------------------------------------|
| `write_reports_contention_after_deadline`       | Write lock, held                                            | `Contention` within tolerance                                |
| `write_waits_for_released_lock`                 | Write lock released after 200 ms                            | Success, elapsed $\ge 200$ ms and $< D$                      |
| `deadline_spans_all_waiting_statements`         | Write lock held across open and write                       | One failure within tolerance, not $k \times D$               |
| `two_writers_interleave_without_loss`           | Two threads, 200 appends each                               | 400 distinct numbers, strictly increasing per thread        |

`deadline_spans_all_waiting_statements` is the only test that detects a busy timeout not reset before each waiting
statement (D12): without the reset, a sample can wait $k \times D$ and a scheduled task can end before any record is
written.

**Observations and calendar (L1 and L2, any host).**

- `append_returns_number_and_day_counts`.
- `run_length_reuses_identical_consecutive_snapshot`: snapshots A, A share one row; A, B, A store 3 rows.
- `profile_deduplicated_by_content_key`.
- `failed_append_leaves_no_rows`.
- `set_correction_upserts`: setting one date twice leaves one row, holding the second status and reason (I15).
- `remove_*_returns_removal`.
- `list_corrections_bounds`: none, lower bound only, upper bound only, and both; inclusive.
- `iso_date_text_round_trips_and_sorts` (Section 4.8.4).

**Backup (L1 and L2).** See Section 4.4. Construction of `backup_artifact_is_standalone`:

- populate 10,000 observations;
- call `backup`.

The test then asserts:

- the artifact opens alone, read-only;
- `PRAGMA integrity_check` returns `ok` and `PRAGMA foreign_key_check` returns no rows (`integrity_check` does not
  cover foreign keys, store-design §9.1);
- header bytes 18 and 19 are 1;
- no `-wal` file appears beside the artifact;
- the artifact's highest observation number is 10,000.

`share_mode` is compiled only under `cfg(windows)`
([codebase-design §6](codebase-design.md#6-containment-of-windows-specific-code)). No persistence test is gated to
Windows. A test that opens a store builds its `StoreDirectory` through `paths`, so it passes only on Windows (Section 3).

### 5.4 `rollcall` shell (L4 and L5)

**Harness.** One `Harness` value per test holds:

- a temporary directory;
- a TOML configuration, built by a fixture builder and written to `tmp/cfg/rollcall.toml`, which every invocation
  names with `--config`;
- `HostEnvironment { working_dir: tmp/wd, profile_dir: Some(tmp/profile), exe_dir: tmp/exe, tz_set: false }`;
- a `FixedClock`, which counts its calls and returns a scripted `Result<ClockReading, ClockError>`;
- a `FakeNetwork`, which counts its calls and returns the next scripted `Inspection`.

The temporary directories pass the path grammar only on Windows, so a test that resolves them passes only there
(Section 3).

**Proving that an operation did not use a resource.**

| Resource                    | Proof                                                                                                                                                                       |
|-----------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Clock                       | The clock's call count is 0; for an operation that reads it, exactly 1 (an invocation captures at most one instant, §2.3)                                                  |
| Network                     | The network's call count is 0; for sample and diagnose, exactly 1 ([§6.6](technical-proposal.md#66-detection-without-side-effects))                                         |
| Store not opened            | Run against a store directory that does not exist; afterward it still does not exist, because `Store::open` creates the directory first ([store-design §5.1](store-design.md#51-open-sequence) step 1) |

**Command line.** `cli_accepts_config_after_the_subcommand` and `cli_accepts_a_reason_that_starts_with_a_hyphen` (L1
in `cli`).

**Stage-1 failures.** `invalid_configuration_touches_nothing` and `invalid_input_touches_nothing` iterate over all 11
operations and assert 0 clock calls, 0 network calls, and an absent store directory.
`unresolvable_timezone_touches_nothing` scripts `ClockError::UnresolvableTimezone` and asserts 1 clock call, 0 network
calls, the absent store directory, and an `InvocationError` from the clock ([§8](technical-proposal.md#8-time-model)).
`backup_destination_needing_a_profile_directory_fails_in_stage_1` passes `--destination ~\data` with no profile
directory.

**Inspection failure.** `sample_stores_failed_inspection_before_reporting` scripts a failed `Inspection` followed by a
successful non-office one, runs sample twice on one date, and asserts:

- the first invocation returns `InvocationError::SampleInspectionFailed { observation: n, .. }`;
- the second reports observation number $n + 1$;
- the second reports a total count of 2 and an office count of 0 for the date, so the failed observation is counted.

`sample_reports_storage_failure_when_failed_inspection_cannot_be_stored` makes the store directory path an existing
file. It asserts a storage failure, not `SampleInspectionFailed`, and no store.

**Directories.**

- `relative_store_directory_resolves_against_config_directory`: the setting `data` produces the store under
  `tmp/cfg/data`, not `tmp/wd/data`.
- `relative_config_path_resolves_against_working_directory`: `--config cfg.toml` reads `tmp/wd/cfg.toml`.
- `default_config_is_beside_executable`: with no `--config`, the document read is `tmp/exe/rollcall.toml`.
- `missing_default_config_names_the_path_checked`: with no `--config` and no `tmp/exe/rollcall.toml`, the invocation
  fails, the error carries `tmp/exe/rollcall.toml`, and the store directory is still absent.
- `tz_set_fails_in_stage_1` (D16): with `tz_set: true`, every operation fails with `InvocationError::TzSet`, the clock
  and network call counts are 0, and the store directory is still absent.
- `unusable_directory_does_not_fall_back`: after the failure, the temporary tree holds only the entries the test
  created ([§11.2](technical-proposal.md#112-rules) rule 4).

**System sources (L6, Windows).**

- `system_clock_captures_with_resolvable_timezone`.
- `host_environment_reads_userprofile`.
- `host_environment_read_detects_tz` (D16): runs the built binary (`CARGO_BIN_EXE_rollcall`) three times, with `TZ=UTC`,
  with `TZ` set to the empty string, and with `TZ` removed, through `std::process::Command::env` and `env_remove`, each
  with `--config` naming a file that does not exist. The
  first two invocations fail with the `TZ` refusal; the third fails, if at all, with some other error.

No test modifies its own process environment (Section 10.8).

**Binary (L5, Windows).** `binary_diagnose_runs_with_real_sources`: exit success, and the store directory is still
absent.

The exit-status values and the output text belong to `rust-cli-engineer`.

---

## 6. Test doubles and fixtures

| Seam ([codebase-design §4](codebase-design.md#4-seams-between-the-core-and-inputoutput)) | In tests                                                                   | Double kind (Meszaros)            | Owned by the project |
|-------------------------------|---------------------------------------------------------------------------------------------|-----------------------------------|----------------------|
| `Clock`                       | `FixedClock`: scripted `ClockReading` or `ClockError`, call counter                        | Stub and spy                      | yes                  |
| `NetworkSource`               | `FakeNetwork`: scripted `Inspection` sequence, call counter                                | Stub and spy                      | yes                  |
| `HostEnvironment`             | A constructed value pointing into the temporary directory                                   | Real value                        | yes                  |
| Configuration text            | Fixture builder producing TOML text (D2)                                                    | Real value                        | yes                  |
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
| The 10,000 ms value                                                                        | Review                           | A constant; a test would restate it                                                                                                    |
| Wall-clock bound of about $1.1 \times 10$ s under real contention                         | Measurement                      | Depends on host sleep granularity (store-design §7.2)                                                                                 |
| Reservation durable across power loss; new `-wal` directory entry durable (A-6, store-design question 3); artifact durability (O-1) | Out of scope | Hosted runners cannot cut power. The mechanism, `synchronous = FULL` set before `BEGIN IMMEDIATE`, is checked by review  |
| Operating-system crash                                                                     | Out of scope                     | As above                                                                                                                               |
| Process termination (§10.3)                                                                | Deferred (Section 4.9)           | SQLite's transactions provide atomicity on process kill; `failed_append_leaves_no_rows` covers the single-transaction rule             |
| SC-4 integrity of artifacts                                                                | Test                             | Section 5.3                                                                                                                            |
| Sample, report, and copy latency; store volume ([§15.3](technical-proposal.md#153-volume), store-design §4.5) | Measurement            | Thresholds and tracked benchmarks belong to `rust-performance-engineer`                                                                |
| A-7 on file systems other than NTFS                                                        | Out of scope                     | Hosted runners provide NTFS only (§13.1)                                                                                               |
| A-1 and A-3 (office and VPN behavior)                                                      | Out of scope; manual acceptance  | Requires an office network                                                                                                             |
| A-5 in scheduled sessions; A-8                                                             | Out of scope; manual acceptance  | CI runs in one service session                                                                                                         |
| Native x64 on Windows 11                                                                   | Manual reader check (Section 5.2; T-10) | No such job in the matrix; the developer's computer runs it                                                                     |

---

## 8. Continuous integration

### 8.1 Job matrix

| Job                                                                | Runner           | Target                      | Execution | Answers                                        | Required |
|--------------------------------------------------------------------|------------------|-----------------------------|-----------|------------------------------------------------|----------|
| `lint-build-test (aarch64-pc-windows-msvc, windows-11-arm, native)` | `windows-11-arm` | `aarch64-pc-windows-msvc`   | native    | SC-6, ARM64                                    | yes      |
| `lint-build-test (x86_64-pc-windows-msvc, windows-11-arm, emulated)` | `windows-11-arm` | `x86_64-pc-windows-msvc`   | emulated  | SC-6, x64 on Windows 11                        | yes      |
| `lint-build-test (x86_64-pc-windows-msvc, windows-2025, native)`   | `windows-2025`   | `x86_64-pc-windows-msvc`    | native    | A-4 stand-in (Server 2025)                     | yes      |

These are the only jobs. No job runs on Linux (O1): Rollcall ships only for Windows 11 (N-7), and CI is the source of
truth. Clippy and rustdoc run on every target, because the `cfg(windows)` code in `reader`, `sources`, and
`share_mode` is compiled and linted only on Windows targets. The `cfg(not(windows))` path of `main` (D10) is therefore
compiled by no CI job. `cargo fmt --all --check` runs in every job.

### 8.2 Gates

Every job runs the commands of `AGENTS.md` and `.githooks/pre-commit` verbatim, with `--target` added:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo build --workspace --locked
cargo test --workspace --locked
```

### 8.3 Dependency-edge check (S2)

The check is an ordinary test, `workspace_dependency_graph_matches_spec`, so it runs wherever `cargo test` runs:
locally, in the pre-commit hook, and in all three required jobs, with no separate CI step. Section 10.9 states how it
reads the workspace. It applies two rules:

| Rule | Source | Reason |
|------|--------|--------|
| The workspace members are exactly `rollcall`, `rollcall-core`, `rollcall-inspection`, and `rollcall-persistence` | [codebase-design §2](codebase-design.md#2-workspace-layout) | A fifth member would enter the build and the dependency graph unchecked |
| Normal-kind workspace edges are exactly shell→persistence, shell→inspection, shell→core, persistence→core, inspection→core | [§12.2](technical-proposal.md#122-dependencies) | "The decision core depends on no other component", and neither persistence nor network inspection depends on the other |

Dev-kind entries and registry dependencies are not checked. Review checks the rest of the dependency rules: which
crate may depend on `rusqlite`, `libsqlite3-sys`, or `windows-sys`, and the absence of an async runtime, of `rayon`,
of `chrono`, and of test-only crates in normal dependencies
([codebase-design §3](codebase-design.md#3-per-crate-design); [store-design §2](store-design.md#2-persistence-client);
[ADR 002](decisions/002-jiff-chosen-for-time.md)). These rules guard against choices that the only author makes
deliberately, so they fail the keep criterion of Section 1.

The two checked rules fail that criterion as well: a wrong edge changes no output and no record. They are kept
because S2's postcondition requires them ([codebase-design §10](codebase-design.md#10-scaffolding-order)), they are
already written, and the `architecture` test binary takes 0.04 s per run (measured on branch
`test/dependency-edges`).

### 8.4 Runner: `cargo test`

`cargo test` is recommended over cargo-nextest, for these reasons:

1. It is the command `AGENTS.md`, the hook, and CI already run, so a green job means the same as a green local run.
   cargo-nextest is not installed on the authoring host (executed).
2. Doc tests (L3) need `cargo test --doc` whichever runner is chosen.
3. The design isolates process state: `HostEnvironment` is injected, and the core bans `env::var` and `current_dir`.
   The one test that sets an environment variable does so on the built binary it runs (Section 5.4).

Costs of this choice:

- There is no per-test timeout. Each job keeps `timeout-minutes: 15`, and every wait inside a test is bounded (the
  timing tolerance).
- There is no zero-test failure: a test binary that lists 0 tests passes. Section 8.5 states the check that replaces
  it.

Revisit the choice if a nondeterministic test needs process isolation to diagnose. Retries are not configured under
either runner, and a test that passes on retry is recorded as flaky.

### 8.5 Vacuity guard

No CI step checks for a vacuous pass. Before a release, the developer runs these commands of `AGENTS.md` by hand:

- `cargo test --workspace --locked -- --list --ignored`, which must list 0 tests;
- `cargo clippy --workspace --tests -- -W clippy::todo`, which must report 0 `todo!()` sites.

### 8.6 Coverage

At the end of the Backup slice, the developer runs `cargo llvm-cov` once on their own computer. Its use is to list
unexecuted error variants of `StoreError`, `BackupError`, and `InvocationError`; each becomes a test or a recorded
decision not to test it. There is no threshold and no CI job: coverage shows which code ran, not what was asserted, and
a percentage target would reward executing error paths without checking their fields. The run needs `cargo-llvm-cov` and
the `llvm-tools` component, installed at user level.

### 8.7 Mutation testing

**Defined term: decision module.**

- **Criterion.** Membership is by list. In `rollcall-core`:
  - `detection::classify`;
  - `detection::rules::*`;
  - `attendance::*`;
  - `time`;
  - `backup`.

  In `rollcall-persistence`: `codec`.
- **Scope.** The local mutation runs below.
- **Rationale.** These modules decide fixed verdicts and permanent encodings ([§6.3](technical-proposal.md#63-fixed-verdicts)),
  so a defect there is written into append-only records. The list is a judgment, not a measurement.

The developer runs the mutation tool at the end of the Sample slice for `codec`, at the end of the Reports slice for
the core decision modules other than `backup`, and at the end of the Backup slice for `backup`. Each run is
`cargo mutants --file <module file> --output <temporary directory>`, once, on their own computer. Each missed mutant
becomes a test, or is recorded in the pull request as equivalent. No CI job runs mutation testing. `cargo-mutants` is
installed at user level.

### 8.8 Fuzzing

No fuzz job exists. Fuzz targets are deferred (Section 4.9).

### 8.9 Required checks

- The three `lint-build-test` contexts are required. No workflow carrying a required context has a path filter. A
  required check skipped by a path filter never reports, and the pull request stays blocked.
- The required contexts are exactly the three `lint-build-test` jobs of Section 8.1.

### 8.10 Cost

Measured with an empty crate:

- Windows: 43–58 s per job.

Unmeasured:

- the build time of the bundled SQLite C source on each target;
- the debug-build cost of the persistence tests;
- the duration of the exhaustive tables and properties of Section 4.8 on the emulated x64 job. That job is the
  slowest required job with an empty crate: 58 s, against 55 s and 43 s for the other two (measured, run
  45204228064).

Inferred: the two deadline-reaching tests each take 3,000–5,500 ms, and they run in parallel within their binary.
Measure all of these in the Calendar slice before adjusting the matrix.

---

## 9. Ordering against the scaffolding steps and slices

The steps and slices are those of [codebase-design §10](codebase-design.md#10-scaffolding-order). A test lands
in the slice that adds the code it calls.

| Step or slice | Tests that land with it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Gate afterward                                   |
|---------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------|
| S1            | None. The 0-test baseline is accepted for this step only                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Existing gates                                   |
| S2            | `workspace_dependency_graph_matches_spec` with its fixture tests (Section 10.9). The check lands at S2, because "the workspace edges equal the Section 12.2 graph" is S2's postcondition                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Edge test passes on the three Windows jobs       |
| S3            | Three required Windows jobs (Section 8.1, O1)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Every required job runs the edge test            |
| Spine         | Core: the reporting policy, `paths_*`, `config_*`, calendar input, `calendar_date_*`, and pattern tests of Section 5.1; `rules_version_try_from_rejects_0_and_unknown`. Shell: the harness (Section 10.4) and `HostEnvironment::new`; `invalid_configuration_touches_nothing`, `invalid_input_touches_nothing`, `tz_set_fails_in_stage_1`, `backup_destination_needing_a_profile_directory_fails_in_stage_1`, the two `cli_accepts_*` tests, `missing_default_config_names_the_path_checked`, `host_environment_reads_userprofile`, `host_environment_read_detects_tz`                                                                       | Stage-1 tests pass for all 11 operations         |
| Calendar      | Persistence: the `ddl_*` and `trigger_*` table, `schema_text_matches_constants_after_create_and_vacuum_into`, `connection_settings_are_applied`, the open sequence except `open_applies_stale_wal`, the three single-writer bounded-wait tests with the deadline seam (Section 10.5), and the calendar tests including the ISO date table. Shell: the six calendar operations of Section 4.6, `relative_store_directory_resolves_against_config_directory`, `relative_config_path_resolves_against_working_directory`, `default_config_is_beside_executable`, `unusable_directory_does_not_fall_back`, `unusable_store_location_is_reported` | Calendar operations pass on all three jobs       |
| Diagnose      | Core: `time`, matching-rule, and classification tests; `inspection_step_grammar`, `win32_error_code_rejects_zero`; P-5 and P-13; `test_util` and the `test-util` feature (Section 10.3). Inspection: Section 5.2, `translate` and `raw` first, under `cfg(any(windows, test))` (Section 10.7), then `reader` (L6). Shell: the diagnose tests of Section 4.6, `capture_called_at_most_once`, `unresolvable_timezone_touches_nothing`, `system_clock_captures_with_resolvable_timezone`, `binary_diagnose_runs_with_real_sources`. The manual reader check                                                                                     | Translation tests on all jobs; reader on Windows |
| Sample        | Core: observation constructor tests, `qualify_threshold_2`, `qualify_all_counts_to_16`. Persistence: codec (P-2 and the golden-bytes tests), the SC-1 replay, the observation tests, `append_assigns_strictly_increasing_numbers`, `two_writers_interleave_without_loss`, `open_applies_stale_wal`. Shell: the sample tests of Sections 4.6, 4.7, and 5.4, and SC-2. The local mutation run over `codec`                                                                                                                                                                                                                                     | Sample tests pass on all three jobs              |
| Reports       | Core: SC-3, the quarter, `days_left`, regression, and `report_*` tests, `quarters_0000_to_9999`. Persistence: `record_view_rejects_disagreeing_local_date`. Shell: the quarter summary and daily history tests of Section 4.6, and the two re-assessment tests of Section 4.7. The local mutation run over the core decision modules other than `backup` (Section 8.7)                                                                                                                                                                                                                                                                       | Report tests pass on all three jobs              |
| Backup        | Core: `next_after_none_is_1`, `artifact_file_name_*`. Persistence: Section 4.4 with the `BackupSteps` seam. Shell: the backup tests of Section 4.6. The local mutation run over `backup` and the local coverage run (Sections 8.7 and 8.6)                                                                                                                                                                                                                                                                                                                                                                                                   | All 11 operations at L4 on all jobs              |

---

## 10. Placement in the workspace

The placement of every test level follows the dependency rules of
[§12.2](technical-proposal.md#122-dependencies) and the visibility rules of
[codebase-design §3](codebase-design.md#3-per-crate-design). Section 10.10 lists where codebase-design states this
placement.

**Evidence.** Claims about Cargo and rustc marked **executed** were run in a scratch workspace outside
the repository: rustc and Cargo 1.100.0, edition 2024, `resolver = "3"`, path dependencies only, `--offline`.

### 10.1 Rules

1. **Narrowest visibility.** A test lives in the crate and module whose items it needs. A test that needs a private or
   `pub(crate)` item is L1. A test that needs only the public API is L2 when it checks that API as another crate uses
   it.
2. **No widening for tests.** No item becomes more visible than `pub(crate)` for a test.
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
| L4, L5 | Modules of the `invocation` binary: `harness`, `operations`, `failures`, `binary`, and the Windows module of Section 10.7. `CARGO_BIN_EXE_rollcall` is set only for integration tests and benchmarks (source: The Cargo Book, "Environment variables"), so L5 cannot be L1 | shell |
| L6 | A `#[cfg(windows)] mod windows` inside the L1 test module or L2 binary that holds the other tests of the same subject (Section 10.7) | inspection, shell |
| L7 | Beside its host level; strategies per Section 10.3 | as Section 4.8.1 |

One binary exists beyond one per crate: `crates/rollcall/tests/architecture.rs`, which lands at S2 before any harness
exists (Section 10.9). Every further file under `tests/` is a separate crate linked against the package's whole
dependency graph, which for persistence and the shell includes the bundled SQLite library; the link time per binary is
unmeasured (measure in the Calendar slice).

**Private items and how tests reach them.**

| Item | Visibility | Tests | Reached by |
|------|------------|-------|------------|
| `rollcall-persistence::codec` | Private module; items `pub(crate)` | P-2, the golden-bytes tests, the SC-1 example | L1 in `codec::tests`; the SC-1 example in `scenarios` |
| `rollcall-persistence::schema` | Private | `ddl_*`, `trigger_*`, `schema_text_*` | L1 in `schema::tests`, with a raw `rusqlite::Connection` from `test_support` |
| Invocation deadline | `pub(crate)` (Section 10.5) | "Concurrency and the bounded wait" (Section 5.3) | L1 in `scenarios::concurrency` |
| Backup steps | `pub(crate)` trait `BackupSteps` (Section 10.5) | Rows marked T-3 in Section 4.4 | L1 in `backup::tests` |
| `rollcall-inspection::raw`, `translate` | `pub(crate)`, compiled under `cfg(any(windows, test))` (Section 10.7) | Section 5.2 | L1 in `translate::tests`, any host |
| `rollcall-inspection::reader` | `cfg(windows)` | Section 5.2, L6 | L1 in `reader::tests`, Windows |
| `rollcall-core::config::document` | Private | `config_*` | L1 in `config::tests` |

The persistence tests marked L2 in Section 4.4 use only `Store`, `BackupError`, and `BackupArtifact`, and live in
`store_api`.

### 10.3 Shared test support

**Decision.** A `test-util` feature on `rollcall-core`.

| Criterion | `test-util` feature (adopted) | Dev-only crate `rollcall-test-support` | Copy per crate |
|-----------|-------------------------------|----------------------------------------|----------------|
| Usable by core's own L1 properties; P-5 and P-13 use S-1 and S-2 | Yes, through `cfg(test)` | No. A value from the support crate has a type of a second compilation of `rollcall-core`; a core unit test that receives it fails with E0308 (executed) | Yes |
| Nodes in the S2 graph | 4 | 5, with a dev edge from core to a crate that depends on core | 4 |
| Edge-check change | None: the check reads normal-kind workspace edges only (Section 10.9) | A fifth member | None |
| Compiler confines construction to public constructors | No: inside core the module can reach `pub(crate)` items (rule 1 below) | Yes | Yes, outside core |
| Effect on `cargo build --release` | None (executed, below) | None | None |

**Contents.** `#[cfg(any(test, feature = "test-util"))] pub mod test_util;` in `rollcall-core` holds `SnapshotBuilder`,
`ProfileBuilder`, `instant(&str) -> RecordedInstant`, and strategies S-1 and S-2. Helpers with one consumer stay
private to it: `StoreFixture` in `rollcall-persistence::test_support`. The shell harness seeds stores through the
public `Store` API (Section 10.4).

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
3. The feature is requested only by dev-kind dependency entries. Review enforces it.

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

`FixedClock`, `FakeNetwork`, and `Harness` live in `crates/rollcall/tests/invocation/harness.rs`. They are not `pub` in
`rollcall::sources` behind a feature: their only consumer is that binary, and a feature would add public items to the
shell.

The stage-1 tests of Section 5.4 need no production instrumentation. The doubles count clock and network calls; store
use is observed through the file system. `run(args, &HostEnvironment, &dyn Clock, &mut dyn NetworkSource) -> Outcome`
suffices under these conditions:

| # | Condition                                                                                                                                                               | Status                                                                                                                                                                                     |
|---|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 2 | `HostEnvironment` has a public constructor taking the working, profile, and executable directories and the `TZ` flag                                                    | Stated: [codebase-design §3.4](codebase-design.md#34-rollcall-invocation-shell) names `HostEnvironment::new` (Section 10.10)                                                               |
| 3 | `Outcome` exposes the typed `Result` carrying `InvocationError` before presentation, so L4 asserts `SampleInspectionFailed { observation: n, .. }` without parsing text | Codebase-design §3.4 requires the typed result; the rest of `Outcome`'s shape belongs to `rust-cli-engineer`                                                                               |
| 4 | The configuration document is located from `args` and `HostEnvironment` only                                                                                            | Stated: `--config` from `args`, otherwise `HostEnvironment.exe_dir\rollcall.toml` ([§11.1](technical-proposal.md#111-contents); codebase-design D2, D20). No environment variable names it |

### 10.5 Persistence seams (T-3, T-4)

| Seam               | Form                                                                                                                                                                                                                                                                                                                                | Production use                                                                  |
|--------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------|
| Deadline (T-4)     | `pub(crate) fn Store::open_with_deadline(dir: &StoreDirectory, deadline: Duration) -> Result<Store, StoreError>`; `pub(crate) const INVOCATION_DEADLINE: Duration` of 10,000 ms. `Store` keeps the deadline, so the backup reservation waits against the same deadline                                                              | `Store::open(dir)` is `open_with_deadline(dir, INVOCATION_DEADLINE)`            |
| Backup steps (T-3) | `pub(crate) trait BackupSteps`, one method per step of [store-design §9.1](store-design.md#91-mechanism) and the removal of §9.2: reserve, create, copy, confirm identity, check integrity, remove, release. Each method's default body performs the production step. `pub(crate) fn backup_with<S: BackupSteps>(…, steps: &mut S)` | `Store::backup` calls `backup_with` with `SystemSteps`, which overrides nothing |

A test implementation of `BackupSteps` overrides one method and keeps the defaults for the rest. That reaches
`CopyFailed` cleanup and `ArtifactUnconfirmed`. Because the seams are `pub(crate)`, their signatures may carry
`rusqlite` and `std::fs::File` types without breaking "No `rusqlite` type appears in a public signature". Two
alternatives are rejected:

- A `#[cfg(test)]` hook: test builds would compile a different backup function from the release build (rule 3).
- A `test-support` feature exposing these items: features unify, so the items would be public in every build that also
  compiles persistence's tests.

Cost: one trait with one production implementation. A defect in the branches it exposes deletes a file Rollcall did
not create (O-3).

### 10.6 Fuzz targets (T-13)

No fuzz package exists, and the workspace declares no `cfg(fuzzing)`. When F-1 and F-2 are added (Section 4.9), their
placement is:

- **Location.** `fuzz/` at the root, a separate workspace with its own `[workspace]` table and committed `Cargo.lock`,
  and `exclude = ["fuzz"]` in the root manifest. It is not a member: its seed generator would request
  `rollcall-core/test-util` as a normal dependency, `libfuzzer-sys` needs the nightly toolchain, and a fifth member
  would fail the edge check.
- **Entry point.** `#[cfg(fuzzing)] #[doc(hidden)] pub mod fuzzing` in `rollcall-persistence`, holding wrapper
  functions over `&[u8]`, `Vec<u8>`, and core types around the `pub(crate)` codec. A release build does not contain it.
  A `pub use` of the `pub(crate)` codec items fails with E0364 (executed), and a Cargo feature would unify into other
  builds.
- **Lint.** `check-cfg = ['cfg(fuzzing)']` in `[workspace.lints.rust]`. Without it, `cfg(fuzzing)` raises
  `unexpected_cfgs` (executed), which the clippy gate's `-D warnings` turns into a failure.

### 10.7 Regression files, fixtures, and host gating

- **Regression files.** Proptest's default `SourceParallel("proptest-regressions")` walks up from the source file to
  the nearest `lib.rs` or `main.rs` and writes into a sibling directory (source: proptest `FileFailurePersistence`
  documentation). Seeds land in `crates/<crate>/proptest-regressions/<module path>.txt` and are committed.
  `.gitattributes` holds `* text=auto`. Whether proptest parses a regression file checked out with CRLF endings is
  unverified; the line `**/proptest-regressions/** text eol=lf` removes the question.
- **Fixtures.** No fixture files. Byte-exact inputs are literals in the test. Configuration text is built in code by
  the harness and written to the temporary directory. If files become necessary, they go in `crates/rollcall/tests/invocation/fixtures/`, located
  through `env!("CARGO_MANIFEST_DIR")`.
- **Windows gating.** Windows-only tests sit in `#[cfg(windows)] mod windows`. `#[cfg_attr(not(windows), ignore)]` is
  rejected for three reasons:
  - the bodies call `cfg(windows)` items and would not compile off Windows;
  - an ignored test counts against the release gate of Section 8.5;
  - `cargo test --workspace -- --ignored` (`AGENTS.md`) would run them off Windows.

  A test that passes only on Windows because it resolves a directory is not gated (Section 3).
- **Inspection on other hosts.** `raw` and `translate` are declared `#[cfg(any(windows, test))]`. On a non-Windows
  build without tests they have no caller. rustc reports an unused `pub(crate)` function as `dead_code` (executed),
  which fails clippy with `-D warnings` on a non-Windows development computer. Under `cfg(test)` they compile and run
  on every host.
- **SC-6.** Core and translation tests run in all three required Windows jobs, one per supported configuration.

### 10.8 Process isolation

No test sets an environment variable in its own process. Under edition 2024, `std::env::set_var` is `unsafe` (source:
the Rust 2024 edition guide), so doing so would put `unsafe` blocks in shell test code, against
[§12.3](technical-proposal.md#123-rationale) item 4. The one test that needs a variable,
`host_environment_read_detects_tz`, sets it on the built binary through `std::process::Command::env` (Section 5.4).
No test re-executes itself.

### 10.9 Dependency-edge check

`workspace_dependency_graph_matches_spec` lives in `crates/rollcall/tests/architecture.rs`. It runs
`env!("CARGO")` with `metadata --format-version 1 --no-deps --locked --offline --manifest-path` set to the workspace
manifest, found from `env!("CARGO_MANIFEST_DIR")`. Cargo sets `CARGO` for the crates it compiles and for `cargo test`
runs (source: The Cargo Book, "Environment variables"). The JSON is parsed with
`serde_json`, a dev-dependency of `rollcall`, and checked against the rules of Section 8.3. An `xtask` is rejected: it
adds a member and does not run under `cargo test`.

Each rule is a function that takes the metadata JSON as a value. Unit tests feed it fixtures, each holding one
violation, and assert that it is reported, which proves the check can fail.

### 10.10 Placement stated in codebase-design

[`codebase-design.md`](codebase-design.md) states this placement in these sections.

| Section | Statement |
|---------|-----------|
| §3.1 | Core contains no target-dependent `cfg` attribute; its only `cfg` predicates are `test` and `feature = "test-util"`; module `test_util` |
| §3.2 | `raw` and `translate` compile under `cfg(any(windows, test))` |
| §3.3 | `pub(crate)` seams `Store::open_with_deadline` and `BackupSteps` |
| §3.4 | `HostEnvironment::new`; `Outcome` exposes the typed result; `tests/` holds `invocation/` and `architecture.rs` |
| §6 | Core row: "no target-dependent `cfg`"; inspection row: `raw` and `translate` under `cfg(any(windows, test))` |

### 10.11 Costs and open items

**Costs.**

- A new integration subject touches two files: the module and its `mod` line.
- Rule 1 of Section 10.3 is enforced by review only.
- `serde_json` adds packages to `Cargo.lock`; the count is measured at S2.

**Open items.**

| Item | What settles it |
|------|-----------------|
| Link time per integration binary with bundled SQLite, per target | A measurement in the Calendar slice |
| Whether proptest accepts CRLF regression files | One run in the Diagnose slice on Windows, or the `.gitattributes` line of Section 10.7 |
| The shape of `Outcome` (condition 3 of Section 10.4) | `rust-cli-engineer` |

---

## 11. Objections

| ID    | Flaw                                                                                                                                                                                                                                                                                                                       | Basis                                                                                                                                                                                                                                                                                                  | Premise                                                                                                                | Consequence                                                                                                                                                                                                                                               | Reversibility                                        | Status                                                                                                                                                                                             |
|-------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| T-3   | Persistence has no fault-injection or interleaving seam. The backup failure branches cannot be reached through the public API: `CopyFailed` cleanup, `CopyAndRemovalFailed`, `ArtifactUnconfirmed`, `ReservationNotConfirmed`, and `Release`. Neither can the pinned-path window, nor a deterministic test of §9.2 item 3. | Inferred: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) runs the backup steps in one function, and [§4](codebase-design.md#4-seams-between-the-core-and-inputoutput) lists no persistence seam; `VACUUM INTO` and `integrity_check` cannot be made to fail from outside on demand | No test-only hook is added                                                                                             | The branches that implement "remove that file and no other" ship untested. A defect there deletes a file Rollcall did not create (O-3: irreversible).                                                                                                     | Reversible                                           | Section 10.5: `pub(crate)` trait `BackupSteps`, on the production path, reaches `CopyFailed` cleanup and `ArtifactUnconfirmed`. §9.2 item 3 is not tested (Section 4.3)                            |
| T-4   | The 10,000 ms invocation deadline is a constant with no override.                                                                                                                                                                                                                                                          | Inferred from [store-design §7.2](store-design.md#72-bounded-wait-d12) ("a persistence constant")                                                                                                                                                                                                      | Tests reach the deadline through the public API                                                                        | Each of the 2 deadline-reaching tests of Section 5.3 waits at least 10,000 ms, and up to about 11,000 ms by the measured overshoot: about 22 s in all instead of about 6.5 s with $D = 3{,}000$ ms (inferred). The alternative is fewer contention tests. | Reversible                                           | Section 10.5: `pub(crate) Store::open_with_deadline`                                                                                                                                               |
| T-5   | No operation decodes a stored snapshot or profile. SC-1 over stored records, and the decode-time T checks of I10, I12, and I13, run only in tests. The strict decoder is exercised only by the SC-1 example.                                                                                                               | Verified: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) public surface; [store-design §4.4](store-design.md#44-canonical-encodings) ("the strict decoder has not been executed"); O-4                                                                                             | Q-2 is deferred                                                                                                        | A codec defect that writes bytes the decoder rejects, or decodes differently, stays invisible in the field until an audit reads permanent records.                                                                                                        | Costly to reverse (append-only records)              | Mitigated by the SC-1 example, by P-2, and by the golden-bytes tests (Section 5.3). Decoder-strictness tests and F-1 and F-2 are added with a verify operation (Q-2; Section 4.9)                  |
| T-6   | The translation of an empty search-list text, and of consecutive spaces, is unspecified. "Reports every value, including empty" and "space split" admit at least two outputs. The translation carries no version.                                                                                                          | Inferred: [§6.1](technical-proposal.md#61-from-the-host-to-suffix-candidates); [§13.1](technical-proposal.md#131-network-sources-and-their-translation) ("no other separator was observed"); [codebase-design §3.2](codebase-design.md#32-rollcall-inspection)                                         | A Windows report contains `""` or a doubled space                                                                      | The test oracle is undefined. Snapshots stored by two plausible implementations differ permanently, and a later correction changes new snapshots without any recorded marker.                                                                             | Costly to reverse (append-only records)              | Open, for the proposal owner                                                                                                                                                                       |
| T-7   | The pre-open header check runs before SQLite recovers a hot rollback journal, including after an interrupted creation transaction.                                                                                                                                                                                         | Inferred: [store-design §5.1](store-design.md#51-open-sequence) steps 2 and 6; creation runs in rollback mode; a power loss can persist pages out of order                                                                                                                                             | A power loss during creation leaves a file of 100 bytes or more whose bytes 68–71 are not `ROLL`, beside a hot journal | That store is refused as `NotARollcallStore` on every later open, although it holds no records. The user must delete it.                                                                                                                                  | Reversible (no records exist)                        | Open, for `rust-sqlite-engineer`; recorded as store-design question 10. Test: `open_after_interrupted_creation`, with a fabricated file and journal                                                |
| T-10  | No job runs x64 natively on Windows 11. x64 on Windows 11 runs only under emulation, and native x64 runs on Server 2025.                                                                                                                                                                                                   | Verified: `.github/workflows/ci.yml:26–34`; A-4                                                                                                                                                                                                                                                        | SC-6 allows emulation with disclosure                                                                                  | A-4 stays an assumption, and a native-x64-only reader defect is not caught by CI.                                                                                                                                                                         | Reversible                                           | Accepted under SC-6. The developer's computer runs Windows 11 x64 natively, and the manual reader check of Section 5.2 runs there. Whether a hosted Windows 11 x64 image exists is open question 7 |
| T-12  | `.gitignore` does not ignore `*.sqlite3`, the store's file extension (D11).                                                                                                                                                                                                                                                | Verified: `.gitignore:27–35`                                                                                                                                                                                                                                                                           | A developer sets the store directory inside the clone                                                                  | A store holding location history (R-3) can be committed.                                                                                                                                                                                                  | Costly to reverse (published history)                | Open                                                                                                                                                                                               |
| T-13  | Fuzz targets F-1 and F-2 need entry points that are private: the codec module is private.                                                                                                                                                                                                                                  | Verified: [codebase-design §3.3](codebase-design.md#33-rollcall-persistence) ("`codec` (private)")                                                                                                                                                                                                     | Fuzz targets live in a separate crate                                                                                  | The decoder, whose injectivity carries run-length deduplication, cannot be fuzzed.                                                                                                                                                                        | Reversible                                           | Section 10.6 states the entry point used when F-1 and F-2 are added (Section 4.9)                                                                                                                  |
| PT-2  | An SC-1 replay whose oracle is `classify`, with one snapshot per case and no control of the office share, never exercises the provenance and deduplication paths.                                                                                                                                                          | Inferred: [store-design §4.5](store-design.md#45-why-one-blob-per-snapshot-and-run-length-deduplication)                                                                                                                                                                                               | No constructed sequence                                                                                                | The SC-1 test passes while provenance and deduplication go untested                                                                                                                                                                                       | Costly to reverse (append-only records)              | The SC-1 example appends A, A, B, a failure, and A, and compares with the appended values and with the expected row counts (Section 5.3)                                                           |
| PT-3  | A test that compares two calls of `classify` cannot fail, because `classify` is pure.                                                                                                                                                                                                                                      | Inferred: [codebase-design §3.1](codebase-design.md#31-rollcall-core) (the core performs no I/O)                                                                                                                                                                                                       | Such a test is counted as SC-1 evidence                                                                                | One test asserts no behavior                                                                                                                                                                                                                              | Reversible                                           | No such test (Section 4.8.4); SC-1 cites the SC-1 example, P-2, and P-5                                                                                                                            |
| PT-4  | Sampling the enumerable domains of daily qualification (2,601 rows) and quarters (40,000) reaches boundary cases only by chance.                                                                                                                                                                                           | Inferred from the domain sizes                                                                                                                                                                                                                                                                         | —                                                                                                                      | A boundary defect passes                                                                                                                                                                                                                                  | Reversible                                           | Exhaustive tables (Section 4.8.4), timed on the emulated x64 job                                                                                                                                   |
| PT-5  | A regression test that checks only that each reported number is a regression passes a function that reports none of them, or misses some.                                                                                                                                                                                  | Inferred from [§7.4](technical-proposal.md#74-timestamp-regressions)                                                                                                                                                                                                                                   | —                                                                                                                      | A function that misses regressions passes                                                                                                                                                                                                                 | Reversible                                           | Each `timestamp_regressions_*` example asserts the full set of reported numbers (Section 5.1)                                                                                                      |
| PT-7  | The DDL CHECKs `length(reason) >= 1` and `length(pattern_text) >= 1` reject nonempty text that begins with U+0000, which the core constructors accept.                                                                                                                                                                     | Verified: executed on SQLite 3.47.1 (Section 13); SQLite documents that `length(X)` counts characters "prior to the first NUL character" (source); not executed on 3.55.0; [store-design §4.1](store-design.md#41-tables-and-index)                                                                    | U+0000 is valid in a reason (I15) and in a pattern (§2.4)                                                              | A set-correction with such a reason fails with a store error; a configured pattern beginning with U+0000 makes every sample fail to store its profile                                                                                                     | Reversible                                           | Open: question 18; recorded as store-design O-5 and question 9; tests `ddl_and_core_agree_on_*_beginning_with_u0000` (Section 4.2)                                                                 |
| PT-8  | Matching rules v1 are frozen once a release stores observations, and the example table of Section 5.1 holds one case per rule.                                                                                                                                                                                             | Verified: [codebase-design §3.1](codebase-design.md#31-rollcall-core) ("frozen once a release stores observations")                                                                                                                                                                                    | v1 stores observations                                                                                                 | A folding or boundary defect becomes permanent verdicts ([§6.3](technical-proposal.md#63-fixed-verdicts))                                                                                                                                                 | Costly to reverse (append-only records)              | P-13; `classify_accepts_4096_unit_candidate` covers text longer than S-1 generates (Section 5.1)                                                                                                   |
| PT-9  | The local date depends on floor division of the captured second; truncation toward zero gives a different date for instants with a negative fractional second.                                                                                                                                                             | Verified: [store-design §4.3](store-design.md#43-encoding-decisions) (floor convention)                                                                                                                                                                                                                | Truncation is used                                                                                                     | Instants with negative fractional seconds receive the wrong local date at midnight, stored permanently                                                                                                                                                    | Costly to reverse (append-only records)              | Accepted: the system clock produces no instant before 1970-01-01, where the two conventions differ. P-4 is added when an instant comes from another source (Section 4.9)                           |
| PT-10 | A fuzz target for `translate` repeats example coverage: `translate` consumes a structured `RawReport` and parses no bytes, while a fuzz target costs a nightly run and an entry point.                                                                                                                                     | Inferred: [codebase-design §3.2](codebase-design.md#32-rollcall-inspection) (`translate(RawReport)`)                                                                                                                                                                                                   | —                                                                                                                      | A nightly run and a `cfg(fuzzing)` re-export, with no added coverage                                                                                                                                                                                      | Reversible                                           | `translate` has no fuzz target (Section 4.8.4)                                                                                                                                                     |
| PT-12 | The 27-row SC-3 table does not show how reports add up per date ([§7.3](technical-proposal.md#73-quarterly-progress): each date at most once; future dates count).                                                                                                                                                         | Inferred: Section 4.6 lists examples only                                                                                                                                                                                                                                                              | —                                                                                                                      | Double counting a holiday that also has a correction passes the SC-3 table                                                                                                                                                                                | Reversible                                           | `quarter_summary_counts_future_weekday_holiday_and_correction` (Section 4.6)                                                                                                                       |
| AR-2  | Core unit tests are `#[cfg(test)]` and `test_util` is `cfg(any(test, feature = "test-util"))`, so a rule that the core contains no `cfg` attribute at all forbids core unit tests.                                                                                                                                         | Verified: [codebase-design §3.1](codebase-design.md#31-rollcall-core) and [§6](codebase-design.md#6-containment-of-windows-specific-code)                                                                                                                                                              | The rule is read literally                                                                                             | A reviewer applying it blocks the first core tests                                                                                                                                                                                                        | Reversible                                           | Codebase-design §3.1 and §6 forbid only target-dependent `cfg` (Section 10.10)                                                                                                                     |
| AR-3  | `raw` and `translate` compiled on every host have no caller on non-Windows, non-test builds and raise `dead_code`, which clippy with `-D warnings` turns into a failure off Windows.                                                                                                                                       | Verified: executed (rustc 1.100.0 warns on an unused `pub(crate)` fn); [codebase-design §3.2](codebase-design.md#32-rollcall-inspection); `ci.yml:37` `-D warnings`                                                                                                                                    | `translate` is called only by `cfg(windows)` `inspect`                                                                 | Clippy fails off Windows from the Diagnose slice onward, or a blanket `allow` is added                                                                                                                                                                    | Reversible                                           | Compiled under `cfg(any(windows, test))` (Section 10.7)                                                                                                                                            |
| AR-5  | A dev-only `rollcall-test-support` crate cannot serve the core's own L1 properties: its values have the types of a second compilation of `rollcall-core`.                                                                                                                                                                  | Verified: executed, E0308 "expected `Thing`, found `core_x::Thing`"                                                                                                                                                                                                                                    | Core properties stay at L1, as Section 4.8.1 assigns                                                                   | P-5 and P-13 move to L2, which needs every item they touch to be public, or the strategies are copied                                                                                                                                                     | Reversible                                           | The `test-util` feature (Section 10.3)                                                                                                                                                             |
| AR-6  | `test-util` is on for every target of a command that builds dev targets, including the `rollcall` binary that L5 runs. L5's binary has a different feature set from the release binary.                                                                                                                                    | Verified: executed, `cargo build --workspace --all-targets` compiled core once with `feature="test-util"`; `--release -p` and `--release --workspace` without it                                                                                                                                       | `test_util` changes an existing item's behavior                                                                        | L5 passes on a binary that behaves differently from the shipped one                                                                                                                                                                                       | Reversible                                           | Accepted with the additivity rule (10.3 rule 2) and the review rule (10.3 rule 3)                                                                                                                  |
| AR-7  | Inside `rollcall-core`, `test_util` can reach `pub(crate)` items. Nothing in the compiler confines builders to the public fallible constructors.                                                                                                                                                                           | Inferred from Rust privacy: a module sees its own crate's `pub(crate)` items                                                                                                                                                                                                                           | A builder bypasses a constructor                                                                                       | Strategies produce values production code cannot create; persistence tests pass on impossible records or miss rejections                                                                                                                                  | Reversible                                           | Accepted; review rule (10.3 rule 1)                                                                                                                                                                |
| AR-10 | `run()` suffices for L4 only if `HostEnvironment` has a public constructor, `Outcome` exposes the typed `InvocationError`, and the configuration document is located from `args` and `HostEnvironment` only. The third is unstated, and the rest of `Outcome`'s shape is undefined.                                        | Verified: [codebase-design §3.4](codebase-design.md#34-rollcall-invocation-shell); Section 5.4; technical-proposal.md:805, :1056                                                                                                                                                                       | Either open part is decided otherwise                                                                                  | The `SampleInspectionFailed { observation: n, .. }` assertions and stage-1 tests cannot be written as Section 5.4 specifies                                                                                                                               | Reversible before the Spine signatures; costly after | Narrowed: codebase-design §3.4 states the first two (Section 10.10), and D2 and D20 state the third; `Outcome`'s shape belongs to `rust-cli-engineer`                                              |
| AR-14 | A `#[cfg(test)]` backup hook makes tests exercise a different backup function from the release build.                                                                                                                                                                                                                      | Inferred: with `cfg(test)`, the production instantiation is compiled only in non-test builds                                                                                                                                                                                                           | The hook is cfg-gated                                                                                                  | Tests pass on code the release does not contain                                                                                                                                                                                                           | Reversible                                           | `BackupSteps` is a `pub(crate)` generic on the production path (Section 10.5)                                                                                                                      |

**The strongest objection to this plan.** "It specifies tests for code that does not exist, against three undecided
decisions, and it asks for seams that complicate the design for the sake of tests."

The answer has three parts:

1. The plan names each blocked test and its blocking decision instead of guessing at an oracle.
2. The two seams it asks for (T-3, T-4) are `pub(crate)`, on the production path, and change no public API
   (Section 10.5). The branches T-3 exposes decide whether Rollcall deletes a file it did not create.
3. Without T-4, the same tests cost about 15.5 s more per job (inferred). That figure is the difference between the
   two totals in T-4.

---

## 12. Open questions

| #  | Question                                                                                                                                   | What would settle it                                    | Blocks                                          |
|----|--------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------|-------------------------------------------------|
| 4  | The definition of whitespace in patterns (D19)                                                                                            | Decision D19                                            | Part of the pattern table                        |
| 5  | Translation of `""` and doubled spaces (T-6)                                                                                               | The proposal owner                                       | `translate_empty_and_double_space`, P-10        |
| 6  | Is contention during the reservation `StoreError::Contention` or `BackupError::ReservationNotConfirmed`?                                  | `rust-sqlite-engineer`                                  | The reservation-failure test                    |
| 7  | Does a hosted Windows 11 x64 runner image exist?                                                                                           | The hosted-runner image list                            | T-10                                            |
| 11 | Does `Swatinem/rust-cache` key on the toolchain and `Cargo.lock`, as the matrix assumes?                                                  | That action's documentation for the pinned SHA          | Cache correctness                                |
| 12 | Build time of the bundled SQLite C source and debug-mode persistence test time, per target                                                | A measurement in the Calendar slice                     | Section 8.10                                    |
| 15 | Command-line contract: exit-status values and output                                                                                      | `rust-cli-engineer`                                     | L5 assertions beyond success or failure         |
| 16 | Soundness testing of `reader`'s `unsafe` code                                                                                             | `rust-unsafe-engineer`                                  | None in this plan                                |
| 17 | Format of `artifact_file_name`, and the resolution at which it carries the instant                                                        | Proposal owner (§8) or `rust-architect`                 | Expected names in any `artifact_file_name_*` test that compares a literal |
| 18 | Is U+0000 valid in a correction reason and in a pattern? The DDL `length()` CHECKs reject text that begins with it (PT-7)                 | `rust-sqlite-engineer` with the proposal owner           | U+0000 in S-2; `ddl_and_core_agree_on_*_beginning_with_u0000` |

---

## 13. Method and evidence

**Measurement basis.** The measurements of the current suite and of continuous integration were taken on `main` at the
basis date, 2026-12-11.

**Property checks.** Executed: on SQLite 3.47.1 (Python's bundled copy), `CHECK (length(r) >= 1)` in a `STRICT` table
rejected `'\x00'` and `'\x00abc'` and accepted `'a\x00b'`, whose `length` was 1. The pinned SQLite 3.55.0 was not
available on the host.

**Placement checks.** Cargo and rustc behavior was executed in a scratch workspace outside the repository with rustc and
Cargo 1.100.0, edition 2024, `resolver = "3"`, path dependencies only. Section 10.10 lists where codebase-design states
the placement.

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

Each `cargo` command ran with `RUSTUP_AUTO_INSTALL=0`. No tool or component was installed.
