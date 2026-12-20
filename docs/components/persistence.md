# Persistence

Persistence (`crates/rollcall-persistence`) manages Rollcall's SQLite database and backups. All external access flows through a single `Store` type—the shell opens a `Store`, invokes domain methods (`append_observation`, `record_view`, `set_override`, etc.), and closes it.

* **Internal layout:** `schema` defines tables and triggers; `open` initializes connections; `codec` handles binary/text serialization; `observations`, `declarations`, `view`, and `backup` implement `Store` operations.
* **Encapsulation:** Persistence bundles SQLite via `rusqlite` ([ADR 001](../decisions/001-rusqlite-chosen-for-persistence.md)) without exposing any `rusqlite` types in its public API. SQLite failures return structured error codes, while invariant violations caused by Rollcall bugs panic.

> **Benchmark Baseline:** Performance figures in this document were recorded on 2026-12-11 using SQLite `3.55.0` and `rustc 1.100.0` on Windows 11 Home (`10.0.26300`) with an NTFS filesystem (benchmark harness on branch `probes/store-design`).

---

## 1. Data Model & Immutability

* **Append-only evidence:** Observations, snapshots, and detection profiles are immutable once written. Database triggers reject `UPDATE`, `DELETE`, and `INSERT OR REPLACE` statements (since SQLite does not fire `DELETE` triggers on replacement by default).
* **Mutable state:** Manual overrides, holidays, and the last backup sequence number can be updated over time.
* **Atomic observation writes:** `append_observation` runs inside a single transaction that resolves or inserts the detection profile, deduplicates or inserts the snapshot, inserts the observation, and queries back the day's observations for Attendance to tally.
* **Sequence numbering:** Each observation receives `MAX(number) + 1`. Following a backup restore or power loss, the database reverts to an earlier state and may reissue previously used sequence numbers.
* **Trigger optimization:** Once referenced by an observation, a detection profile cannot be modified. Storing the first observation number eligible to reference a profile bounds the trigger's scan range—cutting verification time on a one-year dataset from **154 ms** to **0.14 ms**.
* **Explicit primary keys:** Every table defines an explicit primary key so SQLite's `VACUUM` command cannot renumber rows.

### Invariants Enforced in Rust (Not SQL)

While SQLite enforces most relational constraints, four invariants rely on Rust verification:

1. **Local date accuracy:** An observation's stored local date matches its UTC instant and offset (re-verified by Core on every read).
2. **Valid provenance indices:** An observation's match indices point to valid adapter and suffix positions within its binary snapshot (SQLite cannot inspect inside snapshot blobs, and reports do not decode them).
3. **Profile key integrity:** A profile's `content_key` matches its serialized patterns and exclusions.
4. **Verdict consistency:** An observation's stored match equals the output of `classify`.

*(Note: Triggers cannot prevent external tools from altering the database schema directly; Rollcall detects external schema tampering the next time it opens the store.)*

---

## 2. Binary & Text Wire Formats

`codec` serializes immutable records using canonical, forward-frozen encodings.

### Snapshot Blob Encoding

A snapshot is stored as a single contiguous byte blob:

| Element | Binary Encoding |
| :--- | :--- |
| **Snapshot** | `0x01`, adapter count, followed by each adapter in order |
| **Adapter** | Name, description, candidate count, candidates, IPv4 count, IPv4 addresses |
| **Candidate** | Source tag (`0x01` = primary, `0x02` = search), followed by text |
| **IPv4 Address** | 4 bytes, big-endian |
| **Text** | UTF-16 code unit count, followed by little-endian `u16` code units |
| **Integers** | Shortest-form unsigned LEB128 (maximum 5 bytes) |

Every snapshot has exactly one valid byte representation. The decoder rejects unknown tags, non-minimal LEB128 integers, truncated inputs, and trailing bytes—guaranteeing that two snapshots are semantically identical if and only if their byte blobs are identical. An empty snapshot (zero active adapters) encodes as `0x01 0x00`, distinguishing it from a failed inspection (which has no snapshot).

#### Why Snapshots Are Stored as Single Blobs

Before inserting a snapshot, Rollcall compares its bytes against the most recently stored snapshot and reuses the existing row if they match. Deduplicating against all historical snapshots would require indexing a full second copy of every blob.

Storage and insert performance across **105,120 observations** (1 year at 5-minute intervals):

| Storage Strategy | Database Size | Total Insert Time |
| :--- | :--- | :--- |
| Normalized tables (adapters, candidates, addresses) | 209.6 MB | 16.3 s |
| Single blob (every snapshot unique) | 160.7 MB | 3.5 s |
| Single blob (snapshot changes every 12 samples) | 21.7 MB | 1.7–1.9 s |

*(Real-world snapshot change frequency has not yet been measured.)*

### Detection Profile `content_key`

Each detection profile is deduplicated using a canonical `content_key` containing:

1. Version tag `0x01`
2. Matching rule version number (LEB128)
3. Source flag (`1` = primary, `2` = search, `3` = both)
4. Pattern count, followed by each pattern string
5. Exclusion count, followed by each exclusion (`1` = adapter name, `2` = adapter description, followed by string)

Strings encode as LEB128 byte length followed by UTF-8 bytes.

### Instants & Dates

* **Instants:** Stored as a floor-rounded `i64` Unix second plus a nanosecond offset (`0..=999_999_999`). `codec` normalizes `jiff`'s negative sub-second offsets for pre-1970 timestamps. Splitting seconds and nanoseconds avoids the year-2262 overflow limit of a single 64-bit nanosecond counter.
* **Dates:** Stored as `YYYY-MM-DD` text for human readability in SQLite tools and exact lexicographical sorting (an integer encoding would save roughly 1.5 MB/year).

---

## 3. Store Opening Sequence

`Store::open` validates file ownership and schema integrity before modifying the database file:

1. **Ensure directory:** Create the parent store directory if missing.
2. **Pre-SQLite header check:** Inspect the raw file header directly. Missing or zero-byte files are treated as new stores; any existing non-empty file must contain a valid SQLite header with Rollcall's 4-byte application ID at bytes `68..=71` or be rejected immediately. *(Checking before opening SQLite prevents SQLite from automatically replaying leftover WAL/journal files from a foreign database.)*
3. **Open & harden connection:** Open SQLite and apply connection pragmas and security flags (see table below).
4. **Verify schema:** Compare `USER_VERSION`, text encoding, and full schema DDL against `schema`. Reject mismatches. *(Checked here rather than in Step 2 because the latest schema version may reside in an uncheckpointed WAL file.)*
5. **Initialize new stores:** If empty, re-verify emptiness inside a transaction and execute the schema DDL.
6. **Enable WAL mode:** Switch to `WAL` journal mode if not already active (re-checking once on `SQLITE_BUSY` in case a concurrent process just enabled it).
7. **Configure durability:** Set `PRAGMA synchronous = NORMAL`.

*(Note: If foreign WAL/journal companion files are left beside a valid Rollcall database, SQLite will apply them before Step 4. The [restore procedure](../technical-proposal.md#95-restoring-a-backup) instructs users to remove companion files before restoring.)*

| Connection Setting | Value | Purpose |
| :--- | :--- | :--- |
| `foreign_keys` | `ON` | Explicitly enabled and verified regardless of SQLite compile-time defaults |
| `SQLITE_DBCONFIG_DEFENSIVE` | `ON` | Prevents direct modification of `sqlite_schema` |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA` | `OFF` | Ensures schema triggers/views execute without elevated trust |
| `SQLITE_DBCONFIG_DQS_DML` / `_DDL` | `OFF` | Rejects double-quoted string literals instead of misinterpreting identifiers |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE` / `_WRITE` | `OFF` | Restricts `ATTACH DATABASE` to existing files opened read-only, while still permitting `VACUUM INTO` |
| `cell_size_check` | `ON` | Detects corrupted B-tree cell sizes earlier during reads |

Rollcall never loads extensions or runs `ANALYZE`. If a user manually runs `ANALYZE`, schema verification ignores the resulting `sqlite_stat1` and `sqlite_stat4` tables.

---

## 4. Concurrency & Timeout Budgeting

* **Write transactions:** All mutations begin with `BEGIN IMMEDIATE` to acquire the write lock upfront. Starting a transaction as a reader and upgrading later fails immediately with `SQLITE_BUSY_SNAPSHOT` if another writer commits first, ignoring busy timeouts.
* **Read transactions:** All reports run inside a single `BEGIN DEFERRED` transaction for a consistent point-in-time snapshot. Reports fetch individual rows and tally them in Rust rather than SQL so Core can validate every observation's local date (adding ~0.7 ms per quarter).
* **Shared 10-second deadline:** Each invocation enforces a 10-second total budget from the moment `Store::open` starts. Because SQLite applies `busy_timeout` per statement, Rollcall dynamically updates the timeout to the remaining budget before each lock-acquiring statement (schema verification, WAL switch, `BEGIN IMMEDIATE`, and schema creation commit).
* **Observed lock behavior:** Windows timer overshoot adds ~10% to waits (making the effective ceiling ~11 seconds). The longest lock observed in benchmarks lasted **496 ms**.

---

## 5. Durability Guarantees

* **Standard writes (`NORMAL`):** Everyday mutations use `synchronous = NORMAL`, which does not `fsync` every transaction. A power loss may roll back recent commits, an explicit tradeoff accepted in the [technical proposal](../technical-proposal.md#93-durability). *(Forcing `synchronous = FULL` on every commit measured 0.94 ms median and 23.1 ms max across 100 commits in an earlier schema prototype.)*
* **Backup sequence reservation (`FULL`):** Backup sequence numbers must never repeat after a power loss. Rollcall sets `PRAGMA synchronous = FULL` prior to `BEGIN IMMEDIATE` when reserving a backup number (SQLite rejects `synchronous` changes inside transactions with an error) and leaves `FULL` active so `VACUUM INTO` is also synced to disk.
* **Untested edge case:** Whether a newly created WAL file's directory entry survives an immediate power loss on NTFS has not been empirically tested.

---

## 6. Backup Workflow

`Store::backup` consumes `self` and closes the database before returning. Its pipeline is abstracted behind the `BackupSteps` trait so tests can inject failures at any stage:

1. **Reserve sequence number:** Atomically increment and sync the backup sequence number. The next number comes from `BackupSequenceNumber::next_after` in Backup rules.
2. **Create & lock destination:** Create the target file (failing if it already exists) and hold an open handle with Windows `share_mode` flags preventing other processes from deleting or renaming it during the copy (using standard library APIs without `unsafe`).
3. **Snapshot via `VACUUM INTO`:** Copy the database into the destination path while allowing concurrent writers to continue operating on the live store.
4. **Verify file identity & size:** Inspect the open destination handle to confirm it holds a valid SQLite header with Rollcall's application ID and matches `page_size * page_count` bytes.
5. **Run integrity check:** Execute `PRAGMA integrity_check` against the backup copy.
6. **Close & return:** Close the live store and return the backup file path and sequence number.

*(On a ~165 MB store, `VACUUM INTO` took **1.8–2.3 s** and `PRAGMA integrity_check` took **0.4 s**. SQLite's online backup C API was rejected because it preserves WAL mode and spawns companion files on open rather than producing a self-contained single file.)*

> **Known Cleanup Race:** If a backup step fails, Rollcall cleans up partial artifacts per the [backup guarantees](../technical-proposal.md#94-backup-guarantees). Because Windows `share_mode` also blocks Rollcall itself from deleting an open file, Rollcall must close the handle before unlinking it—leaving a brief window where another process could replace the file at that path.

---

## 7. Schema Evolution

* **No in-place migrations:** Rollcall does not migrate old database schemas. Any schema change bumps `USER_VERSION`, causing newer binaries to refuse older store files.
* **Backward-compatible rule updates:** Adding a new matching rule version does not alter the schema; older Rollcall releases can still generate reports from stores containing newer rule versions because reports never decode detection profiles. Adding a new suffix source type, however, requires a schema change.
* **Future migration note:** If an explicit migration command is ever added, it must execute `PRAGMA foreign_keys = OFF` *before* `BEGIN`, as SQLite silently ignores the pragma inside a transaction.