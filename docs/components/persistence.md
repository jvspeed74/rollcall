# Persistence

Persistence (`crates/rollcall-persistence`) keeps Rollcall's records in a SQLite database and copies that database into
backups. The [proposal](../technical-proposal.md#9-persistence-and-backup) states what the store guarantees, and this
document specifies the design that provides those guarantees.

All access goes through one type, `Store`. An invocation opens a `Store`, calls its methods, and closes it. SQLite is
compiled into the program through the `rusqlite` crate, and
[decision 001](../decisions/001-rusqlite-chosen-for-persistence.md) explains that choice and keeps `rusqlite` types out
of the public API.

The store runs in SQLite's write-ahead logging (WAL) mode, which the proposal calls *live mode*. A commit in this mode
appends to a separate `-wal` file beside the database, and SQLite later moves the changes into the database file in a
*checkpoint*. Readers can therefore continue while another process writes. The cost is that the newest data may exist
only in the `-wal` file, so the database file is not always complete on its own. A backup uses SQLite's rollback-journal
mode instead, which the proposal calls *standalone mode*, because a database in that mode is complete in one file.

> **Measurements:** Unless a figure is called an estimate, it was measured on 2026-12-11 with SQLite 3.55.0 and rustc
> 1.100.0, on one host that ran Windows 11 Home 10.0.26300 on an NTFS volume. A *one-year store* holds 105,120
> observations, which is one every 5 minutes. The programs are on the branch `probes/store-design`.

---

## Data model

The store holds two kinds of records. Some are evidence of what Rollcall observed, and they never change. The others
hold current state, and they do.

### Immutable and mutable records

An *observation* is the result of one sample, which inspects the network once to find out whether the computer is at the
office. Three records preserve what the sample saw and how it was judged:

- A *snapshot* lists the active network adapters. Each adapter has *suffix candidates*, which are the DNS suffixes that
  Windows reports for it. Each candidate has a source: *primary* or *search*.
- A *detection profile* holds the rules that the snapshot was judged by: the office patterns, the suffix sources that
  are admitted, the adapters that are excluded, and the version of the matching rules.
- The *observation* itself holds the instant, offset, and local date of the sample, and refers to its detection profile.
  It also refers to its snapshot or, if the inspection failed, records the failure. *Classification* compares the
  snapshot with the profile, and the first adapter, suffix candidate, and pattern that fit together form the *match*.
  The observation stores the match as three positions.

These records are immutable. The mutable records are manual overrides, which set the attendance status of a date by
hand; holidays; and the last sequence number that was reserved for a backup.

Triggers enforce the immutability inside SQLite, so a defect in Rollcall's own code cannot rewrite evidence. They reject
every `UPDATE` and `DELETE` on the immutable tables. They also reject an insert that would replace an existing row,
because by default SQLite does not run the `DELETE` triggers when `INSERT OR REPLACE` removes a row.

A detection profile needs one more check. Its patterns and exclusions are rows in their own tables, so adding a row
would change a profile that observations already use. Before such an insert, a trigger searches for an observation that
refers to the profile. To keep that search short, each profile stores the number of the first observation that could
refer to it, and the trigger starts there. In a one-year store, this reduced the check from 154 ms to 0.14 ms.

Triggers cannot stop another program from dropping the triggers themselves. Rollcall detects a changed schema the next
time it opens the store.

Every table has an explicit primary key. Without one, SQLite may renumber the rows of a table when it rebuilds the
database with `VACUUM`, and backups use a form of that command.

### Storing an observation

`Store::append_observation` does all of its work in one transaction, so a sample is stored completely or not at all:

1. Find the detection profile, or insert it if it is new. Profiles are compared by their `content_key`, a byte string
   that encodes the whole profile.
2. If the inspection succeeded, compare the snapshot with the most recently stored one. Reuse the stored snapshot if the
   bytes are equal, and insert the new one otherwise.
3. Insert the observation under the next observation number.
4. Read the observations of the same local date, so that the Attendance component can decide whether the date now
   qualifies as an office day.

The next observation number is the largest stored number plus 1. A number can be issued twice: if a restored backup or a
power loss returns the store to an earlier state, the numbers issued after that state become available again.

### Invariants checked in Rust

SQLite constraints enforce most relations between records. Four more depend on Rust code, because SQLite cannot evaluate
Rollcall's rules or look inside an encoded snapshot:

| Invariant | When it is checked |
|---|---|
| The stored local date of an observation is the local date of its instant and offset. | Every time the observation is read |
| The match of an observation refers to an adapter and a suffix candidate that exist in its snapshot. | When the observation is added, and whenever its snapshot is decoded |
| The `content_key` of a detection profile agrees with its stored patterns and exclusions. | Whenever the profile is decoded |
| The match of an observation is the one that classification finds. | Never at run time, only in tests. A new observation always takes its match from classification. |

Reports do not decode snapshots, so a report does not detect a match that refers to a missing adapter or suffix
candidate.

Reading a record also applies the rules that its values had to pass when they were new. Persistence rebuilds each value
through the component that owns the rule, so a damaged date, for example, fails the same check as an invalid date from
the user.

---

## Stored formats

Rollcall defines its own encoding for snapshots, profile keys, instants, and dates. These encodings are permanent once a
release has stored data, because Rollcall does not migrate a store.

Snapshots and profile keys are compared as bytes, so their encodings are *canonical*: each value has exactly one valid
encoding, and two values are equal exactly when their bytes are equal. Both encodings write integers as unsigned LEB128,
a variable-length format that uses 7 bits of each byte. An integer uses its shortest form and is at most 4,294,967,295,
so it takes at most 5 bytes.

### Snapshot blob

A snapshot is stored as one blob rather than as rows for its adapters, suffix candidates, and addresses.
[Decision 005](../decisions/005-snapshot-stored-as-one-blob.md) compares the two and explains why a new snapshot is
compared only with the most recent one.

| Element | Encoding |
|---|---|
| Snapshot | Format version `0x01`, number of adapters, then each adapter in order |
| Adapter | Name, description, number of suffix candidates, the candidates, number of IPv4 addresses, the addresses |
| Suffix candidate | Source (`0x01` for primary, `0x02` for search), then its text |
| IPv4 address | 4 bytes, big-endian |
| Text | Number of UTF-16 code units, then each unit as a little-endian `u16`. Windows reports text as UTF-16 that can be malformed, and this form keeps it unchanged. |
| Integer | Unsigned LEB128, as described above |

A snapshot with no adapters is encoded as `0x01 0x00`. This differs from a failed inspection, which has no snapshot at
all.

To keep the encoding canonical, the decoder rejects an unknown format version, an unknown source, an integer that is too
large or not in its shortest form, input that ends early, and bytes after the last adapter.

### Profile `content_key`

Two detection profiles with the same `content_key` are stored once. The key contains, in order:

1. the format version, `0x01`;
2. the version of the matching rules, as an integer;
3. the admitted suffix sources in one byte: `0x01` for primary, `0x02` for search, or `0x03` for both;
4. the number of patterns, then each pattern;
5. the number of exclusions, then each exclusion: one byte for what it matches (`0x01` for an adapter name, `0x02` for a
   description), then its text.

Each pattern and each exclusion text is written as its length in bytes, followed by its UTF-8 bytes.

### Instants and dates

An observation stores its instant and offset as three integers: the Unix second, the nanoseconds after that second (0
through 999,999,999), and the offset in seconds, positive east of UTC. The second is rounded down. For an instant before
1970, the `jiff` time library returns negative nanoseconds, so Rollcall converts them before it stores them. A single
64-bit count of nanoseconds would be simpler, but it cannot represent an instant after the year 2262.

A date is stored as text in the form `YYYY-MM-DD`. The text sorts in date order and is readable in any SQLite tool.
Storing dates as integers would save an estimated 1.5 MB in a year.

---

## Transactions

Several invocations can use the store at once, for example when a scheduled sample runs while the user requests a
report. SQLite allows one writer at a time. Rollcall chooses the type of each transaction so that a second writer waits
for the first and does not fail at once.

### Writes

Every change starts with `BEGIN IMMEDIATE`, which takes the write lock before the transaction does anything else. A
transaction that starts by reading takes the lock only at its first write. If another invocation commits in between,
that write fails at once with `SQLITE_BUSY_SNAPSHOT`, and SQLite does not wait, even if a timeout is set.

### Reports

A report runs in one `BEGIN DEFERRED` transaction. All of its queries see the store as it was at the first read, and in
WAL mode the report never waits for a writer.

A report reads individual observations and counts them in Rust, although SQL could return the counts directly. A SQL
count would trust the stored local date of each observation, and reading the rows lets Rollcall check it. The check adds
about 0.7 ms to a report on one quarter.

### Waiting for the store

An invocation stops waiting 10 seconds after it begins to open the store. This is one deadline for the whole invocation.
SQLite's own limit, `busy_timeout`, applies to each statement separately, so several waits in a row could take several
times as long. Before each statement that may wait, Rollcall therefore sets `busy_timeout` to the time that remains.
Those statements are the schema check, the switch to WAL mode, every `BEGIN IMMEDIATE`, and the commit that creates the
schema.

Windows extends a wait by about 10%, so an invocation can wait for about 11 seconds in total. The longest lock observed
in the measurements lasted 496 ms.

---

## Durability

A commit is safe from a power loss only after it has been flushed to the storage device. SQLite's `synchronous` setting
controls when that happens, and Rollcall uses two values.

### Ordinary writes

Observations, manual overrides, and holidays are committed with `synchronous = NORMAL`. In WAL mode, this setting does
not flush each commit, so a power loss can discard the most recent ones. The
[proposal](../technical-proposal.md#93-durability) accepts that loss. The alternative, `synchronous = FULL`, flushes
every commit. Over 100 commits to an earlier version of the schema, a commit with `FULL` took 0.94 ms at the median and
23.1 ms at most. With `NORMAL`, the median over 200 commits to the same schema was 0.053 ms.

### Backup reservations

Each backup reserves a sequence number, and the proposal requires that the number is not issued again even if power is
lost immediately afterward. The commit that reserves it therefore uses `synchronous = FULL`. Rollcall changes the
setting before `BEGIN IMMEDIATE`, because SQLite rejects the change inside a transaction.

One part of this guarantee is not tested: whether the directory entry of a newly created `-wal` file survives a power
loss on NTFS. If it does not, a reservation written to that file could be lost.

---

## Opening the store

Opening a store has to answer two questions before Rollcall uses the file: whether it is a Rollcall store, and whether
its schema is the one that this release expects. The order of the steps matters because opening a database with SQLite
can already change it. If a `-wal` file is present, SQLite applies it at the first read.

### Sequence

1. **Create the directory** if it does not exist.
2. **Check the file header without SQLite.** A missing or empty file is a new store. Any other file needs at least 100
   bytes, a SQLite header, and Rollcall's application ID in bytes 68 through 71. Otherwise Rollcall rejects it, and a
   database that belongs to another program stays untouched. The header also holds the schema version, `user_version`,
   but Rollcall does not use it here because a newer value may still be in the `-wal` file.
3. **Open the database and configure the connection** with the settings in the next table.
4. **Check the schema.** An empty database is a new store and continues to step 5. For any other database, Rollcall
   compares `user_version`, the text encoding, and the full definition of every table, index, and trigger with what this
   release expects, and rejects any difference. It ignores the tables `sqlite_stat1` and `sqlite_stat4`, which SQLite
   adds if the user runs `ANALYZE`.
5. **Create the schema if the store is new.** Another invocation may have created it since step 4, so Rollcall first
   confirms, inside the transaction, that the database is still empty. The same transaction writes the application ID
   and `user_version`. The store is not in WAL mode yet, so both reach the database file itself, where step 2 of a later
   invocation finds the application ID.
6. **Switch to WAL mode** if the store is not in it yet. The switch needs exclusive access: SQLite waits for invocations
   that are reading, up to the deadline, but reports the store as busy at once if another invocation is writing
   ([proposal, Section 13.3](../technical-proposal.md#133-storage-facts)). When the store is busy, Rollcall reads the
   mode once more, because the other invocation may have just made the switch. If the mode is still not WAL, the
   invocation fails.
7. **Set `synchronous = NORMAL`,** because the default is `FULL`.

### Connection settings

| Setting | Value | Reason |
|---|---|---|
| `foreign_keys` | On | Enforces foreign keys. Rollcall sets it and reads it back, because the default depends on how SQLite was compiled. |
| `SQLITE_DBCONFIG_DEFENSIVE` | On | Prevents direct changes to `sqlite_schema`. |
| `SQLITE_DBCONFIG_TRUSTED_SCHEMA` | Off | Stops SQL in triggers and views from calling a function that SQLite does not mark as harmless. |
| `SQLITE_DBCONFIG_DQS_DML`, `SQLITE_DBCONFIG_DQS_DDL` | Off | Makes a double-quoted name that matches nothing an error. By default, SQLite reads it as a string. |
| `SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE`, `SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE` | Off | Limits `ATTACH DATABASE` to reading files that exist. `VACUUM INTO`, which backups use, still works. |
| `cell_size_check` | On | Detects damaged pages earlier. |

Rollcall never loads a SQLite extension and never runs `ANALYZE`.

### Leftover WAL files

The header check protects databases of other programs, but not a Rollcall store that has the wrong `-wal` file beside
it. This can happen when the user restores a backup over a store and leaves the old `-wal` file in place. SQLite applies
that file before the schema check can run, which can corrupt the restored store. The
[restore procedure](../technical-proposal.md#95-restoring-a-backup) therefore tells the user to remove such files first.

---

## Backups

A backup copies the store into one new file while other invocations continue to use the store. The copy is made with
SQLite's `VACUUM INTO` command, and [decision 006](../decisions/006-vacuum-into-chosen-for-backup.md) explains that
choice. The steps around the copy ensure that Rollcall never overwrites an existing file and never reports success for a
damaged copy.

### Steps

1. **Reserve the sequence number.** Rollcall sets `synchronous = FULL` and commits the next number. The setting stays in
   force for the rest of the backup, so the content of the copy is flushed to the device too.
2. **Create the destination file.** `VACUUM INTO` refuses a file that has content but accepts an empty one, so it cannot
   protect every existing file. Rollcall therefore creates the file itself, fails if the path already exists, and keeps
   the handle open. The handle's Windows share mode stops other programs from deleting or renaming the file, so the path
   refers to the same file throughout the copy. The Rust standard library can set the share mode, so this step needs no
   `unsafe` code.
3. **Copy the database.** `VACUUM INTO` writes the copy in rollback-journal mode. While it runs, SQLite keeps a
   temporary file named `<destination>-journal` beside the copy.
4. **Confirm the file.** Through the open handle, Rollcall checks that the file has a SQLite header with Rollcall's
   application ID, and that its size equals the page size multiplied by the page count in that header. `VACUUM INTO`
   opens the destination by its path and not through the handle, so this check confirms that the copy arrived in the
   file that Rollcall created. The share mode should already ensure it.
5. **Check the content.** Rollcall runs `PRAGMA integrity_check` on the copy.
6. **Close the store, then report success.**

A successful backup can still be lost if power fails immediately afterward. The content has been flushed, but the
directory entry of the new file may not have been.

The rules that number and name backup files are pure functions in `crates/rollcall-backup`, so they can be tested
without a store or a destination. The steps that touch files are behind the `BackupSteps` trait. A test can replace any
one of them to simulate a failure, such as a failed copy or removal, that cannot be produced on demand.

### Cleanup after a failure

If the copy or the integrity check fails, Rollcall deletes the file it created. The share mode blocks Rollcall's own
delete as well, so Rollcall has to close the handle first. Between the close and the delete, another program could put a
different file at that path, and Rollcall would delete that file instead. This gap remains open.

Rollcall leaves the file in place and reports its path in two cases. If step 4 cannot confirm the file, the path may
refer to a file of another program, which Rollcall must not delete. If only closing the store fails, the copy is already
complete.

---

## Schema changes

Rollcall does not migrate a store. Every change to the schema gets a new `user_version`, and a release refuses a store
whose version differs from its own.

A new version of the matching rules does not change the schema. An earlier release can still produce reports from a
store that holds observations made under later rules, because reports do not decode detection profiles. A new suffix
source does change the schema, because the schema lists the sources that a profile can admit.

If a migration is ever added, it has to turn `foreign_keys` off before its transaction begins. Inside a transaction,
SQLite ignores that setting without reporting an error.
