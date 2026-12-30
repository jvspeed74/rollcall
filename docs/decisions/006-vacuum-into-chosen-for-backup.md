---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: not recorded
---

# Copy the store with `VACUUM INTO`

## Context and Problem Statement

A backup writes a consistent copy of the store into a file that Rollcall has just created, while other invocations may
write to the store. The copy must open on its own, without companion files, and pass the engine's integrity check
([§9.4](../technical-proposal.md#94-backup-guarantees)).

SQLite offers two ways to copy a live database. Which one does a backup use?

This decision covers the copy. The handling of the destination file around it is in [persistence](../components/persistence.md#backups).

## Considered Options

* `VACUUM INTO`
* The online backup API

Copying the database file directly is rejected in [§17](../technical-proposal.md#17-alternatives-considered), because it can miss committed changes.

All results were obtained on 2026-12-11 with SQLite 3.55.0 and rustc 1.100.0 on one host, which ran Windows 11 Home
10.0.26300 on an NTFS volume. The programs are on the branch `probes/store-design`.

| Requirement                                              | `VACUUM INTO`                                                                                                      | Online backup API                                                              |
|----------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------|
| The copy opens without companion files                   | Met: the copy is in standalone mode                                                                                | **Not met:** the copy keeps live mode, and opening it created a companion file |
| Every change committed before the copy began is included | Met: the copy is read in one transaction                                                                           | Not recorded                                                                   |
| Other invocations can write during the copy              | Met: 2,110 and 4,165 commits completed during two copies                                                           | Not recorded                                                                   |
| An existing file is not overwritten                      | Partly: a file with content is refused, but an empty one is written to. The exclusive creation of [§9.4](../technical-proposal.md#94-backup-guarantees) protects it | Not recorded                                                                   |

## Decision Outcome

Chosen option: "`VACUUM INTO`", because the online backup API does not produce a file that opens on its own.

### Consequences

* Good, because the copy needs no `unsafe` code and no additional crate.
* Good, because the wait is short at a size that one year can produce. Copying a store of 161–169 MB took 1.8–2.3 s
  while another invocation wrote to it, and the integrity check of a copy of about 165 MB took 0.4 s.
* Bad, because the engine writes a temporary file beside the destination during the copy, and an interrupted backup can
  leave it there.

### Confirmation

Once backups are implemented, the tests `backup_artifact_is_standalone`, `backup_includes_every_commit_before_copy`, and
`backup_refuses_existing_destination_and_leaves_it_untouched` check the choice.

Revisit this decision if the pinned SQLite version changes the mode of the file that either method produces.
