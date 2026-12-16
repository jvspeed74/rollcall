# Decision core

The decision core works out every conclusion that Rollcall reaches: whether an inspection shows the office network,
whether a day counts as in-person, and how far a quarter has progressed. It takes values in and returns values. It never
touches the clock, the network, or the disk. Its code is in `crates/rollcall-core`.

## How the modules fit together

- `config` turns the text of the configuration document into a `Configuration`. It uses `paths` to resolve directories.
- `detection` holds the `Snapshot` of the network, the `DetectionProfile` that says what an office looks like, and
  `classify`, which compares the two.
- `observation` combines an instant, a profile, and an inspection into the record that a sample stores.
- `attendance` turns observations, corrections, and holidays into the attendance of a day.
- `report` builds the result of each operation that reports something.
- `time`, `calendar`, and `backup` hold the values that the other modules share, such as `CalendarDate`,
  `ManualCorrection`, and `BackupSequenceNumber`.

## From an inspection to a verdict

`classify` goes through every adapter and every suffix in a snapshot. It records which adapters are excluded, which
suffixes are admitted, and which pattern each suffix matches. The resulting `Classification` gives the first match and
the verdict. Diagnose shows the whole classification, and sample stores the match. Both use the same function, so they
always agree.

`NewObservation::new` takes the inspection and calls `classify` itself. The caller has no way to supply a verdict that
disagrees with the evidence.

A match is stored as a `Provenance`, which holds the positions of the adapter, the suffix, and the pattern. The text is
looked up by position when it is needed, so it is always the text that was recorded.

Adapter names and suffixes are kept in `OsText`, as the UTF-16 code units that Windows reported. Converting them to a
`String` would replace invalid units with U+FFFD. Two different suffixes could then become identical in a record that
never changes.

## Versions of the matching rules

Each version of the matching rules is a module under `detection::rules`, and `v1` is the first. The module decides which
patterns are valid, how a suffix is normalized and compared, and what admission and exclusion mean.

New configuration is checked under `rules::CURRENT`. A stored profile is checked under the version it was stored with,
so old observations keep their meaning when the rules change.

Once a release has stored observations under a version, that module is frozen. Any change to its behavior goes into a
new module with a new number. Old modules stay in the code and numbers are never reused, because stored observations
still refer to them.

## From observations to attendance

`DayCounts::tally` counts a day's observations, and `qualify` compares the office count with the daily threshold.
`effective_attendance` then combines that answer with the day's correction and holiday to decide whether the day is
in-person.

Reports work on a `RecordView`, which holds every observation, correction, and holiday in a range of dates. The date is
what connects these records. An observation is identified by its number, and a correction or a holiday by its date. None
of them refers to another. Corrections and holidays have no history, so only their current state is known.

The [range of dates](../technical-proposal.md#8-time-model) covers the years 0000 to 9999 because the store sorts dates
as `YYYY-MM-DD` text, and that order is correct only for four-digit years.

## Invalid values

Constructors such as `QuarterlyQuota::new` check their input and return an error when it is invalid. Persistence builds
stored values through the same constructors, so a damaged record fails the same checks as bad input. These types have no
`Default`, because a default would hide a missing value.

Some combinations can only come from a bug in Rollcall, and those panic:

- `RecordView::new` panics when a record lies outside its range of dates or an observation number appears twice.
- `DayCounts::tally` panics when it receives an observation from another date.
- `assemble_sample` panics when the counts belong to another date or do not include the sample.
- `assemble_quarter_summary` panics when the view does not cover exactly one quarter.

## Configuration and directories

`parse_and_validate` walks the parsed TOML table one setting at a time. Deserializing into a struct would be shorter,
but it stops at the first error, and Rollcall [reports every invalid setting at
once](../technical-proposal.md#112-rules).

`paths` has its own rules for Windows paths. The answers from `std::path` depend on the operating system that the code
is compiled for, so the same text would be classified differently on a development computer that does not run Windows.
The rules are applied again after a relative path is joined to its base directory. A store directory that ends up on a
network share is therefore rejected, even when the setting itself looks local.

## Keeping the core free of input and output

`crates/rollcall-core/clippy.toml` bans the functions that read the clock, the environment, or a file. Turning off the
clock features of `jiff` would not work, because Cargo compiles one copy of `jiff` for the whole workspace and the shell
needs them.

The other crates call the core instead of repeating its rules. The local date, the day's counts, the next backup number,
and the name of a backup file are calculated only here.
