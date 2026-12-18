# Tests still to write

Each row is a test that the code does not have. **Delete a row when its test exists, and delete this file when it is
empty.** [`testing.md`](testing.md) states the policy. Names are suggestions. A name listed without detail says all
there is to know.

---

## Every slice

- Ban `std::panic::catch_unwind` in every `clippy.toml`. A defect must end the invocation, and this keeps it so without
  a test that triggers a defect.
- Every failure test asserts the resource that the error names, such as the path, number, or setting, not only the
  variant.

---

## Declarations

### Schema

One table-driven test runs each statement through a raw connection and checks the message or constraint that rejects it.
The statements can be ported from the `constraints` command on the branch `probes/store-design`.

| Rejected                              | Cases                                                                                          |
|---------------------------------------|------------------------------------------------------------------------------------------------|
| Observation number                    | 0; a duplicate; one not above the highest                                                      |
| Update, delete, or replace            | Each of the 5 append-only tables × `UPDATE`, `DELETE`, `INSERT OR REPLACE`                     |
| Instant and offset                    | A second outside the range; offset 93,600                                                      |
| Dates                                 | `2026-02-30`, `2026-1-01`, `2026-01-01T00`, the integer `20260101`. `2024-02-29` is accepted   |
| Evidence                              | Both a snapshot and a failure; neither; an error code of 0; an error code with no step; a step of 0 or 65 characters or with `A` |
| Match                                 | Only some positions present; a match with no snapshot; a pattern position outside the profile  |
| Profile                               | A gap in pattern positions; a gap in exclusion positions; an observation whose profile has no pattern |
| Override                              | An empty reason                                                                                |
| Backup reservation                    | A decrease; a second row; a delete; a number past the maximum                                  |

- `schema_text_matches_constants_after_create_and_vacuum_into`
- `connection_settings_are_applied`: foreign keys on, trusted schema off, defensive on, double-quoted strings off, WAL,
  `synchronous` 1.
- `ddl_and_declarations_agree_on_reason_beginning_with_u0000` and `ddl_and_detection_agree_on_pattern_beginning_with_u0000`: blocked
  until it is decided whether U+0000 is valid. The schema rejects text that begins with it, because SQLite's `length()`
  stops at the first NUL. Declarations (for a reason) and Detection (for a pattern) accept it.

### Opening

Every refusal also asserts that the file's bytes are unchanged and that no `-wal` file appeared.

| Test                                       | Setup                                                        | Expected                        |
|--------------------------------------------|--------------------------------------------------------------|---------------------------------|
| `open_creates_missing_directory_and_store` | No store directory                                           | Created, with Rollcall's identity |
| `open_treats_zero_length_file_as_new`      | An empty file                                                | Created                         |
| `open_refuses_short_file`                  | 50 bytes                                                     | Not a Rollcall store            |
| `open_refuses_foreign_header`              | 100 bytes, no SQLite magic                                   | Not a Rollcall store            |
| `open_refuses_foreign_application_id`      | A database with another identifier; one with 0 and a table   | Not a Rollcall store            |
| `open_refuses_wrong_user_version`          | Version 2                                                    | Incompatible structure          |
| `open_detects_dropped_trigger`             | A trigger dropped through a raw connection                   | Incompatible structure          |
| `open_after_interrupted_creation`          | A partial file beside a fabricated rollback journal          | Undecided: the header check may refuse a store that SQLite could recover |
| `unusable_directory_reports_path`          | The store directory's path is a file                         | A failure that carries the path |

### Waiting

Use a deadline $D = 3{,}000$ ms. A test that waits for the deadline asserts an elapsed time from $D$ to $1.5D + 1{,}000$
ms. The upper bound must stay below $2D$, to tell one deadline from two consecutive timeouts.

| Test                                     | Another connection holds                    | Expected                                  |
|------------------------------------------|---------------------------------------------|-------------------------------------------|
| `write_reports_contention_after_deadline` | The write lock                             | Contention, within the bounds             |
| `write_waits_for_released_lock`          | The write lock, released after 200 ms       | Success after at least 200 ms, before $D$ |
| `deadline_spans_all_waiting_statements`  | The write lock, across both open and write  | One failure within the bounds. Only this test catches a timeout that is not reset before each statement |

### Operations

- Store: `set_override_upserts`, `add_holiday_twice_keeps_one_row`, `remove_*_returns_removal`,
  `list_overrides_bounds` (none, lower, upper, both; inclusive).
- `iso_date_text_round_trips_and_sorts`: all 3,652,425 dates. If it takes more than 10 s on the emulated job (an
  arbitrary bound), replace it with a property.
- End to end: `set_override_replaces_status_and_reason`, `set_override_without_reason_clears_reason`,
  `remove_override_reports_absent`, `list_overrides_ascending_with_inclusive_bounds`, `add_holiday_is_idempotent`,
  `remove_holiday_reports_absent`, `list_holidays_ascending_possibly_empty`.
- `relative_store_directory_resolves_against_config_directory`,
  `relative_config_path_resolves_against_working_directory`, `default_config_is_beside_executable`.
- `unusable_store_location_is_reported`, and `unusable_directory_does_not_fall_back`: afterward the temporary tree holds
  only what the test created.

---

## Diagnose

### Core

- `local_date_west_of_utc_crosses_midnight` and `local_date_east_of_utc`: `2026-12-11T04:30:00Z` is 2026-12-10 at −05:00
  and 2026-12-11 at +09:00.

### Detection

- `inspection_step_grammar`: 1 and 64 characters are accepted; 0, 65, and `A` are rejected.
- `win32_error_code_rejects_zero`.

Matching, as one table:

| Pattern          | Suffix                   | Match | Rule                        |
|------------------|--------------------------|-------|-----------------------------|
| `corp.example`   | `CORP.Example`           | yes   | ASCII letters fold          |
| `corp.example`   | `corp.example.`          | yes   | One trailing dot is removed |
| `corp.example`   | `corp.example..`         | no    | Malformed after removal     |
| `*.corp.example` | `a.b.corp.example`       | yes   | One or more labels          |
| `*.corp.example` | `corp.example`           | no    | The base name is excluded   |
| `*.corp.example` | `evil-corp.example`      | no    | Label boundary              |
| `corp.example`   | (empty)                  | no    | Empty matches nothing       |
| `corp.example`   | A lone surrogate, 0xD800 | no    | Ill-formed text is malformed |
| `ß.example`      | `SS.example`             | no    | Only A–Z fold               |
| `*.corp.example` | `a b.corp.example`       | no    | White space is malformed    |
| `corp.example`   | `corp.example` U+3000    | no    | White space is malformed    |

- `classify_first_adapter_wins`, `classify_first_candidate_within_adapter_wins`,
  `classify_first_pattern_in_list_order_wins`, `classify_skips_excluded_adapter_by_exact_name`,
  `classify_ignores_unadmitted_source` (each source alone), `classify_empty_snapshot_is_office_not_detected`,
  `classification_trace_lists_every_adapter_and_candidate`.
- `classify_exclusion_is_exact_not_prefix`: `Microsoft Hyper-V Network Adapter` does not exclude
  `Microsoft Hyper-V Network Adapter #3`.
- `classify_accepts_4096_unit_candidate`: 4,096 units of `a`, then of 0xD800, against `corp.example`. No panic, and the
  verdict is office not detected. Any network the host joins can supply this text, and a panic would lose the sample.

### Detection properties

**`classification_is_first_admissible_match`.** A returned match is on an adapter that is not excluded, a source that is
admitted, and a pattern that matches, and no earlier combination in adapter, candidate, pattern order matches. With no
match, no combination matches. The oracle tries every combination. Also: appending adapters or patterns changes nothing,
and prepending an excluded adapter shifts the adapter position by 1. It must fail when the pattern loop is outermost,
when exclusion uses a prefix, and when the last match is returned.

**Matching rules v1.** Each generated input carries its expected result:

- *Match:* the pattern's own text, with ASCII case flipped, or with one trailing dot; for `*.b`, any labels in front of
  `b`.
- *No match:* the base name alone; text joined to the base without a dot; two trailing dots; an empty label; a label in
  front of an exact pattern; `k` or `K` replaced by U+212A, `s` or `S` by U+017F, `i` by U+0131; a lone surrogate
  inserted anywhere, or in place of U+FFFD.
- *Invalid pattern:* one change to a valid one: a misplaced `*`, `..`, a trailing dot, or one of U+0009, U+000A, U+000C,
  U+000D, U+0020.

It must fail under full Unicode case folding, a suffix check without a label boundary, removal of every trailing dot,
and lossy UTF-16 decoding.

**Generators,** shared with persistence. Snapshots: 0–4 adapters, 0–4 candidates, 0–2 addresses; text of 0–8 units from
ASCII letters, `-`, and `.`, from any `u16`, and from a mix with U+0000, surrogates, U+FFFD, U+FFFF, U+212A, U+017F,
U+0130, U+0131, and U+00DF; for the codec also 127–129 units, where the length grows to two bytes. Half of the
candidates derive from a pattern. Profiles: 1–4 valid patterns, every source setting, 0–2 exclusions. Choose a dependent
value by index rather than with `prop_flat_map`, so that each part shrinks on its own. Run 4 times the default number of
cases.

Add `**/proptest-regressions/** text eol=lf` to `.gitattributes` with the first property.

### Inspection

Build raw reports by hand from observed values: `Ethernet 5`, `Loopback Pseudo-Interface 1`,
`Microsoft Hyper-V Network Adapter #3`, `PROBE-UPPER.Rollcall.Test`, `probe-dot.rollcall.test.`.

- `translate_drops_adapters_that_are_not_up`, `translate_preserves_adapter_order`,
  `translate_preserves_case_and_trailing_dot`, `translate_retains_empty_primary`, `translate_retains_repeated_values`.
- `translate_emits_primary_then_interface_search_then_enumeration_suffixes`: `p.test`, then `c.test a.test` split on the
  space, then `e.test`.
- `translate_keeps_ill_formed_utf16`: the name `[0x0045, 0xD800]` is unchanged.
- `translate_empty_and_double_space`: blocked until it is decided what an empty search list and a doubled space produce.
- `read_error_maps_to_inspection_failure`: code 87, and every step name passes Detection's check.
- `inspect_completes_on_this_host` (Windows): at least 1 adapter; prints the snapshot for the check by hand.

### Shell

- `diagnose_reports_every_adapter_exclusion_admission_and_match`, `diagnose_never_opens_store`,
  `diagnose_reports_inspection_failure_without_storing`, `capture_called_at_most_once`.
- `unresolvable_timezone_touches_nothing`: 1 clock call, 0 network calls, no store.
- `system_clock_captures_with_resolvable_timezone` and `binary_diagnose_runs_with_real_sources` (Windows).

---

## Sample

- Detection: `observation_number_rejects_zero`; a stored observation whose match lies outside its snapshot or profile is
  rejected.
- `qualify_threshold_2`: no observations; 1 office of 3 is below; 2 office qualifies.
- `qualify_all_counts_to_16`: every office count up to every total up to 16, for thresholds 1 to 17 (2,601 rows). More
  office observations never lower the result, and a higher threshold never raises it.
- Codec property: decoding an encoded snapshot or profile returns the original (`snapshot_codec_round_trips`,
  `content_key_round_trips`). It must fail when a text's length is written in bytes or a source byte is dropped.
- `snapshot_encoding_matches_golden_bytes` and `content_key_matches_golden_bytes`: expected bytes written by hand from
  the format. A round trip cannot detect a changed format, because both directions change together. Use 2 adapters, one
  with an empty primary candidate and one with a lone surrogate and an address; and 2 patterns with 1 exclusion.
- `empty_snapshot_encodes_as_0100`.
- `stored_observations_replay_to_recorded_provenance`: append snapshots A, A, B, a failure, A. Each decodes to what was
  appended, classifying it again gives the stored match, and the store holds 3 snapshot rows and 1 profile row.
- `append_assigns_strictly_increasing_numbers`, `append_returns_number_and_day_counts`,
  `run_length_reuses_identical_consecutive_snapshot`, `profile_deduplicated_by_content_key`.
- `failed_append_leaves_no_rows`: a trigger aborts the observation after its profile and snapshot were inserted.
- `open_applies_stale_wal`: copy a store and its `-wal` file while 3 observations are not yet checkpointed. The copy
  reports 3.
- `two_writers_interleave_without_loss`: 2 threads, 200 appends each, 400 distinct numbers.
- End to end: `sample_reports_verdict_date_counts_and_qualification`, `sample_counts_include_new_observation`,
  `sample_inspects_exactly_once`, `sample_and_diagnose_agree_on_verdict_and_provenance`,
  `changed_detection_settings_do_not_reclassify_past_samples`.
- `sample_stores_failed_inspection_before_reporting`: a failed sample, then an office-not-detected one on the same date.
  The second has the next number, a total of 2, and an office count of 0.
- `sample_reports_storage_failure_when_failed_inspection_cannot_be_stored`: the store directory's path is a file.

---

## Reports

- `effective_attendance_all_27_combinations`: 14 office, 13 remote. Holidays: Wednesday 2026-12-09 and Saturday
  2026-12-12.
- `quarter_containing_boundaries`: 2026-03-31 is in Q1 and 2026-04-01 in Q2.
- `quarters_0000_to_9999`: first day, last day, and length of all 40,000, each next to the following one. The leap rule
  is written in the test.
- Days left, from 2026-12-11: 2026-Q4 gives 21, 2027-Q1 gives 90, 2026-Q3 gives 0.
- `days_still_required_saturates_at_zero`: a quota of 13 with 15 office days.
- `timestamp_regressions_first_is_never`, `timestamp_regressions_equal_instant_is_not`,
  `timestamp_regressions_backward_across_midnight`, and `timestamp_regressions_dst_repeated_hour_is_not` (`01:30-04:00`
  then `01:10-05:00` on 2026-11-01). Each asserts the complete set of reported numbers, because a function that misses
  some would otherwise pass.
- `record_view_rejects_disagreeing_local_date`.
- End to end: `quarter_summary_counts_days_left_from_invocation_date`,
  `quarter_summary_without_a_quarter_selects_the_quarter_of_the_invocation_date`,
  `quarter_summary_with_a_quarter_selects_that_quarter`,
  `daily_history_includes_dates_without_observations`, `daily_history_lists_regression_numbers`,
  `changed_threshold_reassesses_past_dates`. The quarter summary lists only weekday holidays.
- `quarter_summary_counts_future_weekday_holiday_and_override`: a holiday that also has an override counts once.

---

## Backup

- `next_after_none_is_1`.
- `artifact_file_name_is_utc`: the same instant at −05:00 and +09:00 gives the same name.
- `artifact_file_name_is_windows_legal`: none of `<>:"/\|?*` or U+0000–U+001F, and no trailing dot or space.
- `backup_artifact_is_standalone`: 10,000 observations. The copy opens alone and read-only, passes `integrity_check` and
  `foreign_key_check`, has 1 in header bytes 18 and 19, and has no `-wal` file.
- `backup_includes_every_commit_before_copy`.
- `backup_refuses_existing_destination_and_leaves_it_untouched`: the next backup gets number 2.
- `backup_refuses_missing_destination_directory`: the directory is still absent afterward.
- `failed_backup_consumes_its_number`.
- With a failing backup step: `failed_copy_removes_only_created_file` and `unconfirmed_identity_leaves_file_in_place`.
- End to end: `backup_reports_path_and_number`, `backup_uses_invocation_destination_override`.

---

## Not yet worth writing

Add each group when its condition holds.

| Tests                                                                                     | Add when                                                       |
|-------------------------------------------------------------------------------------------|----------------------------------------------------------------|
| The decoder rejects every malformed snapshot and profile, with fuzz targets for both; replay over generated sequences of appends | An operation decodes stored snapshots or profiles |
| `local_date` over the whole range of `jiff`, including instants before 1970               | An instant comes from a source other than the system clock     |
| Reports and timestamp regressions against a simple model, over generated records          | A defect is found that the examples miss                       |
| `translate` against a model                                                               | The empty and doubled separators are decided                   |
| A state-machine model of the store                                                        | A defect is found that only a sequence of operations reveals   |
| Sample and diagnose agree over generated inputs                                           | They disagree in use                                           |
| `backup_artifact_passes_integrity_check_with_concurrent_writer`, `concurrent_backups_receive_distinct_numbers` | Backups are scheduled                     |
| `destination_is_pinned_during_copy`                                                       | Another program writes to the backup directory                 |
| `killed_appender_leaves_whole_observations`, `killed_backup_leaves_files_and_consumes_number` | A record is found damaged after an interruption            |
| `concurrent_first_opens_create_once`                                                      | Creating a store fails in use                                  |
| `live_mode_switch_fails_at_once_beside_writer`, `live_mode_switch_waits_then_fails_beside_reader`, `live_mode_switch_proceeds_beside_idle_connection` | Contention is reported in use |
| `reader_agrees_with_get_dnsclient`, `reader_reports_injected_suffixes_in_order`           | The check by hand disagrees, or the reader changes after it    |
