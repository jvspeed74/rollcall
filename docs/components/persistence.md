# Persistence

Persistence keeps Rollcall's records in a SQLite database and makes backups of it. Its code is in
`crates/rollcall-persistence`. Everything goes through one type, `Store`: the shell opens it, calls a method such as
`append_observation`, `record_view`, or `set_correction`, and closes it.

`schema` holds the tables, `open` opens the file, and `codec` converts values to and from their stored form. The methods
of `Store` are in `observations`, `calendar`, `view`, and `backup`.

Persistence uses `rusqlite` with its own copy of SQLite, and [ADR
001](../decisions/001-rusqlite-chosen-for-persistence.md) explains that choice. No `rusqlite` type appears in the public
functions, so the rest of the workspace does not depend on it. SQLite errors are returned with their error code, except
for errors that only a bug in Rollcall can cause, which panic.

The measurements in this document were made on 2026-12-11 with SQLite 3.55.0 and rustc 1.100.0, on one Windows 11 Home
10.0.26300 computer with an NTFS disk. The programs that made them are on the branch `probes/store-design`.

---

## 1. Records

Observations, snapshots, and detection profiles never change after they are stored. Triggers in the schema reject any
update or delete. They also reject an insert that would replace a row, because SQLite does not run delete triggers for
that by default. Corrections, holidays, and the last backup number can change.

`append_observation` does all its work in one transaction. It finds or inserts the profile, reuses or inserts the
snapshot, inserts the observation, and reads the day's observations back so that the core can count them.

Each observation gets the highest stored number plus one. After a restore or a power loss, the store is back at an
earlier state and can issue the same number again.

A detection profile cannot change once an observation uses it. Each profile records the first observation number that
could use it, so the trigger only searches from there. With one year of data, this reduces the check from 154 ms to 0.14
ms.

Every table has an explicit key, because SQLite's `VACUUM` command can renumber rows that have none.

### What the schema cannot check

SQLite enforces most of the rules about stored data. These four depend on the Rust code:

- The local date of an observation matches its instant and offset. The core calculates the date, and every read checks
  it again. SQL never calculates it.
- The match of an observation points to an adapter and a suffix that exist in its snapshot. SQL cannot see inside a
  snapshot, and reports do not decode them, so a wrong position goes unnoticed until something decodes that snapshot.
- The `content_key` of a profile agrees with the profile's patterns and exclusions.
- The match of an observation is the one that `classify` found.

The triggers do not stop another program from changing the schema itself. Rollcall detects that the next time it opens
the store.

---

## 2. Stored formats

`codec` writes these formats into records that never change, so the formats cannot change either.

### Snapshots

A snapshot is stored as one block of bytes:

| Element    | Encoding                                                                                         |
|------------|--------------------------------------------------------------------------------------------------|
| Snapshot   | `0x01`, the number of adapters, then each adapter in order                                       |
| Adapter    | Name, kind, the number of candidates, each candidate, the number of IPv4 addresses, each address |
| Candidate  | A source byte (`0x01` primary, `0x02` search), then its text                                     |
| Address    | 4 bytes, big-endian                                                                              |
| Text       | The number of UTF-16 code units, then each unit, little-endian                                   |
| Any number | Unsigned LEB128 in its shortest form, at most 5 bytes                                            |

Each snapshot has exactly one valid encoding. The decoder enforces this by rejecting an unknown format or source byte, a
number that is not in its shortest form, missing bytes, and extra bytes. Two snapshots are therefore equal exactly when
their bytes are equal.

A snapshot with no adapters is stored as `0x01 0x00`. This is different from a failed inspection, which has no snapshot.

### Why a snapshot is one block

Before it stores a snapshot, Rollcall compares it with the newest one in the store. If the bytes are equal, the new
observation points to the existing row. Comparing it with older rows as well would need an index that holds a second
copy of every snapshot.

This table compares the designs for one year of samples taken every 5 minutes, which is 105,120 observations:

| Storage                                            | File size | Insert time |
|----------------------------------------------------|-----------|-------------|
| Separate tables for adapters, candidates, addresses | 209.6 MB | 16.3 s      |
| One block, and every snapshot differs              | 160.7 MB  | 3.5 s       |
| One block, and the snapshot changes every 12 samples | 21.7 MB | 1.7–1.9 s   |

Nobody has measured how often the snapshot changes on a real computer, so the actual saving is unknown.

### Profile keys

The `content_key` identifies a detection profile by its content, so each profile is stored once. It holds these values
in order:

1. `0x01`
2. The version of the matching rules
3. A source byte: `1` for primary, `2` for search, `3` for both
4. The number of patterns, then each pattern
5. The number of exclusions, then each exclusion. An exclusion starts with `1` for an adapter name or `2` for an adapter
   kind.

Each text is its length in bytes followed by UTF-8. Numbers use the same encoding as in a snapshot.

### Instants and dates

An instant is stored as a whole second and a nanosecond from 0 to 999,999,999. The second is always rounded down. `jiff`
uses negative nanoseconds for instants before 1970, so `codec` converts them. A single 64-bit count of nanoseconds would
run out in 2262, and a computer's clock can be set later than that.

A date is stored as `YYYY-MM-DD` text, which sorts correctly and is readable in any SQLite tool. Storing it as an
integer would save an estimated 1.5 MB per year.

---

## 3. Opening the store

`Store::open` checks that the file belongs to Rollcall before it changes the file.

1. It creates the store directory if the directory does not exist.
2. It reads the first bytes of the file without SQLite. A missing or empty file is a new store. Any other file must be a
   SQLite database with Rollcall's application identifier in bytes 68 to 71, or it is refused. SQLite cannot make this
   check safely, because it applies a leftover companion file as soon as it reads the database.
3. It opens the connection and applies the settings in the table below.
4. It compares the structure version, the text encoding, and the full text of the schema with `schema`. A store that
   differs is refused. The version is checked here and not in step 2, because the newest version can still be in the
   write-ahead log.
5. If the store is new, it checks again that the store is empty, then creates the schema in one transaction.
6. It switches the database to WAL mode if necessary. If the database is busy, it checks the mode once more, because
   another invocation can have switched it in the meantime.
7. It sets `synchronous` to `NORMAL`, which section 5 explains.

If someone leaves a companion file from another database beside a genuine store, SQLite applies it before step 4. The
[restore procedure](../technical-proposal.md#95-restoring-a-backup) tells the user to remove those files first.

| Setting                                          | Value | Reason                                                              |
|--------------------------------------------------|-------|---------------------------------------------------------------------|
| `foreign_keys`                                   | On    | The default depends on how SQLite was compiled, so it is set and read back |
| `SQLITE_DBCONFIG_DEFENSIVE`                      | On    | It blocks edits to SQLite's own schema table                        |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA`                 | Off   | The checks in Rollcall's schema work without it                     |
| `SQLITE_DBCONFIG_DQS_DML`, `_DQS_DDL`            | Off   | A misquoted name becomes an error instead of a text value           |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE`, `_WRITE` | Off   | Rollcall attaches no databases, and `VACUUM INTO` works without them |
| `cell_size_check`                                | On    | It finds some kinds of damage earlier                               |

Rollcall never loads SQLite extensions and never runs `ANALYZE`. If a user runs `ANALYZE`, it adds the tables
`sqlite_stat1` and `sqlite_stat4`, and the schema comparison ignores them.

---

## 4. Transactions and waiting

Every change starts with `BEGIN IMMEDIATE`, which takes the write lock at once. A transaction that starts by reading and
then writes fails immediately if another invocation has written in between, however long the timeout is.

Every report reads in one `BEGIN DEFERRED` transaction, so it sees the store at a single moment. Reports read individual
rows, and the core counts them. Counting in SQL would trust the stored local date without checking it. Reading the rows
costs an extra 0.7 ms per quarter.

An invocation waits at most 10 seconds for other invocations, counted from the moment it opens the store. SQLite applies
its timeout to each statement separately, so several statements in a row could each wait the full time. Before each
statement that can wait, Rollcall sets the timeout to the time that is left. Those statements are the identity check,
the switch to WAL mode, every `BEGIN IMMEDIATE`, and the commit that creates the store.

Windows overshoots the timeout: a 5-second wait took about 10% longer. The real limit is therefore about 11 seconds. The
longest lock in the measurements lasted 496 ms.

---

## 5. Durability

Ordinary changes use `synchronous = NORMAL`, which does not force each change to the disk. A power loss can therefore
undo the most recent changes, and the proposal [accepts that](../technical-proposal.md#93-durability). Forcing every
change to the disk took 0.94 ms at the median and 23.1 ms at most, over 100 commits. That test used a variant of the
schema that stored the snapshot in the observation row.

A backup number must survive a power loss, because it must never be used twice. Rollcall sets `synchronous = FULL`
before it reserves the number. SQLite does not allow the change inside a transaction, so it comes before
`BEGIN IMMEDIATE`. The setting stays on for the rest of the backup, and SQLite then forces the copy to the disk as
well.

One assumption has not been tested: that a newly created write-ahead log file still appears in its folder after a power
loss on NTFS.

---

## 6. Backup

`Store::backup` takes ownership of the store and closes it before it returns. The steps are methods of the `BackupSteps`
trait, so a test can make a single step fail.

1. It reserves the next backup number.
2. It creates the destination file, which must not exist yet. It keeps the file open with a share mode that stops other
   programs from deleting or renaming it, so the path keeps pointing to the same file during the copy. The standard
   library provides `share_mode`, so this needs no `unsafe` code.
3. It copies the store with `VACUUM INTO`. Other invocations can keep writing during the copy.
4. It checks through the open file that the copy arrived there. The file must be a SQLite database with Rollcall's
   identifier, and its length must equal the page size times the number of pages.
5. It runs `PRAGMA integrity_check` on the copy.
6. It closes the store and returns the path and the number.

For a store of about 165 MB, the copy took 1.8 to 2.3 seconds and the integrity check took 0.4 seconds.

SQLite also has a backup API. Its copy stays in WAL mode and creates a companion file when it is opened, so it is not a
single file that stands on its own.

When a step fails, the proposal says [which files are kept](../technical-proposal.md#94-backup-guarantees). The share
mode also stops Rollcall from deleting its own file, so Rollcall closes the file before it deletes it. Another program
can replace the file in the moment between, and Rollcall would then delete the replacement. This problem has no fix yet.

---

## 7. Changing the schema

Rollcall does not migrate stores. Any change to the schema must raise `USER_VERSION`, and stores with the old version
are then refused.

A new version of the matching rules does not change the schema. An older release can still report on a store that
contains the new version, because reports do not decode profiles. A new kind of suffix source does change the schema.

If a migration command is added later, it must run `PRAGMA foreign_keys = OFF` before `BEGIN`. SQLite silently ignores
it inside a transaction.
