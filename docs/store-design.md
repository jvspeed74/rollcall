# Rollcall: Preliminary Store Design

| ---        | ---                                                                                                    |
|------------|--------------------------------------------------------------------------------------------------------|
| **Status** | Preliminary; not yet reviewed                                                                          |
| **Date**   | 2026-12-11                                                                                             |
| **Basis**  | [`technical-proposal.md`](technical-proposal.md) at `d8d83bb`, which includes the amendments of O-A (Section 11.1); [`codebase-design.md`](codebase-design.md) |
| **Scope**  | The store's logical record model, physical schema, connection configuration, transactions, backup, and queries |

The store is the one place where Rollcall's evidence lives, and the proposal fixes what it must guarantee
([§9](technical-proposal.md#9-persistence-and-backup)): append-only observations, atomic changes, consistent reports,
validation on read, a durable backup sequence, and refusal of any store it cannot identify. The proposal leaves the
store's structure to detailed design ([§19](technical-proposal.md#19-deferred-to-detailed-design)). This document
supplies that structure for the `rollcall-persistence` crate
([codebase-design §3.3](codebase-design.md#33-rollcall-persistence)).

**References.** "§N" cites a section of the technical proposal; "Section N" cites a section of this document. D1–D19,
O1, and O2 are the open decisions of [codebase-design §9](codebase-design.md#9-open-decisions); O-A to O-F and G1 to G3
are this document's objections (Section 11).

**Evidence.** Every factual claim is labelled **executed**, **measured**, **source**, or **inferred**. Section 14
defines the labels and states the host on which the measurements ran.

---

## 1. Summary

- **Client.** rusqlite 0.44.0 with `bundled`, pinned, synchronous. The client uses no async runtime and starts no
  threads. sqlx is rejected (Section 2).
- **Tables.** 8 `STRICT` tables, 18 triggers, and 1 secondary index (Section 4).
- **Snapshots.** Each snapshot is stored as one canonical BLOB in a `snapshot` table. An observation reuses the newest
  snapshot row when its encoding is byte-identical. Measured for one year of 105,120 observations, under the conditions
  of Section 4.5:

  | Case                                         | File size     |
  |----------------------------------------------|---------------|
  | Every snapshot distinct (worst case)         | 160.7 MB      |
  | Snapshot changes on average every 12 samples | 21.7 MB       |
  | Normalized adapter tables instead of a BLOB  | 209.6 MB      |
- **Local date.** Stored as ISO-8601 `TEXT`. Only `rollcall_core::time::local_date()` computes it, every read rechecks
  it, and SQL never derives it (D8).
- **Identity.** The identity is read from the file header with `std::fs` before SQLite opens the file. A full
  `sqlite_schema` comparison then validates the structure.
- **Backup.** `VACUUM INTO` writes into the file that was created exclusively, while Rollcall holds that file open with a
  share mode that forbids deletion and renaming. This settles objection 2 and O2 of the codebase design without
  `unsafe` code or another crate.
- **Bounded wait (D12).** An invocation deadline of 10,000 ms, not a per-statement timeout.
- **Proposal correction.** The proposal stated that the switch into live mode fails at once, without waiting. An
  executed test showed that it waits for readers. [§9.6](technical-proposal.md#96-concurrent-invocations),
  [§13.3](technical-proposal.md#133-storage-facts), and R-5 are amended accordingly (O-A, Section 11.1).

---

## 2. Persistence client

| Need                                                                       | rusqlite 0.44.0                                         | sqlx 0.9.1                                                                                                    |
|----------------------------------------------------------------------------|---------------------------------------------------------|---------------------------------------------------------------------------------------------------------------|
| Online backup API                                                          | `backup` feature (`backup.rs:64`)                       | Absent; reachable only through a raw handle and `unsafe` FFI, which `#![forbid(unsafe_code)]` rules out       |
| `BEGIN IMMEDIATE` ([§9.6](technical-proposal.md#96-concurrent-invocations)) | `TransactionBehavior::Immediate`                        | `begin_with("BEGIN IMMEDIATE")`, raw text                                                                     |
| Header pragmas before the switch into live mode                            | `pragma_query_value`                                    | Raw SQL. sqlx also runs `PRAGMA foreign_keys = ON` at connect, before any Rollcall check (`connect.rs:39`)    |
| Engine version pinning                                                     | `libsqlite3-sys = "=0.41.0"` (SQLite 3.55.0)            | Requires libsqlite3-sys `>=0.30.1, <0.41.0`; `links = "sqlite3"` forbids two versions in one build            |
| Threads                                                                    | Caller's thread only                                    | One OS thread per connection, `sqlx-sqlite-worker-N` (`worker.rs:108-116`; executed)                          |
| Dropped transaction                                                        | ROLLBACK runs synchronously in `Drop` (`transaction.rs:241-245`) | ROLLBACK is queued to the worker. Another connection still got `SQLITE_BUSY` after `drop(tx)` in 1,837 of 2,000 trials (measured) |
| Failed close                                                               | Returned as `Err((Connection, Error))` (`lib.rs:798`)   | Panics on the worker (`handle.rs:139-147`)                                                                    |
| Packages added to `Cargo.lock`                                             | 22 (measured)                                           | 108–149 (measured)                                                                                            |

**Rules for `Store`.**

- `Store` owns one `rusqlite::Connection` privately. It is `Send` and not `Sync`, inherited from `Connection`
  (`lib.rs:330-337`). No `unsafe impl`, `Arc`, or `Mutex` wraps it.
- Every transactional method takes `&mut self` and uses `transaction_with_behavior`. `unchecked_transaction` is never
  used, so overlapping transactions on one connection are a compile-time error.
- `Store::close` reports a failed close and handles the connection that `Err((Connection, Error))` returns. Dropping
  that connection would close it a second time and discard the second error (`inner_connection.rs:405-410`).
- A dependency-edge check in continuous integration rejects `tokio`, `async-std`, `smol`, `rayon`, and `sqlx`
  ([codebase-design S3](codebase-design.md#10-scaffolding-order)).

---

## 3. Logical record model

### 3.1 Entities

| Entity                             | Attributes and domains                                                                                                                                                                                                                  | Identity                                                     |
|------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------|
| Store identity (singleton)         | Application identifier (constant); structure version (positive integer)                                                                                                                                                                | One per store                                                |
| Backup reservation (singleton)     | `last_reserved`: absent, or $1..2^{63}-1$                                                                                                                                                                                              | One per store; absent means no backup has been reserved      |
| Observation                        | Observation number $1..2^{63}-1$; captured instant at nanosecond resolution; offset in seconds, $[-93{,}599, 93{,}599]$; local date (stored, derived); profile reference; evidence (completed snapshot or inspection failure); matched positions (adapter, candidate, pattern), each $0..2^{32}-1$, all present or all absent | Surrogate, assigned at ingestion                             |
| Inspection failure (0..1 per observation) | Step: 1–64 bytes of `[a-z0-9_.-]`; operating-system error code: absent or $1..2^{32}-1$ (a Win32 code)                                                                                                                          | The observation                                              |
| Snapshot (value)                   | Ordered adapters. Each adapter has: a name and a kind as `OsText`; ordered suffix candidates, each an `OsText` value and a source (primary or search); ordered IPv4 addresses (32-bit unsigned)                                          | None: equal content is the same value                        |
| Detection profile (value, immutable) | Matching-rules version (positive `u32`); ordered pattern texts exactly as supplied; admitted sources (primary, search, or both); ordered adapter exclusions (target name or kind, UTF-8 text)                                         | Surrogate for references; equality is by full content        |
| Manual correction                  | Attendance status (in-person or remote); reason: absent or nonempty UTF-8                                                                                                                                                               | The date                                                     |
| Holiday                            | None besides the date                                                                                                                                                                                                                   | The date                                                     |

- **`OsText`.** A sequence of UTF-16 code units, possibly empty and possibly ill-formed, compared code unit by code
  unit. It represents adapter names, adapter kinds, and suffix values losslessly (D7).
- **Positions.** Positions are 0-based in the record. Presentation may number them from 1.
- **Shared snapshots.** A snapshot is a value object, so physically distinct observations may share one stored
  snapshot. An adapter's logical identity is (the observation's snapshot value, its position).
- **Provenance.** Provenance is stored as three positions only. The matched candidate's value and source, and the
  matched pattern's text, are looked up through those positions, never copied.
- **Verdict.** The verdict is office exactly when the matched positions are present. No separate verdict field exists.

### 3.2 Observation number

| Property                                       | Status                                                                                                   |
|------------------------------------------------|----------------------------------------------------------------------------------------------------------|
| Unique; $\ge 1$                                | Invariant                                                                                                |
| Greater than every number present when assigned | Invariant; assigned inside the write transaction that stores the observation                           |
| Dense                                          | Not required; gaps are permitted                                                                         |
| Never reissued                                 | Not guaranteed. A rolled-back insert, the loss window of [§9.3](technical-proposal.md#93-durability), or a restore returns the store to an earlier state, after which a number can be issued again |

A reported observation number therefore identifies an observation only within the store's current committed history.

### 3.3 Invariants and their enforcement

Enforcement codes:

- **T**: a core type or constructor, run when a value is constructed and when it is decoded;
- **D**: a database constraint or trigger;
- **R**: Rust code only.

| ID  | Invariant                                                                                    | Enforcement                                                                                                                         |
|-----|----------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------|
| I1  | Observation number $\ge 1$, unique                                                          | T + D (primary key, CHECK)                                                                                                          |
| I2  | A new observation number exceeds every stored number                                         | D (`observation_insert`)                                                                                                            |
| I3  | No observation, snapshot, profile, pattern, or exclusion is updated or deleted               | D (`*_no_update`, `*_no_delete`, `*_insert` triggers). Another tool's DDL, such as `DROP TRIGGER`, is not prevented; the structure check at the next open detects it |
| I4  | Offset within $\pm 93{,}599$ s                                                               | T (`jiff::tz::Offset`) + D                                                                                                          |
| I5  | Captured instant within the representable range                                              | T + D (Section 4.3)                                                                                                                 |
| I6  | `local_date` is the civil date of the captured instant at its offset                        | T only: computed by `local_date()` and rechecked on every read of the row, including in reports (Section 10.1)                         |
| I7  | Snapshot present ⇔ no inspection failure                                                    | T (`Evidence` enum) + D (CHECK)                                                                                                     |
| I8  | Positions under each parent are exactly $0..n-1$                                             | Snapshot: structural in the BLOB encoding. Profile children: D (`*_insert` triggers) + T                                            |
| I9  | Matched positions all present or all absent; failure ⇒ absent                               | T + D (CHECK)                                                                                                                       |
| I10 | (observation, matched adapter, matched candidate) names an existing candidate of that observation's snapshot | T at insertion and on snapshot decode; not checked by D, because the BLOB is opaque to SQL. See G3                       |
| I11 | (observation's profile, matched pattern) names a pattern of that profile                    | T + D (composite foreign key)                                                                                                       |
| I12 | SC-1: classifying the snapshot with the profile reproduces the matched positions            | T at construction: new observations are built only from `classify` output. Verified by audit and tests                              |
| I13 | A profile has $\ge 1$ pattern; each pattern parses under its rules version; the rules version is known | T (re-parse on decode); D requires $\ge 1$ pattern at observation insert                                                  |
| I14 | Failure step grammar; error code $\neq 0$                                                    | T + D                                                                                                                               |
| I15 | At most one manual correction per date; a reason, if present, is nonempty                   | T + D (primary key, CHECK)                                                                                                          |
| I16 | Holidays form a set of dates                                                                 | D (primary key)                                                                                                                     |
| I17 | `last_reserved` only increases; the next value is last + 1, or 1 when absent; overflow is refused | D (triggers; the STRICT column rejects the REAL that overflow produces) + T (`BackupSequenceNumber::next_after`)               |
| I18 | Application identifier, structure version, and schema text match, checked before any other access | R at open (Section 5.1)                                                                                                       |
| I19 | Civil dates lie in 0000-01-01..=9999-12-31                                                   | T + D (`GLOB` and `date(x) IS x` CHECKs). See G1                                                                                    |

Derived assessments, such as counts, qualification, effective attendance, and the weekday classification, are never
stored ([§3.3](technical-proposal.md#33-design-principles) principle 2).

---

## 4. Physical schema

Eight tables hold the record. Five of them, which hold observations and their evidence, are append-only. Three are
mutable: manual corrections, holidays, and the backup reservation.

```mermaid
erDiagram
    detection_profile ||--|{ profile_pattern : "ordered patterns"
    detection_profile ||--o{ profile_exclusion : "ordered exclusions"
    detection_profile ||--o{ observation : "classified under"
    snapshot |o--o{ observation : "evidence of (one row shared by consecutive equal snapshots)"
    profile_pattern |o--o{ observation : "matched pattern"
    observation {
        int observation_number PK
        int captured_second
        int captured_nanosecond
        int offset_seconds
        text local_date
        int profile_id FK
        int snapshot_id FK "null when the inspection failed"
        text failure_step "null when a snapshot exists"
        int matched_adapter_position "null when non-office"
    }
    snapshot {
        int snapshot_id PK
        blob content "canonical format 1"
    }
    detection_profile {
        int profile_id PK
        int rules_version
        text admitted_sources
        blob content_key UK
    }
    manual_correction {
        text correction_date PK
        text status
        text reason
    }
    holiday {
        text holiday_date PK
    }
    backup_reservation {
        int singleton PK
        int last_reserved
    }
```

The diagram abridges columns; Section 4.1 gives them all.

### 4.1 Tables and index

The DDL below was executed verbatim in one `BEGIN IMMEDIATE`, followed by `PRAGMA application_id = 1380928588;` and
`PRAGMA user_version = 1;`. The values 1380928588 (`0x524F4C4C`, ASCII `ROLL`) and 1 are the store identity.

```sql
CREATE TABLE detection_profile (
    profile_id                INTEGER PRIMARY KEY CHECK (profile_id >= 1),
    rules_version             INTEGER NOT NULL CHECK (rules_version BETWEEN 1 AND 4294967295),
    admitted_sources          TEXT    NOT NULL CHECK (admitted_sources IN ('primary', 'search', 'both')),
    first_observation_number  INTEGER NOT NULL CHECK (first_observation_number BETWEEN 1 AND 9223372036854775807),
    content_key               BLOB    NOT NULL UNIQUE
) STRICT;
CREATE TABLE profile_pattern (
    profile_id       INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    pattern_position INTEGER NOT NULL CHECK (pattern_position BETWEEN 0 AND 4294967295),
    pattern_text     TEXT    NOT NULL CHECK (length(pattern_text) >= 1),
    PRIMARY KEY (profile_id, pattern_position)
) STRICT, WITHOUT ROWID;
CREATE TABLE profile_exclusion (
    profile_id         INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    exclusion_position INTEGER NOT NULL CHECK (exclusion_position BETWEEN 0 AND 4294967295),
    target             TEXT    NOT NULL CHECK (target IN ('name', 'kind')),
    exclusion_text     TEXT    NOT NULL,
    PRIMARY KEY (profile_id, exclusion_position)
) STRICT, WITHOUT ROWID;
CREATE TABLE snapshot (
    snapshot_id INTEGER PRIMARY KEY CHECK (snapshot_id >= 1),
    content     BLOB    NOT NULL CHECK (length(content) >= 2 AND substr(content, 1, 1) = x'01')
) STRICT;
CREATE TABLE observation (
    observation_number         INTEGER PRIMARY KEY CHECK (observation_number BETWEEN 1 AND 9223372036854775807),
    captured_second            INTEGER NOT NULL CHECK (captured_second BETWEEN -377705023201 AND 253402207200),
    captured_nanosecond        INTEGER NOT NULL CHECK (captured_nanosecond BETWEEN 0 AND 999999999),
    offset_seconds             INTEGER NOT NULL CHECK (offset_seconds BETWEEN -93599 AND 93599),
    local_date                 TEXT    NOT NULL CHECK (local_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                   AND date(local_date) IS local_date),
    profile_id                 INTEGER NOT NULL REFERENCES detection_profile (profile_id),
    snapshot_id                INTEGER REFERENCES snapshot (snapshot_id),
    failure_step               TEXT    CHECK (length(failure_step) BETWEEN 1 AND 64
                                              AND failure_step NOT GLOB '*[^a-z0-9_.-]*'),
    failure_os_error_code      INTEGER CHECK (failure_os_error_code BETWEEN 1 AND 4294967295),
    matched_adapter_position   INTEGER CHECK (matched_adapter_position BETWEEN 0 AND 4294967295),
    matched_candidate_position INTEGER CHECK (matched_candidate_position BETWEEN 0 AND 4294967295),
    matched_pattern_position   INTEGER CHECK (matched_pattern_position BETWEEN 0 AND 4294967295),
    CHECK ((snapshot_id IS NULL) <> (failure_step IS NULL)),
    CHECK (failure_os_error_code IS NULL OR failure_step IS NOT NULL),
    CHECK ((matched_adapter_position IS NULL) = (matched_candidate_position IS NULL)
       AND (matched_adapter_position IS NULL) = (matched_pattern_position IS NULL)),
    CHECK (matched_adapter_position IS NULL OR snapshot_id IS NOT NULL),
    FOREIGN KEY (profile_id, matched_pattern_position) REFERENCES profile_pattern (profile_id, pattern_position)
) STRICT;
CREATE INDEX observation_by_local_date ON observation
    (local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position);
CREATE TABLE manual_correction (
    correction_date TEXT NOT NULL PRIMARY KEY CHECK (correction_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                     AND date(correction_date) IS correction_date),
    status          TEXT NOT NULL CHECK (status IN ('in-person', 'remote')),
    reason          TEXT CHECK (length(reason) >= 1)
) STRICT, WITHOUT ROWID;
CREATE TABLE holiday (
    holiday_date TEXT NOT NULL PRIMARY KEY CHECK (holiday_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                                                  AND date(holiday_date) IS holiday_date)
) STRICT, WITHOUT ROWID;
CREATE TABLE backup_reservation (
    singleton     INTEGER PRIMARY KEY CHECK (singleton = 1),
    last_reserved INTEGER NOT NULL CHECK (last_reserved BETWEEN 1 AND 9223372036854775807)
) STRICT;
```

### 4.2 Triggers

```sql
CREATE TRIGGER observation_insert BEFORE INSERT ON observation
WHEN NEW.observation_number <= (SELECT coalesce(max(observation_number), 0) FROM observation)
  OR NOT EXISTS (SELECT 1 FROM profile_pattern WHERE profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: observation_number must exceed every stored number; profile must have a pattern'); END;
CREATE TRIGGER observation_no_update BEFORE UPDATE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE TRIGGER observation_no_delete BEFORE DELETE ON observation
BEGIN SELECT RAISE(ABORT, 'rollcall: observation is append-only'); END;
CREATE TRIGGER snapshot_insert BEFORE INSERT ON snapshot
WHEN NEW.snapshot_id <= (SELECT coalesce(max(snapshot_id), 0) FROM snapshot)
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_update BEFORE UPDATE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER snapshot_no_delete BEFORE DELETE ON snapshot
BEGIN SELECT RAISE(ABORT, 'rollcall: snapshot is append-only'); END;
CREATE TRIGGER detection_profile_insert BEFORE INSERT ON detection_profile
WHEN NEW.profile_id <= (SELECT coalesce(max(profile_id), 0) FROM detection_profile)
  OR NEW.first_observation_number IS NOT (SELECT coalesce(max(observation_number), 0) + 1 FROM observation)
  OR EXISTS (SELECT 1 FROM detection_profile WHERE content_key = NEW.content_key)
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_update BEFORE UPDATE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER detection_profile_no_delete BEFORE DELETE ON detection_profile
BEGIN SELECT RAISE(ABORT, 'rollcall: detection_profile is append-only'); END;
CREATE TRIGGER profile_pattern_insert BEFORE INSERT ON profile_pattern
WHEN NEW.pattern_position IS NOT (SELECT count(*) FROM profile_pattern WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern positions are dense; a used profile is immutable'); END;
CREATE TRIGGER profile_pattern_no_update BEFORE UPDATE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;
CREATE TRIGGER profile_pattern_no_delete BEFORE DELETE ON profile_pattern
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_pattern is append-only'); END;
CREATE TRIGGER profile_exclusion_insert BEFORE INSERT ON profile_exclusion
WHEN NEW.exclusion_position IS NOT (SELECT count(*) FROM profile_exclusion WHERE profile_id = NEW.profile_id)
  OR EXISTS (SELECT 1 FROM observation
             WHERE observation_number >= (SELECT first_observation_number FROM detection_profile WHERE profile_id = NEW.profile_id)
               AND profile_id = NEW.profile_id)
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion positions are dense; a used profile is immutable'); END;
CREATE TRIGGER profile_exclusion_no_update BEFORE UPDATE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;
CREATE TRIGGER profile_exclusion_no_delete BEFORE DELETE ON profile_exclusion
BEGIN SELECT RAISE(ABORT, 'rollcall: profile_exclusion is append-only'); END;
CREATE TRIGGER backup_reservation_insert BEFORE INSERT ON backup_reservation
WHEN EXISTS (SELECT 1 FROM backup_reservation)
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation row already exists'); END;
CREATE TRIGGER backup_reservation_increase BEFORE UPDATE ON backup_reservation
WHEN NEW.singleton IS NOT OLD.singleton OR NEW.last_reserved <= OLD.last_reserved
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation only increases'); END;
CREATE TRIGGER backup_reservation_no_delete BEFORE DELETE ON backup_reservation
BEGIN SELECT RAISE(ABORT, 'rollcall: backup_reservation is never deleted'); END;
```

**How the triggers work.**

- The `*_insert` guards block `INSERT OR REPLACE`. With `recursive_triggers` off, which is the default, REPLACE does not
  fire delete triggers.
- The `first_observation_number` watermark limits the immutability probe to observations numbered at or after the
  profile's creation.
  - With the watermark: inserting a new profile with 2 patterns into one year of data took 0.14 ms (measured).
  - Without it, scanning the whole table: 154 ms (measured).
- Each constraint was exercised with a violating statement and raised its error (executed).

### 4.3 Encoding decisions

| Decision                     | Choice                                                                                                                                         | Reason                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
|------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Captured instant             | (`captured_second`, `captured_nanosecond`). **Convention:** the second is floor-divided and the nanosecond is in $0..999{,}999{,}999$, also for instants before 1970. | A single `i64` of nanoseconds covers only 1677-09-21 to 2262-04-11, and Windows FILETIME reaches 30828, so a mis-set clock would make a sample unstorable. jiff's `subsec_nanosecond` takes the sign of the timestamp (−1.5 s gives `sec = -1`, `sub = -500000000`; executed). The codec must therefore convert to the floor convention on write, and `jiff::Timestamp::new(second, nanosecond)` accepts the pair on read. Extra cost: about 1 byte per row (inferred). |
| Local date                   | ISO-8601 `TEXT`, `YYYY-MM-DD`                                                                                                                  | Sorts in date order for years 0000–9999, the only years the CHECK admits (G1), matches the date keys of corrections and holidays, and is readable for audit. `date(x) IS x` validates it, and it works with `trusted_schema = OFF` (executed). Rejected (executed): `2026-02-30`, `2026-1-01`, `2026-01-01T00`, integer `20260101`. Accepted: `2024-02-29`. Cost against an integer day number: about 7 bytes per row and per index entry, about 1.5 MB per year (inferred).                                                                                                                                                   |
| `OsText`                     | UTF-16LE code units inside the snapshot BLOB                                                                                                   | Lossless for any `u16` sequence, with no transcoder. `OsStr::as_encoded_bytes` is unspecified across releases and must not be persisted. WTF-8 would shrink an ASCII-heavy BLOB by about 47% (inferred); with run-length deduplication that saves about 6 MB per year (inferred).                                                                                                                                                                                                                                                                                    |
| Snapshot                     | One canonical BLOB per distinct consecutive snapshot (Section 4.4)                                                                             | See Section 4.5                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Detection profile            | Normalized rows plus a canonical `content_key` with a `UNIQUE` constraint                                                                      | Profiles change only when the configuration changes, so row overhead is immaterial. Normalized patterns let the composite foreign key enforce I11.                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Observation number           | Plain `INTEGER PRIMARY KEY`, assigned explicitly as $\max + 1$                                                                                | Satisfies I2. `AUTOINCREMENT` would add a write to `sqlite_sequence` on every insert, and it protects only against reuse after deletion, which the triggers already forbid.                                                                                                                                                                                                                                                                                                                                                                                                 |
| `WITHOUT ROWID`              | `manual_correction`, `holiday`, `profile_pattern`, `profile_exclusion`                                                                         | A `TEXT` or composite primary key in a rowid table stores the key twice (rowid B-tree plus unique index). `observation` and `snapshot` keep rowids because their integer keys alias the rowid. Every table has an explicit key, because VACUUM may renumber implicit rowids.                                                                                                                                                                                                                                                                                                |

### 4.4 Canonical encodings

**Snapshot format 1.**

- The BLOB is the byte `0x01`, then `varint n_adapters`, then each adapter in order.
- Each adapter is `ostext name`, `ostext kind`, `varint n_candidates`, the candidates, `varint n_addresses`, and the
  addresses.
- Each candidate is a source byte (`0x01` = primary, `0x02` = search) followed by `ostext value`.
- Each address is a `u32`, big-endian.
- `ostext` is `varint n_units` followed by that many `u16` little-endian code units.
- `varint` is unsigned LEB128, at most 5 bytes, of minimal length.
- A snapshot with zero adapters encodes as `x'0100'`. That is a completed inspection with an empty snapshot, distinct
  from an inspection failure.

The decoder rejects:

- any format byte other than `0x01`;
- a varint that is not minimal;
- an unknown source byte;
- truncated input;
- trailing bytes.

Because the decoder accepts only minimal, canonical input, the encoding is injective: equal bytes mean equal snapshot
values. Run-length reuse by byte comparison depends on this property.

The measured probe implemented only the encoder of format 1; the strict decoder has not been executed.

**Profile `content_key`, format 1.**

- `0x01`, then `varint rules_version`, then a sources byte (`1` = primary, `2` = search, `3` = both).
- Then `varint n_patterns`, then (`varint length`, UTF-8 bytes) for each pattern.
- Then `varint n_exclusions`, then (target byte, `varint length`, UTF-8 bytes) for each exclusion.

That `content_key` agrees with the child rows is checked in Rust on decode (R). The probes used an ad hoc key, so
this format has not been executed.

**Ownership.** The canonical snapshot and profile encodings belong to `rollcall-persistence::codec`. They decode only
through core constructors ([codebase-design §3.3](codebase-design.md#33-rollcall-persistence)).

### 4.5 Why one BLOB per snapshot, and run-length deduplication

**Defined term: run-length deduplication.**

- **Criterion.** Inside the sample's write transaction, the newest `snapshot` row is read. If its bytes equal the new
  canonical encoding, its `snapshot_id` is reused; otherwise a new row is inserted. No other snapshot row is compared.
- **Scope.** Snapshot rows only. Profiles are deduplicated by `content_key` over all rows.
- **Rationale.** The comparison needs no index. A `UNIQUE (content)` index would store a second copy of every distinct
  snapshot's bytes. The cost of the rule is that a snapshot recurring after a different one is stored again.

**Measured, for 105,120 observations.**

Conditions:

- the distributions of [§15.3](technical-proposal.md#153-volume), drawn uniformly;
- `OsText` of 8–64 UTF-16LE bytes;
- 1% failed and 40% office;
- page size 4,096 bytes, WAL;
- batches of 1,000 observations per transaction.

| Variant                                                                                   | File size per year | Bytes per observation | Insert time for 105,120 |
|-------------------------------------------------------------------------------------------|--------------------|-----------------------|-------------------------|
| Normalized `adapter`, `suffix_candidate`, `adapter_address` tables, with density triggers | 209,559,552        | 1,994                 | 16.3 s                  |
| BLOB inline in `observation`                                                              | 160,804,864        | 1,530                 | 3.2 s                   |
| This design, every snapshot distinct (worst case)                                         | 160,702,464        | 1,529                 | 3.5 s                   |
| This design, snapshot changes on average every 12 samples                                 | 21,704,704         | 206                   | 1.7–1.9 s               |

**Reasons.**

1. Density (I8) and "failure ⇒ no adapters" become structural in the BLOB.
2. Rust validation on decode is required anyway ([§9.2](technical-proposal.md#92-record-guarantees) item 4), so SQL
   constraints are a second line under either design.
3. The normalized design is 1.30× larger and 5× slower to insert. Its triggers enforce density only at insertion, and
   provenance (I10) would still need a deferred foreign key.
4. A future audit (Q-2) reads whole snapshots. A scan of 124 MB of inline snapshots took 227 ms (measured). The
   corresponding join scan for this design was not executed.

**What the deduplication actually gains.** The gain is not known. It depends on how often a real host's snapshot
changes, which has not been measured (Section 12, question 1).

---

## 5. Opening the store

```mermaid
flowchart TD
    dir["Create the store directory"] --> header{"File header: missing, empty, or Rollcall's identifier?"}
    header -->|" foreign or too short "| refuseA["NotARollcallStore; file untouched"]
    header -->|" yes "| open["Open the connection; apply per-connection settings"]
    open --> identity{"Identity read: schema, application_id, user_version"}
    identity -->|" empty "| create["Create the schema and identity"]
    identity -->|" foreign identifier "| refuseA
    identity -->|" mismatch "| refuseB["IncompatibleStructure"]
    identity -->|" match "| wal{"Already in live mode?"}
    create --> wal
    wal -->|" no "| switch["Switch into live mode"]
    wal -->|" yes "| sync["synchronous = NORMAL"]
    switch --> sync
```

### 5.1 Open sequence

Executed end to end: creating a new store took 15.5 ms, and reopening it with the structure comparison succeeded.

1. **Create the directory.** `create_dir_all(store_dir)`. The file name is the persistence constant `rollcall.sqlite3`
   (D11).
2. **Pre-open check with `std::fs`, before SQLite touches the file.**
   - A missing or zero-length file is new.
   - A file of 1–99 bytes is `NotARollcallStore`.
   - Otherwise the file must begin with the 16-byte magic `SQLite format 3\0`, and bytes 68–71, read big-endian, must
     equal `0x524F4C4C`.
   - `user_version` is not read here, because it may be stale: in one execution the file header held 0 while the
     leftover WAL held 5.
   - The application identifier is safe to read here. It is written by the creation transaction, which runs in rollback
     mode (step 6).
3. **Open.** `Connection::open_with_flags(path, READ_WRITE | CREATE | NO_MUTEX)`, without `URI`.
   - The bundled build defines `SQLITE_USE_URI`, but an absolute Windows path never begins with `file:`.
4. **Per-connection configuration, which performs no I/O.** Apply the settings of Section 6, then read
   `PRAGMA foreign_keys` back and require 1.
5. **Identity read** in a `BEGIN DEFERRED` transaction.
   - Read `application_id`, `user_version`, `encoding`, and
     `SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE name NOT IN ('sqlite_stat1', 'sqlite_stat4') ORDER BY type, name`.
   - This first read applies any leftover journal or WAL
     ([§13.3](technical-proposal.md#133-storage-facts) row 1; executed).
   - The outcome:

     | Condition                                                                      | Result                   |
     |--------------------------------------------------------------------------------|--------------------------|
     | No schema rows, identifier 0, version 0                                        | Go to step 6             |
     | A foreign identifier                                                           | `NotARollcallStore`      |
     | Rollcall's identifier, but `user_version` ≠ 1, encoding ≠ UTF-8, or schema rows ≠ expected | `IncompatibleStructure` |
   - The expected rows are the DDL constants of Section 4 as written. SQLite stores `CREATE` text verbatim, and
     `VACUUM INTO` preserved it byte for byte (both executed).
   - So "compatible structure" is checked against the schema itself, not against `user_version` alone.
6. **Creation**, in a `BEGIN IMMEDIATE` transaction.
   - Re-check that the store is empty.
   - Execute the DDL, then `PRAGMA application_id`, then `PRAGMA user_version = 1`, then `COMMIT`.
   - These header pragmas are transactional: in a rolled-back transaction, the change to `user_version` was discarded
     (executed).
7. **Switch into live mode.**
   - Read `PRAGMA journal_mode`. If it is not `wal`, execute `PRAGMA journal_mode = WAL` and require the result `wal`.
   - On `SQLITE_BUSY`, read `journal_mode` again, once: another invocation may have just switched (executed).
8. **Ordinary durability.** Set `PRAGMA synchronous = NORMAL`. The bundled default is FULL: a fresh connection reported
   2 (executed).

**Residual exposure.** A foreign companion file beside a genuine Rollcall store is still applied by the engine before
step 5. [§9.2](technical-proposal.md#92-record-guarantees) item 5 already excepts "the engine's own recovery of
incomplete changes", and [§9.5](technical-proposal.md#95-restoring-a-backup) requires the user to remove companion
files before restoring.

### 5.2 Waiting during the switch into live mode

**Mechanism (source, 3.55.0).**

- `OP_JournalMode` calls `sqlite3BtreeSetVersion`, which begins a write transaction and then requests an exclusive lock.
- The exclusive request goes through `pager_wait_on_lock`, which calls the busy handler.

**Executed results.**

| What another connection holds              | Busy timeout | Outcome of the switch                               |
|--------------------------------------------|--------------|-----------------------------------------------------|
| A read lock (SHARED), in rollback mode     | 5,000 ms     | `SQLITE_BUSY` after 5,491 ms                        |
| A read lock (SHARED), in rollback mode     | 0 ms         | `SQLITE_BUSY` after 0 ms                            |
| A write lock (RESERVED)                    | 5,000 ms     | `SQLITE_BUSY` after 1 ms                            |
| An open connection with no lock            | 5,000 ms     | Success after 5 ms                                  |

**Decision.** The bounded wait is kept during the switch. The only realistic holders of a read lock are other
invocations performing their identity read, which takes milliseconds. A timeout of 0 would turn those overlaps into
`LiveModeBusy`. The proposal is amended to match (O-A).

---

## 6. Connection configuration

| Setting                                                            | Scope       | Value                                       | Trade-off                                                                                                                                                                              |
|--------------------------------------------------------------------|-------------|---------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `journal_mode`                                                     | File        | `WAL` (live mode)                           | Readers proceed while one writer writes. Requires shared memory, hence a local file system ([§9.1](technical-proposal.md#91-the-store)). Adds `-wal` and `-shm` companion files.       |
| `application_id`, `user_version`, `page_size`, `encoding`          | File        | `0x524F4C4C`, 1, 4,096, UTF-8; fixed at creation | —                                                                                                                                                                                 |
| `synchronous`                                                      | Connection  | `NORMAL`; `FULL` from the reservation to the end of the backup invocation | Section 8                                                                                                                                                                              |
| `busy_timeout`                                                     | Connection  | Remaining invocation deadline (Section 7.2) | Waits instead of failing                                                                                                                                                               |
| `foreign_keys` (`SQLITE_DBCONFIG_ENABLE_FKEY`)                     | Connection  | On                                          | The bundled build defaults to 1 (`SQLITE_DEFAULT_FOREIGN_KEYS=1`); set and verified anyway, because the default is a compile option                                                    |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA`                                   | Connection  | Off                                         | CHECKs that call `date()` still work (executed)                                                                                                                                         |
| `SQLITE_DBCONFIG_DEFENSIVE`                                        | Connection  | On                                          | Blocked edits through `writable_schema` (executed). `VACUUM INTO` and the switch into live mode still work (executed)                                                                  |
| `SQLITE_DBCONFIG_DQS_DML`, `SQLITE_DBCONFIG_DQS_DDL`               | Connection  | Off                                         | A double-quoted string becomes an error instead of a silent literal                                                                                                                    |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE`, `SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE` | Connection | Off                                 | `VACUUM INTO` sets what it needs internally and still worked (executed)                                                                                                                 |
| `cell_size_check`                                                  | Connection  | On                                          | Detects some corruption earlier; its cost was not measured                                                                                                                             |
| `wal_autocheckpoint`                                               | Connection  | Default, 1,000 pages                        | An occasional slow commit; the longest measured lock hold, 496 ms, is attributed to a checkpoint (inferred)                                                                             |
| `recursive_triggers`                                               | Connection  | Default, off                                | REPLACE is blocked by the `*_insert` triggers instead (Section 4.2)                                                                                                                      |
| Extension loading                                                  | —           | Never enabled                               | Compiled in by the bundled build (`SQLITE_ENABLE_LOAD_EXTENSION=1`); `load_extension` is never called                                                                                   |
| `ANALYZE`, `PRAGMA optimize`                                       | —           | Never run                                   | Every plan in Section 10.1 needs no statistics. The structure check excludes `sqlite_stat1` and `sqlite_stat4` in case a user runs `ANALYZE`                                              |

---

## 7. Transactions and locking

### 7.1 Transaction discipline

- **Every write** uses `BEGIN IMMEDIATE`.
  - A `DEFERRED` transaction that reads and then writes, after another connection has committed, fails at once with
    `SQLITE_BUSY` (0 ms, executed), whatever the busy timeout.
- **Every report** reads in one `BEGIN DEFERRED` transaction and so sees one snapshot.
  - A concurrent commit was invisible inside the open read transaction (executed).
  - That transaction provides [§9.2](technical-proposal.md#92-record-guarantees) item 3.
- **WAL readers never wait.** A reader waited 0 ms while a writer held the lock (executed).

### 7.2 Bounded wait (D12)

**The busy timeout is a budget per call, not per invocation (source).**

- `db->busyHandler.nBusy` is reset to 0 at every `sqlite3VdbeExec` entry, that is, at every `sqlite3_step`, and at the
  end of every prepare.
- An invocation with $k$ waiting steps can therefore wait up to $k \times$ timeout.

**Executed.**

- Three consecutive `BEGIN IMMEDIATE` attempts against a held write lock, with a 300 ms timeout, each waited 403–414 ms.
- Overshoot on this host: +103 to +114 ms over 300 ms, and +491 ms over 5,000 ms. Windows sleep granularity is the
  inferred cause.

**Defined term: invocation deadline.**

- **Criterion.** A single instant, fixed when the store is opened at stage 4 of
  [§10.2](technical-proposal.md#102-order-of-work), 10,000 ms later.
- **How it is applied.** Before each statement that can wait, persistence calls `busy_timeout(remaining)`. Those
  statements are the identity read, the switch into live mode, every `BEGIN IMMEDIATE`, and the creation commit.
- **Expected bound.** About $1.1 \times 10$ s of wall-clock time, given the measured overshoot.
- **Scope.** Every invocation that opens the store.
- **Rationale.** The longest lock hold measured was 496 ms, so 10 s is about 20 times that. It is also far below the
  300 s interval between samples that [§15.3](technical-proposal.md#153-volume) assumes.
- **If the value moves.** A shorter deadline turns long checkpoints into contention failures. A longer one only delays
  the report of genuine contention.

The deadline is a persistence constant, not a configuration setting.

---

## 8. Durability

**Ordinary changes.** `synchronous = NORMAL` in WAL mode: a commit does not sync the WAL.

| Commit                  | `synchronous` | p50       | p99    | Max     | n   |
|-------------------------|---------------|-----------|--------|---------|-----|
| Sample transaction      | `NORMAL`      | 0.053 ms  | —      | —       | 200 |
| Sample transaction      | `FULL`        | 0.940 ms  | 9.4 ms | 23.1 ms | 100 |
| Backup reservation      | `NORMAL`      | 0.15 ms   | —      | —       | 100 |
| Backup reservation      | `FULL`        | 1.25 ms   | —      | 2.96 ms | 100 |

The sample-transaction rows were measured on the variant with snapshots inline in `observation`; Section 10.1 gives
the sample latency of this design under `NORMAL`. Cells marked "—" were not reported by the measurement. O-D, in Section 11, questions whether NORMAL is worth its loss
window.

**Backup reservation.**

1. `PRAGMA synchronous = FULL` is executed **before** `BEGIN IMMEDIATE`. Inside a transaction it fails with "Safety
   level may not be changed inside a transaction" (executed).
2. Commit.
3. Keep `FULL` for the rest of the backup invocation. This also makes `VACUUM INTO` sync the artifact (O-C, Section
   11.1).

**Why a reservation is durable on return (source).**

- In WAL mode with `FULL`, `sqlite3WalFrames` calls `sqlite3OsSync` on the WAL at commit.
- `winSync` calls `FlushFileBuffers`. It ignores the sync flags (`UNUSED_PARAMETER(flags)`), so the Windows VFS
  performs no directory sync.
- No checkpoint is needed.

**Open extension of assumption A-6.** It is assumed, not verified, that a newly created `-wal` file's directory entry is
durable after `FlushFileBuffers` on NTFS (Section 12, question 3).

**Closing.** The last connection to close checkpoints with a sync and deletes the `-wal` and `-shm` files. Executed:
both files were gone after the last close, and a close took 1–8 ms.

---

## 9. Backup

### 9.1 Mechanism

The steps of [§9.4](technical-proposal.md#94-backup-guarantees) are realized as follows.

1. **Reserve.** In one `BEGIN IMMEDIATE` transaction under `synchronous = FULL` (Section 8):
   - `UPDATE backup_reservation SET last_reserved = last_reserved + 1 RETURNING last_reserved`;
   - if no row exists, `INSERT INTO backup_reservation VALUES (1, 1) RETURNING last_reserved`.
2. **Create.** Open the destination with
   `OpenOptions::new().read(true).write(true).create_new(true).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)`.
   - `share_mode` comes from the safe, stable `std::os::windows::fs::OpenOptionsExt`, under `cfg(windows)`.
   - While this handle was held, renaming and deleting the path failed with OS error 32, and `VACUUM INTO` still
     succeeded. After the handle was released, the rename succeeded (executed).
   - The path therefore names Rollcall's file for the whole copy.
3. **Copy.** Execute `VACUUM INTO ?1` on the live connection.
   - It reads in one transaction, so it includes every change committed before the copy began. In one execution:
     observation 110,919 had been committed when the copy began, 111,632 when it returned, and the artifact's highest
     observation number was 110,926.
   - It accepts only a missing or empty file. A non-empty target failed with "output file already exists" (executed).
   - The artifact is in rollback mode, that is standalone: header bytes 18 and 19 were 1 and 1 (executed).
   - **The temporary file of [§9.4](technical-proposal.md#94-backup-guarantees) step 3 is `<destination>-journal`**, the output database's rollback journal. It was
     observed during the copy and deleted at commit (executed).
   - Copy duration: 1,812–2,318 ms for 161–169 MB with a concurrent writer, and 247 ms for 21.7 MB (measured). No
     writer was blocked: 2,110 and 4,165 commits completed during two copies (executed).
4. **Confirm identity through the held handle.** Read the first 100 bytes and require:
   - the magic;
   - Rollcall's `application_id`;
   - $\text{page\_size} \times \text{page\_count}$ (header offsets 16 and 28) equal to `handle.metadata().len()`.

   In one execution both were 21,188,608 bytes.
5. **Check integrity.** Open the artifact `READ_ONLY` and run `PRAGMA integrity_check`, which must return `ok`.
   - Measured: 406–450 ms at about 165 MB, and 108 ms at 21 MB.
   - `integrity_check` does not cover foreign keys. `PRAGMA foreign_key_check` is optional and took 166 ms at one year.
6. **Release and report.** Release every handle, then report success.

**The online backup API is rejected.** Its artifact header was 2 and 2, that is WAL mode. Opening that artifact
read-write switched it to WAL and created a `-wal` file (executed), so it is not standalone.

### 9.2 Failure cleanup

- If the copy or the integrity check fails, Rollcall removes the file by path immediately after releasing its handle.
  Its own handle denies deletion, so removal cannot happen while it is held. Between the release and the removal,
  another process could replace the file at that path; this window is not closed (Section 12, question 8).
- If the identity confirmation of step 4 fails, Rollcall does **not** remove the file. It reports the path and the
  backup sequence number instead, because the path no longer provably names the file Rollcall created (O-F).

Both rules serve the proposal's "attempts to remove that file and no other"
([§9.4](technical-proposal.md#94-backup-guarantees)); the window in the first rule is the residual exposure.

---

## 10. Queries and plans

### 10.1 Statements

All plans were executed on SQLite 3.55.0 against a store populated with one year of data under the conditions of
Section 4.5.

| Operation                                        | Statement (abridged)                                                                                                                                                                                                       | Plan                                                                                                                                 | Measured                                                                       |
|--------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------|
| Sample (`BEGIN IMMEDIATE` … `COMMIT`), this design | Profile lookup by `content_key`, inserting the profile if absent; `SELECT snapshot_id, content FROM snapshot ORDER BY snapshot_id DESC LIMIT 1`; an optional snapshot insert; `INSERT INTO observation (…) VALUES ((SELECT coalesce(max(observation_number), 0) + 1 FROM observation), …) RETURNING observation_number`; that date's rows | `SEARCH detection_profile USING COVERING INDEX sqlite_autoindex_detection_profile_1 (content_key=?)`; a reverse rowid scan of `snapshot` that stops at the first row; `SEARCH observation` for the maximum | `NORMAL`: p50 0.030 ms, p99 0.079 ms, max 0.092 ms ($n = 200$)                 |
| One date's rows                                  | `… FROM observation WHERE local_date = ?1 ORDER BY observation_number`                                                                                                                                                     | `SEARCH observation USING COVERING INDEX observation_by_local_date (local_date=?)`; executed for the `count(*)` form of this statement, inferred for the row form from the index column order | —                                                                              |
| Rows in a date range (daily history, quarter summary) | `SELECT local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position IS NOT NULL FROM observation WHERE local_date BETWEEN ?1 AND ?2 ORDER BY local_date, observation_number` | `SEARCH … USING COVERING INDEX observation_by_local_date (local_date>? AND local_date<?)`, no temporary B-tree                       | A quarter (26,496 rows), with corrections and holidays, in one read transaction: p50 3.49 ms. One year: p50 20.6 ms |
| Corrections, bounded or not                      | `WHERE correction_date BETWEEN ?1 AND ?2`, `>= ?1`, `<= ?2`, or none; `ORDER BY correction_date`                                                                                                                          | `SEARCH manual_correction USING PRIMARY KEY`, or a `SCAN` in key order with no sort                                                  | —                                                                              |
| Holidays, all or in a range                      | `ORDER BY holiday_date`, optionally `BETWEEN`                                                                                                                                                                              | `SCAN` in key order, or `SEARCH holiday USING PRIMARY KEY`                                                                           | —                                                                              |
| Set correction                                   | `INSERT … ON CONFLICT (correction_date) DO UPDATE SET status = excluded.status, reason = excluded.reason`                                                                                                                  | —                                                                                                                                    | Executed: a replacement with no reason sets `reason` to NULL                   |
| Add holiday                                      | `INSERT … ON CONFLICT DO NOTHING`                                                                                                                                                                                          | —                                                                                                                                    | —                                                                              |
| Remove correction, remove holiday                | `DELETE … WHERE …`; `changes()` gives `Removal::Removed` or `Removal::Absent`                                                                                                                                              | —                                                                                                                                    | Not executed                                                                   |
| Audit scan (Q-2)                                 | `… FROM observation ORDER BY observation_number`, with snapshots by `snapshot_id`                                                                                                                                          | `SCAN observation` in rowid order                                                                                                    | 227 ms for inline snapshots; not executed for this design                      |

Cells marked "—" were not measured.

**Reports use row queries, not SQL aggregation.** Every report reads rows and lets the core count them.

- The core rechecks `local_date` on each row (I6). An aggregate over the stored `local_date` would never read the
  instant and offset, so a disagreeing row would be counted against the wrong date with no failure reported.
- The sample's day counts follow the same rule. At a 5-minute cadence a date has at most 288 rows.
- The extra cost over `GROUP BY` aggregation is 0.7 ms per quarter (measured: 3.49 ms against 2.81 ms at p50).

**The index.** `observation_by_local_date` takes 4.38 MB per year and adds one B-tree insert per sample. There is no
other secondary index.

### 10.2 Volume compared with the proposal's estimate

- **Content.** The generated content averaged 1,152 B per observation, or 121.1 MB per year. That lies inside the
  proposal's estimate of 74–4,666 B.
- **File-to-content ratio** (measured): 1.33 for the inline BLOB, and 1.73 for normalized tables.
- **Fixed floor.** The observation row plus its index entry cost about 84 B per observation, or about 8.8 MB per year,
  in every variant (measured).
- **Upper bound without deduplication.** Scaling the proposal's upper figure of 490.5 MB per year by 1.33 gives about
  652 MB per year (inferred).
- **Profiles.** One row set per configuration change, which is small against the 8.8 MB floor.
- **Unused space.** About 17% of the pages of the BLOB table were unused: 27.5 MB of 156.4 MB, measured through
  `dbstat`. Larger page sizes were not measured.

### 10.3 Integrity checking

| Check                                     | When                                           | Cost at one year (measured)     |
|-------------------------------------------|------------------------------------------------|---------------------------------|
| `integrity_check` on the live store       | Never in ordinary operations                   | 623 ms; grows linearly          |
| `quick_check` on the live store           | Never in ordinary operations                   | 508 ms                          |
| `integrity_check` on each backup artifact | Every backup (SC-4)                            | 406–450 ms at about 165 MB      |
| Damage to the live store                  | Reported when the engine meets it ([§9.2](technical-proposal.md#92-record-guarantees) item 5), helped by `cell_size_check` | —   |

---

## 11. Objections

### 11.1 To the proposal and the codebase design

| ID  | Flaw                                                                                                                                                                                                                     | Basis                                                                                                                                                                  | Premise                                                                       | Consequence                                                                                                                                                         | Reversibility                 | Disposition                                                                                     |
|-----|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------|-------------------------------------------------------------------------------------------------|
| O-A | Proposal [§9.6](technical-proposal.md#96-concurrent-invocations), [§13.3](technical-proposal.md#133-storage-facts) row 2, and R-5 said the switch into live mode "fails at once, without waiting, when another connection has the store open".                                                                          | Verified: executed (Section 5.2): waited 5,491 ms for a reader, failed after 1 ms for a writer, succeeded beside an idle connection. Source: `pager_wait_on_lock`, 3.55.0. | Any nonzero busy timeout during the switch                                    | The documented behavior and the tests disagree with the engine                                                                                                       | Reversible                    | **Applied:** the proposal's three statements are amended                                        |
| O-B | An identity check performed only through SQLite cannot leave a foreign file unmodified ([§9.5](technical-proposal.md#95-restoring-a-backup)).                                                                            | Verified: executed. A leftover WAL was applied before the first query.                                                                                                 | Identity checked only through SQL                                             | A foreign database with a leftover journal is rolled back or replayed before Rollcall refuses it                                                                     | Reversible                    | **Resolved** by the pre-open header check (Section 5.1, step 2); no proposal change needed       |
| O-C | Proposal [§9.4](technical-proposal.md#94-backup-guarantees) says a reported success "does not guarantee that the backup artifact itself survives a loss of power", which understates the engine's behavior.                                                              | Verified: source, `vacuum.c`: `pgflags = db->aDb[iDb].safety_level`. VACUUM documentation.                                                                             | Source connection `synchronous` ≥ NORMAL                                      | The user is told less than the engine provides                                                                                                                       | Reversible                    | Kept as stated: the artifact's directory entry is not confirmed durable, so the statement remains true |
| O-D | Proposal [§9.3](technical-proposal.md#93-durability) and R-6 accept a loss window for ordinary changes to avoid forcing commits, but the measured saving is at most 23.1 ms per commit.                                                                          | Measured (Section 8)                                                                                                                                                   | The motive for `NORMAL` is cost                                               | Risk R-6 is accepted to save ≤ 23.1 ms per invocation                                                                                                                | Reversible                    | **Open** for the proposal owner (Section 12, question 6)                                        |
| O-E | Codebase-design objection 2 and O2 (`same-file`) are unnecessary.                                                                                                                                                         | Verified: executed. Share-mode pinning returned OS error 32 on rename and delete; the held-handle header check followed                                                 | `OpenOptionsExt::share_mode` is safe and stable                               | An extra dependency, and an after-the-fact comparison that would still race                                                                                          | Reversible                    | **Applied** to the codebase design                                                              |
| O-F | Removing "the file this backup created" by path after a failed identity confirmation may delete another file.                                                                                                            | Inferred: once the handle is released, the path may name another file                                                                                                  | Cleanup removes by path after an identity mismatch                            | Deletion of a file Rollcall did not create                                                                                                                           | Irreversible (deleted data)   | **Narrowed** by Section 9.2: no removal after a failed identity confirmation; a window between release and removal remains (Section 12, question 8) |

### 11.2 Raised by the data-model review of this design

| ID  | Flaw                                                                                                                                                         | Basis                                                                                                                         | Premise                                                                                     | Consequence                                                                                                                             | Reversibility                     | Disposition                                                                                                                                                                                                                       |
|-----|--------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| G1  | ISO `TEXT` dates do not sort in date order for negative years: jiff prints `-000002-01-01` and `-000001-01-01`, and as text the first sorts after the second.  | Verified: executed with jiff 1.1.1                                                                                            | Dates before year 0000 reach the store                                                      | Range selections over the date keys return wrong rows                                                                                    | Costly to reverse once rows exist | **Narrowed.** The `GLOB` CHECK already rejects a leading `-`, so the store cannot hold such a date. The core restricts every civil date, and every captured instant's local date, to 0000-01-01..=9999-12-31 (I19), so the failure surfaces as a validation error, not an engine error |
| G2  | The convention for the (`captured_second`, `captured_nanosecond`) pair was not stated, and jiff's `subsec_nanosecond` is signed.                             | Verified: executed. −1.5 s gives `sec = -1`, `sub = -500000000`                                                               | The codec writes jiff's signed value while the CHECK requires $0..999{,}999{,}999$            | A sample before 1970 fails to store, or one instant has two encodings                                                                    | Costly to reverse                 | **Resolved:** the floor convention is stated in Section 4.3                                                                                                                                                                       |
| G3  | I10 (provenance names an existing candidate) is enforced only in Rust, and reports never decode the snapshot.                                                | Inferred: the BLOB is opaque to SQL, and the report query reads only index columns                                            | A writer other than Rollcall, or a codec defect, stores out-of-range positions             | An office count includes an observation whose provenance does not exist, and no failure is reported until an audit decodes the snapshot | Reversible                        | **Accepted, narrowed.** [§9.2](technical-proposal.md#92-record-guarantees) item 4 applies to values that are read, and N-4 rules out other writers. The Q-2 audit must decode every snapshot it reads                                                                          |

---

## 12. Open questions

| #  | Question                                                                                                                                                            | What would settle it                                                                                                 |
|----|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------|
| 1  | How often does a real host's snapshot change? This sets the gain of run-length deduplication, measured between 1.0× and 7.4× across the two scenarios of Section 4.5. | A week of `diagnose` output at a 5-minute cadence on the user's host                                                 |
| 2  | Does application identifier `0x524F4C4C` collide with an entry in SQLite's `magic.txt` registry?                                                                   | Reading the registry. The fetch returned a robot-check page, so this is unknown                                       |
| 3  | Is a newly created `-wal` file's directory entry durable after `FlushFileBuffers` on NTFS? This extends assumption A-6.                                             | A power-cut test                                                                                                     |
| 4  | Will users open the store with other SQLite tools? Triggers do not prevent DDL; the structure check detects it only at the next open.                               | The proposal owner                                                                                                   |
| 5  | Does a page size of 8,192 or 16,384 bytes reduce the 17% unused space in the `snapshot` table?                                                                     | A measurement, before the first release, because `page_size` is fixed at creation                                    |
| 6  | Should ordinary changes use `synchronous = FULL`, which removes R-6 at a measured cost of at most 23.1 ms per commit (O-D)?                                          | The proposal owner. Accepting it amends [§9.3](technical-proposal.md#93-durability) and R-6                                                                 |
| 7  | A Q-3 purge would need reference-aware deletion of shared snapshot rows.                                                                                            | The Q-3 design, if one is undertaken                                                                                 |
| 8  | Can a failed backup remove its file without the window between releasing the handle and removing by path?                                                          | Whether a safe, stable API can delete through the held handle; `std` offers none (inferred)                          |

---

## 13. Evolution

- **No migrations** ([N-6](technical-proposal.md#32-non-goals)). `user_version` is the structure version and starts
  at 1.
  - Any DDL change bumps it.
  - The `sqlite_schema` comparison also detects a DDL change that was made without a bump.
  - Applied DDL is never edited.
- **A new matching-rules version needs no structure bump.**
  - `rules_version` is only range-checked in SQL, and decoding an unknown version fails in the core
    (`UnknownRulesVersion`).
  - Reports never decode profiles. An older release therefore keeps sampling and reporting on a store that holds
    version 2 profiles, and only an audit refuses.
  - Adding a value to `admitted_sources`, by contrast, is a structure change.
- **If Q-6 (explicit migration) is accepted:**
  1. It is a separate, explicit command.
  2. `PRAGMA foreign_keys = OFF` is executed **before** `BEGIN`. Inside a transaction it is silently ignored: executed,
     it stayed 1.
  3. The table is rebuilt by SQLite's 12-step procedure.
  4. `PRAGMA foreign_key_check` runs before `COMMIT`.
  5. `user_version` is bumped.

---

## 14. Method and evidence

**Preparation.** Three advisory agents prepared this document:

- the persistence client choice (Section 2): `rust-concurrency-engineer`;
- the logical record model (Section 3): `rust-data-modeler`;
- the physical design (Sections 4 through 10): `rust-sqlite-engineer`, built on that model and reviewed by
  `rust-data-modeler`.

**Labels.**

| Label        | Meaning                                                                                                                                        |
|--------------|------------------------------------------------------------------------------------------------------------------------------------------------|
| **executed** | Run against SQLite 3.55.0, which rusqlite 0.44.0 `bundled` links (libsqlite3-sys 0.41.0, `sqlite3.h:149`), from a Rust program built with rustc 1.100.0 |
| **measured** | Executed and quantified, with its conditions stated                                                                                            |
| **source**   | Read from the cited source code                                                                                                                |
| **inferred** | Derived from other facts, with the inference stated                                                                                            |

**Host.** Every measurement ran on one host: Windows 11 Home 10.0.26300, NTFS on fixed drive `C:`, a SATA device of
unverified media type. No measurement has been repeated on a second host.

**Reproducibility.** The programs that produced the executed and measured results are on branch
`probes/store-design`, under `probes/store-design/`; its `README.md` maps each program to the sections it backs. The
DDL of Section 4 is the executed text of `sqlite-store/src/final.sql` and `sqlite-store/src/final_triggers.sql`.
