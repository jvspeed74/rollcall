# Network inspection

Network inspection asks Windows which network adapters are active and returns the answer as a `Snapshot` for the
decision core to classify. Its code is in `crates/rollcall-inspection`, and `inspect` is its only public function.

## How an inspection runs

```mermaid
flowchart LR
    windows["Windows"] -->|" calls "| reader["reader"]
    reader -->|" RawReport "| translate["translate"]
    translate -->|" Snapshot "| core["Decision core"]
```

`reader` uses three Windows functions. `GetAdaptersAddresses` lists the adapters with their names, suffixes, and
addresses. For each adapter, `ConvertInterfaceLuidToGuid` finds the identifier that the DNS settings use, and
`GetInterfaceDnsSettings` returns the adapter's DNS search list. `reader` copies everything into a `RawReport`.

`translate` turns the `RawReport` into a `Snapshot`. It drops the adapters that are not up, splits each search list into
separate suffixes, and labels each suffix as primary or search. It keeps everything else exactly as Windows reported it,
including empty and repeated values. Deciding which suffixes matter is the decision core's job. The proposal lists
[where each value comes from](../technical-proposal.md#131-network-sources-and-their-translation).

When a Windows call fails, `reader` returns a `ReadError` that names the call, and `inspect` returns an
`InspectionFailure`. A partly completed reading is never returned as a snapshot.

## Why reading and translating are separate

A `RawReport` is plain data, so the tests build one by hand and check the translation without calling Windows.

`reader` compiles only on Windows. `raw` and `translate` also compile for tests on other systems. They are left out of
an ordinary build there, because nothing would call them and the unused code would fail the lint check.

## Unsafe code

Calling Windows requires `unsafe` code. `reader` is the only module in the workspace that contains any. The other three
crates inherit a workspace lint that forbids it.

This crate cannot inherit the workspace lints, because Cargo does not let a crate inherit lints and also change them.
Its `Cargo.toml` lists its own. When you add a lint to the workspace, add it here too.

## Changes that affect stored records

The name of a failed call is stored with the observation. Once a release has used a name, never change it or use it for
something else. The core accepts names of 1 to 64 characters from `a-z`, `0-9`, `_`, `.`, and `-`. That limit is
arbitrary, and it can only be widened, because narrowing it would make stored names invalid.

`translate` has no version number. If you change how it works, later snapshots differ from earlier ones and nothing in
the store shows when that happened.
