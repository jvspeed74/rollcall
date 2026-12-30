---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: rust-concurrency-engineer, rust-sqlite-engineer (advisory agents)
---

# Use synchronous rusqlite, pinned with bundled SQLite, as the persistence client

## Context and Problem Statement

The persistence component is the only component that uses the database engine
([technical proposal §12.1](../technical-proposal.md#121-components)). It must open the SQLite store, run every change
as a transaction that requests write access at its start
([§9.6](../technical-proposal.md#96-concurrent-invocations)), make the backup reservation durable
([§9.3](../technical-proposal.md#93-durability)), copy the store into a standalone backup artifact
([§9.4](../technical-proposal.md#94-backup-guarantees)), and run on a pinned engine version
([§12.4](../technical-proposal.md#124-technology-choices)). Within an invocation, work is sequential
([§12.3](../technical-proposal.md#123-rationale) item 5), and only network inspection may contain `unsafe` code
([§12.1](../technical-proposal.md#121-components)).

Which Rust SQLite client should `rollcall-persistence` use?

The decision covers the client crate, its version pin, and whether the crate runs an async runtime. It does not cover
the schema, connection settings, or the backup mechanism; [persistence](../components/persistence.md) and
[decision 006](006-vacuum-into-chosen-for-backup.md) record those.

## Considered Options

* rusqlite 0.44.0 with `bundled`, used synchronously
* sqlx 0.9.1 with `sqlite-bundled`, used asynchronously
* libsqlite3-sys 0.41.0 called directly through its C bindings

All results below were recorded on 2026-12-11 on Windows 11 Home 10.0.26300 with rustc 1.100.0: the rusqlite results
against SQLite 3.55.0, and the sqlx results against SQLite 3.54.1, the newest release sqlx 0.9.1 can bundle. The programs that produced them are on branch `probes/store-design`, under `probes/store-design/`.
"Measured" and "executed" results come from those programs; "source" results were read from the cited crate source.

| Requirement                                                       | rusqlite 0.44.0                                                             | sqlx 0.9.1                                                                                                                      | libsqlite3-sys 0.41.0 directly                     |
|-------------------------------------------------------------------|-----------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------|
| No `unsafe` code in `rollcall-persistence`                        | Met                                                                         | Met, except for the online backup API (row below)                                                                              | **Not met:** every call is `unsafe` FFI            |
| Work stays on the invocation's thread (§12.3 item 5)              | Met: no thread is started (`SQLITE_DEFAULT_WORKER_THREADS 0`, `sqlite3.c:16026`)           | **Not met:** one OS thread per connection, `sqlx-sqlite-worker-N` (`worker.rs:108-116`; executed)                              | Met                                                |
| A dropped or unwound transaction releases its write lock at once  | Met: ROLLBACK runs inside `Drop` (`transaction.rs:241-245`)                 | **Not met:** ROLLBACK is queued to the worker; another connection got `SQLITE_BUSY` after the drop in 1,837 of 2,000 trials (measured) | Met only if the caller writes the rollback itself |
| A failed close is returned as an error                            | Met: `close(self) -> Result<(), (Connection, Error)>` (`lib.rs:798`)        | **Not met:** a failed `sqlite3_close` panics on the worker (`handle.rs:139-147`)                                                | Met only if the caller handles the return code    |
| Online backup API available                                       | `backup` feature (`backup.rs:64`)                                           | Absent; reachable only through a raw handle and `unsafe` FFI                                                                   | Available, through `unsafe` FFI                    |
| `BEGIN IMMEDIATE`; pragma reads before the switch into live mode  | `TransactionBehavior::Immediate`; `pragma_query_value`                      | Raw SQL strings. Connecting also runs `PRAGMA foreign_keys = ON` before any Rollcall check (`connect.rs:39`)                  | Raw SQL strings                                    |
| Engine version can be pinned at SQLite 3.55.0                     | Met: `libsqlite3-sys = "=0.41.0"`                                           | **Not met:** requires libsqlite3-sys `>=0.30.1, <0.41.0`, which bundles SQLite 3.54.1 at most                                  | Met                                                |
| Packages added to `Cargo.lock`                                    | 22 (measured)                                                               | 108 without a runtime; 114 with tokio `rt`; 149 with default features (measured)                                              | Not measured; a subset of rusqlite's 22 (inferred) |
| Build-time SQL checking                                           | None; statements are checked by tests against a real store                  | `query!` checks against a schema database or `.sqlx/` cache data, which every schema change must regenerate                    | None                                               |

Notes on the table:

* sqlx and rusqlite 0.44 cannot share one build. Both depend on libsqlite3-sys, which declares
  `links = "sqlite3"`, so only one version of it may appear in a build (source: sqlx-sqlite `Cargo.toml:141-142`).
* SQLite's busy handler sleeps the thread that owns the connection: the invocation's thread under rusqlite, the
  worker under sqlx. Both clients default to 5,000 ms. The invocation blocks for the same time under either client,
  so the bounded wait of §9.6 does not distinguish them (source: `sqlite3.c:194364`).

## Decision Outcome

Chosen option: "rusqlite 0.44.0 with `bundled`, used synchronously". It is the only option that meets every
requirement in the table without `unsafe` code. sqlx misses three requirements: work on the invocation's thread, prompt
lock release, and the engine pin. It also needs `unsafe` code for the online backup API. libsqlite3-sys directly
breaks the `unsafe` restriction on every call.

The choice fixes the following:

* Pin `rusqlite = "=0.44.0"` with `bundled`, and `libsqlite3-sys = "=0.41.0"`.
* `Store` owns one private `rusqlite::Connection`. It is `Send` and not `Sync`, as `Connection` is
  (`lib.rs:330-337`). No `Arc`, `Mutex`, or `unsafe impl` wraps it.
* Every transactional method takes `&mut self` and uses `transaction_with_behavior`, never `unchecked_transaction`.
  Overlapping transactions on one connection are then a compile-time error.
* `Store::close` reports a failed close and handles the connection that rusqlite returns with it. Dropping that
  connection would close it a second time and discard the second error (`inner_connection.rs:405-410`).
* No `rusqlite` type appears in a public signature of `rollcall-persistence`.

### Consequences

* Good, because persistence runs on the invocation's thread, so §12.3 item 5 holds without qualification.
* Good, because a transaction dropped during a panic rolls back before the drop returns, so the write lock is not
  held while the invocation ends.
* Good, because the engine version matches the one on which [persistence](../components/persistence.md) recorded its
  executed results.
* Good, because the lockfile grows by 22 packages rather than 108–149.
* Good, because the online backup API remains available without `unsafe` code. Backups use `VACUUM INTO` instead
  ([decision 006](006-vacuum-into-chosen-for-backup.md)).
* Bad, because no SQL is checked at build time. A malformed statement or a column-type mismatch surfaces only when a
  test runs it, so every statement needs a test against a real store.
* Bad, because the result-decoding code is handwritten for each query, and every decode must also pass the
  validation of the domain types ([§9.2](../technical-proposal.md#92-record-guarantees) item 4).
* Neutral, because the busy timeout still applies per statement under either client. The invocation deadline of
  [persistence](../components/persistence.md#waiting-for-the-store) is needed either way.

### Confirmation

Compliance is checked by:

* review, which rejects `sqlx`, `tokio`, `async-std`, `smol`, and `rayon` anywhere in the workspace, and
  `rusqlite` outside `rollcall-persistence`;
* `cargo tree -i libsqlite3-sys --locked`, which must show exactly version 0.41.0;
* the source of the pinned rusqlite, where `Drop` runs ROLLBACK before it returns (`transaction.rs:241-245`), so a
  dropped transaction releases its write lock at once. The `=0.44.0` pin keeps that source fixed.

Revisit this decision if Rollcall gains in-process concurrency (§12.3 item 5 changes), if the engine pin must move
to a SQLite release that rusqlite does not yet bundle, or if the rusqlite version changes; a version change also
requires rereading `Drop` for `Transaction`.
