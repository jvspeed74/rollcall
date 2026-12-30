---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: not recorded
---

# Store each snapshot as one blob, and reuse the newest when it is identical

## Context and Problem Statement

Every observation of a completed inspection retains its whole snapshot ([§6.4](../technical-proposal.md#64-evidence-retained-for-audit)), and no operation removes it. Snapshots
can therefore make up most of a store, which grows for as long as Rollcall is used. The proposal assumes 105,120
observations in a year ([§15.3](../technical-proposal.md#153-volume)).

A snapshot is a list of adapters, each with its own lists of suffix candidates and addresses. In what form does the
store keep it?

This decision covers the form of a snapshot and when a stored one is reused. The bytes of the encoding are in
[persistence](../components/persistence.md#stored-formats).

## Considered Options

* Normalized tables for adapters, suffix candidates, and addresses
* One blob inside each observation
* One blob in a table of its own, reused when the next snapshot is identical

All figures were measured on 2026-12-11 with SQLite 3.55.0 and rustc 1.100.0 on one host, which ran Windows 11 Home
10.0.26300 on an NTFS volume. The programs are on the branch `probes/store-design`. Each run stored 105,120
observations, 1,000 in a transaction, in live mode, with a page size of 4,096 bytes. Their contents were drawn uniformly
from the ranges of [§15.3](../technical-proposal.md#153-volume); 1% were failed inspections and 40% detected the office.

| Option                       | Snapshots                                    | File size | Time to insert |
|------------------------------|----------------------------------------------|-----------|----------------|
| Normalized tables            | All different                                | 209.6 MB  | 16.3 s         |
| Blob inside each observation | All different                                | 160.8 MB  | 3.2 s          |
| Blob in its own table        | All different                                | 160.7 MB  | 3.5 s          |
| Blob in its own table        | One change every 12 observations, on average | 21.7 MB   | 1.7–1.9 s      |

## Decision Outcome

Chosen option: "One blob in a table of its own, reused when the next snapshot is identical", because it is the only
option that stores a repeated snapshot once, and at its worst it is as small as the blob inside each observation.
Normalized tables are 1.30 times as large and take 4.7 times as long to insert.

The choice fixes the following:

* A new snapshot is compared with the most recently stored one only. If their bytes are equal, the stored one is reused.
* Equal snapshots must have equal bytes, so each snapshot has exactly one valid encoding.

Comparing a snapshot with every stored one is rejected. It would need a unique index over the contents, which stores a
second copy of every blob.

### Consequences

* Good, because a failed inspection cannot leave adapters behind, and the order of adapters and candidates is part of
  the value and not a column that a constraint must protect.
* Good, because a decoded value must be validated in any case ([§9.2](../technical-proposal.md#92-record-guarantees) item 4), so constraints on normalized rows would
  only repeat that check.
* Bad, because the engine cannot look inside a blob. That a match refers to an adapter that exists is checked in Rust.
* Bad, because a snapshot that returns after a different one is stored again.
* Neutral, because the saving on a real host is unknown. How often a real host's snapshot changes has not been measured.

### Confirmation

Once the encoding is implemented, the tests `snapshot_codec_round_trips`, `snapshot_encoding_matches_golden_bytes`, and
`run_length_reuses_identical_consecutive_snapshot` check the choice.

Revisit this decision if an operation must search the contents of snapshots, or if a real store shows that snapshots
recur after others often enough to justify the index.
