# Store-design probes

These programs produced the executed and measured results in `docs/store-design.md` and the compiled type sketch in
`docs/codebase-design.md` Section 3.1. None is shipped. Each is its own Cargo workspace, so the root workspace neither
builds nor lints them.

| Probe                                         | Backs                                                                                         |
|-----------------------------------------------|-----------------------------------------------------------------------------------------------|
| `sqlite-store/`                               | store-design Sections 4–10: schema variants, constraints, locking, durability, backup, plans  |
| `sqlx-client/`                                | store-design Section 2: sqlx's worker thread, and the lock still held after a dropped transaction |
| `client-dependency-count/*/`                  | store-design Section 2: packages each client adds to `Cargo.lock` (count minus the root package) |
| `data-model-sketch/`                          | codebase-design Section 3.1 record types; store-design G1 and G2 (`cargo test -- --nocapture`) |

All results were recorded with SQLite 3.55.0 (rusqlite 0.44.0, `bundled`) and rustc 1.100.0 on Windows 11 Home
10.0.26300. Run `sqlite-store` in release mode; timings from a debug build are not comparable.

## `sqlite-store` subcommands

Each subcommand takes a scratch directory or database path and deletes the files it is about to create.

| Command                                   | What it does                                                                                       |
|-------------------------------------------|----------------------------------------------------------------------------------------------------|
| `populate <B\|C\|N> <db> <count> <run>`   | Creates a store of variant B (inline BLOB), C (shared snapshot rows), or N (normalized tables) and inserts `count` observations; `run` is the mean number of consecutive samples sharing one snapshot. Prints file size and `dbstat` page use |
| `bench <db>`                              | On a variant B store: query plans, sample and reservation commit latency, report read latency, audit scan, integrity checks |
| `constraints <dir>`                       | Executes a violating statement for each constraint and trigger, and prints accept or reject        |
| `locks <dir>`                             | Switch into live mode beside a reader, a writer, and an idle connection; busy-timeout behavior; leftover-WAL replay |
| `backup <db> <dir>`                       | `VACUUM INTO` and the online backup API on a variant B store while another thread writes            |
| `final <dir>`                             | The design as documented (`src/final.sql`, `src/final_triggers.sql`): open sequence, one year at `run` 12, held-handle identity check, artifact integrity |
| `pin <dir> <db>`                          | Windows only: share-mode pinning of the backup destination during `VACUUM INTO`                     |

For example, from `sqlite-store/`:

```powershell
cargo run --release --locked -- populate C $env:TEMP\store-c.db 105120 12
```

## Differences from the documented design

- The probes encode a profile's `content_key` ad hoc, not in the format 1 of store-design Section 4.4.
- The snapshot codec in `sqlite-store/src/data.rs` only encodes; the strict decoder of Section 4.4 is not implemented.
- `src/schema.rs` holds the earlier variants B, C, and N; the documented DDL is `src/final.sql` and
  `src/final_triggers.sql`.
