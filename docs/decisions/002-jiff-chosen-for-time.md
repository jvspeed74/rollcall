---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: none
---

# Use jiff as the only time library, and refuse an invocation in which `TZ` is set

## Context and Problem Statement

Each observation stores its captured instant and the offset that the host's timezone rules assign to it
([technical proposal §2.3](../technical-proposal.md#23-time), [§8](../technical-proposal.md#8-time-model)), and
observations are never changed ([§9.2](../technical-proposal.md#92-record-guarantees) item 1). An offset read from
the wrong rules is therefore permanent. Rollcall never assumes UTC when the rules cannot be resolved
([§3.3](../technical-proposal.md#33-design-principles) principle 5), and an operating-system failure is reported, not
raised as a defect ([§14](../technical-proposal.md#14-failure-handling-principles) item 5). No component except
network inspection may contain `unsafe` code ([§12.1](../technical-proposal.md#121-components)).

The core's record types are written against jiff: `RecordedInstant` holds a `jiff::Timestamp` and a
`jiff::tz::Offset`, and dates are `jiff::civil::Date`
([codebase-design §3.1](../codebase-design.md#31-rollcall-core)). jiff reads the host's timezone in two ways that
depart from §2.3 ([codebase-design §8](../codebase-design.md#8-objections-to-the-proposals-architecture) objection
1): `TimeZone::system()` falls back to `Etc/Unknown`, and `TimeZone::try_system()` reads the `TZ` environment variable
before the Windows timezone setting. `TZ` can differ between a scheduled invocation and a terminal invocation on one
host.

Which time library should Rollcall use, and how does the invocation shell read the host's timezone rules?

The decision covers the time library of every crate and the source of the offset that `SystemClock` captures. It does
not cover the stored encoding of instants and dates, which [store-design §4.3](../store-design.md#43-encoding-decisions)
records.

## Considered Options

* jiff 1.x in every crate; the shell refuses an invocation in which `TZ` is set
* chrono 0.4 in every crate
* jiff 1.x in the core and persistence; chrono 0.4 only in the shell's `SystemClock`

Labels: "source" was read from the cited crate source; "documentation" from the crate's published documentation or
README. The chrono results come from its `main` branch on 2026-12-11, `src/offset/local/mod.rs` and
`src/offset/local/windows.rs`, not from a release tag. The jiff `TZ` order comes from jiff 1.1.1, the version that
`jiff = "1.0.1"` resolves to (codebase-design objection 1).

| Requirement                                                            | jiff 1.x, refusing `TZ`                                                                                                    | chrono 0.4 everywhere                                                                                                        | jiff, with chrono for the clock                    |
|------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------|
| The offset never comes from `TZ`                                       | Met: the shell refuses before the clock is read, so `try_system()` reaches the Windows setting (source: `jiff-1.1.1/src/tz/system/mod.rs:184–195`) | Met: `Local` on Windows reads no environment variable and calls only `GetTimeZoneInformationForYear` (source)               | Met, as chrono                                     |
| A failed read of the timezone is a reported failure, not a panic or UTC | Met: `try_system()` returns an error, which becomes `ClockError::UnresolvableTimezone`; the fallback `system()` is banned by `clippy.toml` | **Not met:** `Local::now()` reaches `offset_from_utc_datetime(..).unwrap()`, which panics when the Windows call fails (source) | **Not met**, as chrono                             |
| No `unsafe` code outside network inspection                            | Met                                                                                                                        | Met                                                                                                                          | Met                                                |
| The timezone name is available to diagnose ([§5.1](../technical-proposal.md#51-evidence)) | Met: an IANA name mapped from the Windows identifier through CLDR `windowsZones` (documentation)                   | Not met: `Local` exposes only `FixedOffset` (source)                                                                        | Not met, as chrono                                 |
| Rules come from the host                                               | Partly: jiff embeds a tz database on Windows and applies the IANA rules mapped from the Windows identifier (documentation) | Met: Windows rules per year, from 2004, selecting the year from the UTC instant, which its own comment calls "technically wrong" (source) | Met, as chrono                       |
| The core's types and the store design need no rework                   | Met                                                                                                                        | **Not met:** `RecordedInstant`, `civil::Date`, the floor convention of store-design §4.3, D8, and properties P-4 and P-14 change | Met, with a conversion from `FixedOffset` to `jiff::tz::Offset` |
| Time libraries in the build                                            | 1                                                                                                                          | 1                                                                                                                            | 2                                                  |
| Packages added to `Cargo.lock`                                         | Not measured; `jiff` is declared but not locked                                                                            | Not measured                                                                                                                 | Not measured                                       |

## Decision Outcome

Chosen option: "jiff 1.x in every crate; the shell refuses an invocation in which `TZ` is set". It is the only option
that reports a failed timezone read as a failure, as §14 requires, and it keeps the core's types and the store design
as written. Refusing `TZ` removes the one way in which `try_system()` reads something other than the Windows setting.

The choice fixes the following:

* jiff is the only time library. No workspace crate declares `chrono` as a direct dependency.
* `SystemClock` reads the offset through `TimeZone::try_system()`. `clippy.toml` bans `TimeZone::system()` and
  `Zoned::now()`, which fall back to `Etc/Unknown`.
* `HostEnvironment` records whether `TZ` is present in the environment, including with an empty value. Stage 1 fails
  when it is, before the clock, the network, or the store is read (decision D16 of
  [codebase-design §9](../codebase-design.md#9-decisions)).

### Consequences

* Good, because every stored offset comes from the Windows timezone setting, in scheduled and terminal invocations
  alike.
* Good, because a host whose timezone cannot be resolved produces a reported failure and no observation.
* Good, because the diagnose operation can report the timezone name.
* Bad, because a user whose shell sets `TZ` must unset it before running Rollcall.
* Bad, because the offset follows the tz database embedded in the Rollcall build. A rule change that Windows applies
  before a Rollcall rebuild can give offsets that differ from the time Windows displays, and those offsets are stored
  permanently.
* Neutral, because the refusal can be relaxed later into honoring `TZ` and recording the timezone name. The reverse
  could not repair offsets already stored.

### Confirmation

Compliance is checked by:

* the dependency-edge test of [test-plan §8.3](../test-plan.md#83-dependency-edge-check-s2), which rejects `chrono`
  as a direct dependency of any workspace crate;
* the `clippy.toml` bans of [codebase-design §3.1 and §3.4](../codebase-design.md#3-per-crate-design);
* the shell tests `tz_set_fails_in_stage_1` and `host_environment_read_detects_tz` of
  [test-plan §5.4](../test-plan.md#54-rollcall-shell-l4-and-l5).

Revisit this decision if refusing `TZ` blocks a real use, if jiff gains a public function that reads the Windows
setting without consulting `TZ`, or if offsets from the embedded tz database are observed to differ from the Windows
display on a supported host.
