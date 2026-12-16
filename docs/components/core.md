# Decision core

`crates/rollcall-core` holds every rule that reaches a conclusion. The
[proposal](../technical-proposal.md#121-components) states its responsibility. This document states the reasons behind
it and what must not change.

## No input, output, or clock

Every input arrives as a value. `crates/rollcall-core/clippy.toml` bans the calls that read a clock, the environment, or
a file. The ban is a lint because Cargo features cannot express it: Cargo unifies the features of `jiff` across the
workspace, so the core is always compiled with the clock functions that the shell needs.

The other crates never repeat a core rule: the local date, a day's counts, the next backup number, and a backup file's
name are each computed only here.

## Records and identity

| Record            | Identity                              | Lifecycle                            |
|-------------------|---------------------------------------|--------------------------------------|
| Observation       | Its number, assigned by the store     | Appended; never changed or deleted   |
| Manual correction | Its date                              | Set, replaced, or removed            |
| Holiday           | Its date                              | Added or removed                     |
| Backup artifact   | Its path, from its number and instant | Created once; confirmed only by a reported success |

Everything else is a value, compared by content. The date joins observations, corrections, and holidays; no record
refers to another. Corrections and holidays keep only their current state, with no history of changes.

Dates run from 0000-01-01 to 9999-12-31. Text in `YYYY-MM-DD` form sorts in date order only within that range, and the
store depends on that order.

## Construction is validation

A validated type has private fields, a constructor that can fail, and no `Default`. Stored values are decoded through
the same constructors, which is how [validation on read](../technical-proposal.md#92-record-guarantees) holds without a
second set of checks. Bad input returns an error.

A combination that only a program defect can produce panics:

- records for a report that lie outside its dates, or repeat an observation number;
- a day's count that includes an observation of another date;
- a sample result whose counts are of another date, or leave out the sample itself;
- a quarter summary built from records that do not span exactly one quarter.

## Detection

- **A new observation is classified when it is constructed,** from the inspection itself. No caller supplies a verdict,
  so evidence and verdict cannot disagree.
- **Sample and diagnose share one classification.** It records the outcome for every adapter and candidate, and the
  match and the verdict are read from it, so the two operations agree.
- **Provenance holds positions, never copies.** The matched text is looked up in the snapshot and the profile, so it
  cannot drift.
- **Operating-system text stays as UTF-16 code units.** Replacing an ill-formed unit with U+FFFD would make two
  different suffixes equal, permanently.

## Matching-rules versions

Each version is a module that owns its whole meaning: pattern grammar, normalization, comparison, admission, and
exclusion.

- A version is frozen once a release stores observations under it. Any change to its behavior is a new version.
- A version number is never reused, and every version that a store can contain stays implemented.
- New configuration is validated under the current version. A stored profile is validated under its own.

## Configuration

```toml
[reporting]
quarterly_quota = 13
daily_threshold = 2

[detection]
patterns = ["corp.example", "*.corp.example"]
admitted_sources = ["primary", "search"]    # optional
adapter_exclusions = [{ name = "VPN" }]     # optional; each entry has a name or a kind

[locations]
store_directory = 'data'
backup_directory = '~\backup'
```

Validation walks the parsed table instead of deserializing into a struct, because a derived deserializer stops at the
first error and [every violation must be reported](../technical-proposal.md#112-rules).

## Directories

The Windows path grammar is written out instead of taken from `std::path`, whose answers depend on the build target. A
given text is therefore classified the same way everywhere. The grammar is applied again to the joined path, so a
network base directory cannot produce a store directory.
