# Persistence

`crates/rollcall-persistence` owns the store and backups. The proposal states [what they
guarantee](../technical-proposal.md#9-persistence-and-backup), and `src/schema.rs` holds the schema. This document
states how the guarantees are met, why, and what must not change.

- The client is synchronous rusqlite with a pinned, bundled SQLite ([ADR
  001](../decisions/001-rusqlite-chosen-for-persistence.md)). No `rusqlite` type appears in a public signature.
- There is no trait over the store. Tests use a real store in a temporary directory.
- An engine error that only a program defect can cause panics. Every other one is reported with the engine's code.

**Evidence.** Results marked *measured* or *executed* come from SQLite 3.55.0 and rustc 1.100.0 on one host: Windows 11
Home 10.0.26300, NTFS, 2026-12-11. The programs are on the branch `probes/store-design`.

---

## 1. Records

Observations, snapshots, and profiles are append-only. Triggers reject every update, every delete, and every insert that
would replace a row. The inserts need their own triggers, because SQLite does not fire delete triggers for a replacement
by default. Manual corrections, holidays, and the backup reservation can change. Triggers do not stop another tool from
changing the schema itself; the next open detects that.

**Enforced only in Rust.** The schema does not check these rules, so a change to the code can break them silently:

- A stored local date is the date of its instant at its offset. It is computed only by the core and rechecked on every
  read. It is never derived in SQL.
- The matched positions of an observation exist in its snapshot. SQL cannot see inside the snapshot. Reports do not
  decode snapshots either, so only an audit that decodes one would notice.
- A profile's `content_key` agrees with its pattern and exclusion rows.
- An observation's match is what classification produces.

**Observation numbers** are one more than the highest stored number, assigned in the transaction that stores the
observation. A number identifies an observation only within the store's current history: after a restore or a power
loss, the same number can be issued again.

**Profiles** become immutable once an observation uses them. Each profile row records the first observation number it
could apply to, so the trigger that checks this scans only later observations: 0.14 ms instead of 154 ms over one year
of data (measured).

**Keys.** Every table has an explicit key, because `VACUUM` may renumber implicit ones.

---

## 2. Stored formats

These formats are permanent: the bytes are in append-only records.

**Snapshot, format 1.** One canonical BLOB:

| Element     | Encoding                                                                                                |
|-------------|---------------------------------------------------------------------------------------------------------|
| Snapshot    | `0x01`, the number of adapters, then each adapter in order                                              |
| Adapter     | Name, kind, the number of candidates, each candidate, the number of IPv4 addresses, each address        |
| Candidate   | A source byte (`0x01` primary, `0x02` search), then its text                                            |
| Address     | 4 bytes, big-endian                                                                                     |
| Text        | The number of UTF-16 code units, then each unit, little-endian                                          |
| Any number  | Unsigned LEB128 in its shortest form, at most 5 bytes                                                   |

The decoder rejects any other format byte, a number not in its shortest form, an unknown source byte, truncated input,
and trailing bytes. Equal bytes therefore mean equal snapshots, and the reuse rule below depends on that. A snapshot
with no adapters is `0x01 0x00`, which is distinct from an inspection failure.

**Profile `content_key`, format 1.** `0x01`; the rules version; a source byte (`1` primary, `2` search, `3` both); the
number of patterns, then each one; the number of exclusions, then each one preceded by a target byte that says whether
it names an adapter name or kind. Each text is its length in bytes, then UTF-8. Numbers are encoded as above. **The two
values of the target byte are not assigned.** They must be fixed before a release stores a profile.

**Instant.** A second and a nanosecond from 0 to 999,999,999, with the second rounded down, also before 1970. `jiff`
gives a negative nanosecond for a negative instant, so the codec converts it. One 64-bit count of nanoseconds is not
used: it ends in 2262, and a host clock can be set later than that.

**Date.** Text, `YYYY-MM-DD`. It sorts in date order and can be read in any SQLite tool. An integer would save about 1.5
MB per year (estimated).

### Why one BLOB per snapshot

A new snapshot is compared with the newest stored one. If the bytes are equal, the observation points to that row;
otherwise a row is added. Older rows are not compared, because that would need an index holding a second copy of every
snapshot.

Measured for one year of samples at 5-minute intervals (105,120 observations):

| Storage                                                | File size | Insert time |
|--------------------------------------------------------|-----------|-------------|
| One table each for adapters, candidates, and addresses | 209.6 MB  | 16.3 s      |
| This design, when every snapshot differs               | 160.7 MB  | 3.5 s       |
| This design, when it changes every 12 samples          | 21.7 MB   | 1.7–1.9 s   |

How often a real host's snapshot changes is unknown, so the real saving is too.

---

## 3. Opening the store

The order leaves a file that is not Rollcall's untouched.

1. Create the store directory.
2. **Read the file header without SQLite.** SQLite applies a leftover companion file on its first read, before any check
   that Rollcall could make. A missing or empty file is new. Any other file must begin with the SQLite magic and carry
   Rollcall's application identifier in bytes 68–71, or it is refused untouched. The structure version is not read here,
   because the header can be older than the write-ahead log.
3. Open the connection and apply the settings below.
4. **Compare the identity and the whole schema text** with `src/schema.rs`. A matching version number with a different
   schema is refused.
5. If the store is new, create the schema and the identity in one transaction, after checking again that it is empty.
6. Switch into live mode (WAL) if necessary. If the store is busy, read the mode once more: another invocation may have
   just switched it.
7. Lower `synchronous` to `NORMAL`.

A companion file left beside a genuine store is applied by SQLite before step 4. The proposal's [restore
procedure](../technical-proposal.md#95-restoring-a-backup) requires the user to remove such files first.

**Connection settings that differ from the default, or must not depend on it:**

| Setting                                       | Value  | Reason                                                          |
|-----------------------------------------------|--------|-----------------------------------------------------------------|
| `foreign_keys`                                | On     | The default is a compile-time option; set it and read it back   |
| `SQLITE_DBCONFIG_DEFENSIVE`                   | On     | Blocks edits to the schema table                                |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA`              | Off    | The schema's own checks work without it (executed)              |
| `SQLITE_DBCONFIG_DQS_DML`, `_DQS_DDL`         | Off    | A misquoted name becomes an error instead of a text value       |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE`, `_WRITE` | Off | Not needed; `VACUUM INTO` works without them (executed)         |
| `cell_size_check`                             | On     | Finds some damage earlier                                       |

Extensions are never loaded, and `ANALYZE` is never run. The schema comparison ignores `sqlite_stat1` and
`sqlite_stat4`, in case a user runs it.

---

## 4. Transactions and waiting

- **Every write begins with `BEGIN IMMEDIATE`.** A transaction that reads first and then writes fails at once if another
  connection has committed in between, whatever the timeout (executed).
- **Every report reads in one `BEGIN DEFERRED` transaction,** so it sees one state of the store.
- **Reports fetch rows, and the core counts them.** A count in SQL would trust the stored local date without rechecking
  it. The extra cost is 0.7 ms per quarter (measured).

**One deadline covers the whole invocation:** 10,000 ms from the moment the store is opened. SQLite's busy timeout
applies to each statement separately, so an invocation with several waiting statements could wait several times over.
The timeout is therefore set to the remaining time before each statement that can wait: the identity read, the switch
into live mode, every `BEGIN IMMEDIATE`, and the commit that creates the store. A wait of 5,000 ms overshot by about 10%
(measured), so the real limit is about 11 s. The longest lock measured was 496 ms.

---

## 5. Durability

Ordinary changes commit with `synchronous = NORMAL`, which does not force them to the device. The proposal accepts the
[resulting loss window](../technical-proposal.md#93-durability). Forcing each commit took 0.94 ms at the median and 23.1
ms at most (measured, 100 commits, on a variant with the snapshot stored in the observation row).

A backup reservation must survive a power loss. `synchronous = FULL` is set before its `BEGIN IMMEDIATE`, because SQLite
refuses the change inside a transaction. It stays set for the rest of the backup, so SQLite also forces the copy to the
device.

One assumption is unverified: that the directory entry of a newly created write-ahead log survives a power loss on NTFS.

---

## 6. Backup

1. **Reserve** the next number, under `FULL`.
2. **Create** the destination exclusively, and keep the file open with a share mode that denies deletion and renaming.
   The standard library offers `share_mode`, so this needs no `unsafe` code. The path then names Rollcall's file for the
   whole copy.
3. **Copy** with `VACUUM INTO`. It accepts the empty file, reads in one transaction, and blocks no writer.
4. **Confirm** through the open handle that the file is the copy: the SQLite magic, Rollcall's identifier, and a length
   equal to the header's page size times its page count.
5. **Check** the copy with `PRAGMA integrity_check`.
6. **Close** the store, then report success.

**Why not SQLite's backup API:** its copy stays in live mode, and opening it creates a companion file (executed), so it
does not stand alone.

**When a step fails,** the proposal states [which files are kept](../technical-proposal.md#94-backup-guarantees). The
open handle also stops Rollcall from deleting the file, so the handle must be released first. In the moment between,
another program can replace the file at that path. This gap is not closed.

Measured for a store of about 165 MB: the copy took 1.8–2.3 s and the integrity check 0.4 s.

---

## 7. Changing the schema

- There are no migrations. Any change to the schema raises `user_version`, and older stores are then refused.
- A new matching-rules version needs no schema change. An older release can still report on a store that contains newer
  profiles, because reports never decode profiles.
- A new suffix source does need one.
- If an explicit migration is ever added, `PRAGMA foreign_keys = OFF` must come before `BEGIN`. Inside a transaction it
  is silently ignored (executed).
