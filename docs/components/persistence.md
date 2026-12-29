# Persistence

Persistence hides how records are kept and copied. The [proposal](../technical-proposal.md#9-persistence-and-backup) states what the store guarantees. This document states
how those guarantees are met, and which choices are permanent once a release has stored data. [Decision 001](../decisions/001-rusqlite-chosen-for-persistence.md) records the
choice of the database client.

Each statement below about what Rollcall does is a rule that the code must follow.

Every figure below that is not called an estimate was measured on 2026-12-11 with SQLite 3.55.0 and rustc 1.100.0 on one
host, which ran Windows 11 Home 10.0.26300 on an NTFS volume. The programs are on the branch `probes/store-design`.

## Records

- **The engine itself rejects a change to evidence.** Triggers reject every update, deletion, and replacement of an
  observation, a snapshot, or a detection profile. Replacement needs a check of its own, because SQLite by default does
  not run the triggers for deletion when `INSERT OR REPLACE` removes a row.
- **Triggers do not protect the structure.** Another program can remove them. Rollcall finds a changed structure when it
  next opens the store.
- **One transaction stores a sample.** It finds or adds the detection profile, reuses or adds the snapshot, adds the
  observation, and reads the observations of that date for Attendance to count.
- **An observation number can be issued twice.** The next number is the largest stored number plus 1. When a restore or
  a loss of power returns the store to an earlier state, the numbers issued after that state can be issued again.
- **A detection profile records its first possible use.** A profile must not change once an observation refers to it.
  The profile stores the number of the first observation that could refer to it, which limits the search for such an
  observation. In a store of one year, this reduced the check from 154 ms to 0.14 ms.
- **Every table has an explicit primary key.** SQLite may renumber the rows of a table without one when it runs
  `VACUUM`.
- **A stored value passes the same rules as a new one.** It is rebuilt through the component that owns the rule, so a
  damaged record fails the check that a wrong input fails.
- **Reports count observations outside the engine.** They read single observations, so that the local date of each one
  is checked. This adds about 0.7 ms to a quarter.

The engine enforces most relations between records. Four conditions are beyond it, and Rollcall must ensure them:

1. The stored local date of an observation is the local date of its instant and offset. This is checked at every read.
2. The positions of a match refer to an adapter and a suffix candidate that exist in the snapshot. This is checked when
   an observation is added and whenever a snapshot is decoded. Reports do not decode one, so they do not check it.
3. The content key of a detection profile matches its patterns and exclusions. This is checked whenever a profile is
   decoded.
4. The stored match is the one that classification finds. This holds because a new observation obtains its match only
   from classification. No operation checks it again; tests do.

## Stored formats

These formats are permanent. A value has exactly one valid encoding, so two values are equal exactly when their bytes
are equal, and the reuse of a stored snapshot or profile depends on that. A decoder must reject an unknown format
version, an unknown source, an integer above its limit or not in its shortest form, input that ends early, and bytes
that follow the end.

**Snapshot.** [Decision 005](../decisions/005-snapshot-stored-as-one-blob.md) records why a snapshot is one blob and when a stored one is reused.

| Element          | Encoding                                                                                                |
|------------------|---------------------------------------------------------------------------------------------------------|
| Snapshot         | Format version `0x01`, the number of adapters, then each adapter in order                               |
| Adapter          | Name, description, number of suffix candidates, the candidates, number of IPv4 addresses, the addresses |
| Suffix candidate | Source (`0x01` for primary, `0x02` for search), then its text                                           |
| IPv4 address     | 4 bytes, big-endian                                                                                     |
| Text             | Number of UTF-16 code units, then each unit as a little-endian `u16`                                    |
| Integer          | Unsigned LEB128 in its shortest form, at most 4,294,967,295 and so at most 5 bytes                      |

A snapshot without adapters is `0x01 0x00`. It differs from a failed inspection, which has no snapshot.

**Content key of a detection profile.** Two profiles with the same key are stored once. The key holds, in order:

1. the format version, `0x01`;
2. the version of the matching rules, as an integer in the form above;
3. the admitted sources in one byte: `0x01` for primary, `0x02` for search, `0x03` for both;
4. the number of patterns, then each pattern;
5. the number of exclusions, then each exclusion: one byte, `0x01` for a name or `0x02` for a description, then its
   text.

A text in the key is its length in bytes, as an integer in the form above, followed by its UTF-8 bytes.

**Instant and offset.** Three integers: the Unix second, rounded down; the nanoseconds after it, from 0 through
999,999,999; and the offset in seconds, positive east of UTC. The time library gives negative nanoseconds for an instant
before 1970, so they must be converted. A single 64-bit count of nanoseconds is rejected, because it ends in the year
2262.

**Date.** Text in the form `YYYY-MM-DD`, which sorts in date order and can be read in any SQLite tool. An integer would
save an estimated 1.5 MB in a year.

## Opening the store

The order matters, because SQLite can change a file by opening it.

1. **Create the directory** of the store if it does not exist.
2. **Read the header of the file without SQLite.** A missing or empty file is a new store. Any other file must have a
   SQLite header with Rollcall's application identifier in bytes 68 through 71, or it is rejected. If SQLite opened a
   database of another program, it would apply the companion files left beside it.
3. **Open the file and set the engine options** in the table below.
4. **Compare the structure:** the structure version, the text encoding, and the full definition of every table, index,
   and trigger. This cannot happen in step 2, because the current version may still be in a companion file.
5. **Create the structure in a new store,** after confirming inside a transaction that the store is still empty.
6. **Switch into live mode** if necessary. If the store is busy, its mode is read once more, because another invocation
   may have just switched it. If it has not, the invocation fails.
7. **Set `synchronous` to `NORMAL`.**

A companion file of another store, left beside a valid Rollcall store, is still applied before step 4. The
[restore procedure](../technical-proposal.md#95-restoring-a-backup) removes such files for this reason.

| Engine option                                                                 | Value | Reason                                                                                 |
|-------------------------------------------------------------------------------|-------|----------------------------------------------------------------------------------------|
| `foreign_keys`                                                                | On    | Set and confirmed, whatever the default of the build                                   |
| `SQLITE_DBCONFIG_DEFENSIVE`                                                   | On    | Prevents direct changes to `sqlite_schema`                                             |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA`                                              | Off   | SQL in triggers and views cannot call a function that SQLite does not mark as harmless |
| `SQLITE_DBCONFIG_DQS_DML`, `SQLITE_DBCONFIG_DQS_DDL`                          | Off   | A name in double quotes that matches nothing is an error, and not a text               |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE`, `SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE` | Off   | `ATTACH DATABASE` can only read files that exist. `VACUUM INTO` still works            |
| `cell_size_check`                                                             | On    | Finds damaged pages earlier                                                            |

Rollcall must not load an extension or run `ANALYZE`. If the user runs `ANALYZE`, the comparison of the structure
ignores the tables `sqlite_stat1` and `sqlite_stat4` that it creates.

## Waiting for the store

- **A change requests write access at its start,** with `BEGIN IMMEDIATE`. A transaction that begins by reading fails at
  once with `SQLITE_BUSY_SNAPSHOT` if another invocation commits before its first write, and no waiting time applies.
- **A report reads in one `BEGIN DEFERRED` transaction,** which gives it one view of the store.
- **An invocation stops waiting 10 seconds after it begins to open the store.** This is one deadline for the invocation,
  not a limit for each wait. SQLite applies its waiting time to each statement, so the time that remains must be set
  again before each statement that may wait: the comparison of the structure, the switch into live mode, `BEGIN
  IMMEDIATE`, and the commit that creates the structure.
- **Windows extends a wait by about 10%,** so the last wait can end about 11 seconds after the store began to open. The
  longest lock observed lasted 496 ms.

## Durability

- **Ordinary changes use `synchronous = NORMAL`,** which does not force each commit to the storage device. The [proposal](../technical-proposal.md#93-durability)
  accepts the loss that this allows. With `FULL`, a commit took 0.94 ms at the median and 23.1 ms at most, in 100
  commits against an earlier form of the structure.
- **The reservation of a backup sequence number uses `synchronous = FULL`.** The setting must be changed before `BEGIN
  IMMEDIATE`, because SQLite refuses to change it inside a transaction. It stays in force for the rest of the backup, so
  the content of the copy is also forced to the device. The proposal still does not promise that the artifact survives a
  loss of power, because its directory entry is not covered.
- **Not tested:** whether the directory entry of a newly created companion file survives a loss of power on NTFS.

## Backups

[Decision 006](../decisions/006-vacuum-into-chosen-for-backup.md) records why the store is copied with `VACUUM INTO`. The rules below surround that copy.

- **The numbering and the naming of artifacts are pure.** They are kept apart from the steps that touch files, so they
  can be tested without a store or a destination.
- **The destination is created before the copy, and stays open during it.** `VACUUM INTO` refuses a file with content
  but accepts an empty one, so only exclusive creation protects an existing file. The Windows share mode of the open
  file denies other programs the right to delete or rename it, so the path keeps naming the file that Rollcall created.
  The standard library sets the mode without `unsafe` code.
- **The copy is confirmed through the open file.** The file must have a SQLite header with Rollcall's application
  identifier, and its size must equal the page size multiplied by the number of pages. The integrity check follows.
- **The live store closes before a backup reports success.**
- **Removal after a failure leaves a gap.** The share mode also prevents Rollcall from deleting the file, so Rollcall
  must close it first. Between the two steps, another program could put a different file at that path.
- **Each step can be made to fail in a test.** A real failure of a copy or a removal cannot be produced on demand.

## Changing the structure

- **Rollcall does not migrate a store.** A change of structure requires a new structure version, and a release refuses a
  store of another version.
- **A new version of the matching rules does not change the structure.** An earlier release can still report from a
  store that holds observations under a later version, because reports do not decode detection profiles.
- **A new suffix source does change it.**
- **If a migration is ever added,** it must turn `foreign_keys` off before its transaction begins. SQLite ignores the
  setting inside a transaction and gives no error.
