# Network inspection

`crates/rollcall-inspection` reads the network adapters of Windows 11 and translates the report into a snapshot. The
proposal states [what is read](../technical-proposal.md#131-network-sources-and-their-translation) and [what the
translation keeps](../technical-proposal.md#61-from-the-host-to-suffix-candidates). This document states how the crate
is split and what must not change.

## Reading and translating are separate

```mermaid
flowchart LR
    windows["Windows calls"] -->|" unsafe "| reader["reader"]
    reader -->|" raw report "| translate["translate"]
    translate -->|" snapshot "| core["Decision core"]
```

The raw report is plain data, so translation is tested with values written by hand, with no Windows calls. `reader`
compiles only on Windows. The other two modules also compile for tests on every target; compiling them unconditionally
would leave them without a caller off Windows, and the unused code would fail the lint gate.

## `unsafe` code

This is the only crate that may contain `unsafe` code, and only in `reader`. The other crates inherit a workspace lint
that forbids it. Cargo rejects a `[lints]` table that both inherits and adds entries, so this crate's manifest lists its
own lints. **A lint added to the workspace reaches this crate only when it is also added here.**

## What must not change

- **Step names.** An inspection failure names the call that failed, and that name is stored permanently. A name that has
  been released is never changed or reused. The core limits a name to 1–64 characters of `a-z`, `0-9`, `_`, `.`, and
  `-`. The limit is arbitrary; it gives decoding a rule to check, and it may only be widened.
- **Translation.** It carries no version. A change to it alters the snapshots stored afterward and leaves nothing in the
  record to show that it happened, unlike a change to the matching rules.
