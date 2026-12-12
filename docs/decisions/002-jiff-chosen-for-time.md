---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: none
---

# Use jiff as the only time library, and refuse to run when `TZ` is set

## Context and Problem Statement

Each observation stores its captured instant and the offset that the host's timezone rules assign to it
([technical proposal §2.3](../technical-proposal.md#23-time), [§8](../technical-proposal.md#8-time-model)).
Observations are never changed ([§9.2](../technical-proposal.md#92-record-guarantees) item 1), so a wrong offset is
permanent. Three further constraints apply:

* Rollcall never assumes UTC when the rules cannot be resolved
  ([§3.3](../technical-proposal.md#33-design-principles) principle 5).
* An operating-system failure is reported as a failure, never raised as a defect
  ([§14](../technical-proposal.md#14-failure-handling-principles) item 5).
* Only network inspection may use `unsafe` code ([§12.1](../technical-proposal.md#121-components)).

The core's record types use jiff: `RecordedInstant` holds a `jiff::Timestamp` and a `jiff::tz::Offset`, and dates are
`jiff::civil::Date` ([codebase-design §3.1](../codebase-design.md#31-rollcall-core)). Two jiff functions depart from
§2.3 ([codebase-design §8](../codebase-design.md#8-objections-to-the-proposals-architecture) objection 1):

* `TimeZone::system()` falls back to `Etc/Unknown` when it cannot determine the timezone;
* `TimeZone::try_system()` reads the `TZ` environment variable before the Windows timezone setting, and `TZ` can
  differ between a scheduled invocation and a terminal invocation on one host.

Which time library should Rollcall use, and how does the invocation shell read the host's timezone?

This decision covers the time library of every crate and the source of the offset that `SystemClock` captures. The
stored encoding of instants and dates is in [store-design §4.3](../store-design.md#43-encoding-decisions).

## Considered Options

* jiff 1.x in every crate, refusing to run when `TZ` is set
* chrono 0.4 in every crate
* jiff 1.x in the core and persistence, with chrono 0.4 only in the shell's `SystemClock`

Each claim is labeled "source" (read from the crate's code) or "documentation" (read from its published documentation
or README). The jiff claims come from jiff 1.1.1, the version that `jiff = "1.0.1"` resolves to. The chrono claims come
from its `main` branch on 2026-12-11 (`src/offset/local/mod.rs`, `src/offset/local/windows.rs`), not from a release
tag.

| Requirement                                              | jiff, refusing `TZ`                                                                                                     | chrono everywhere                                                                                                   | jiff, with chrono for the clock                                   |
|----------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------|
| The offset never comes from `TZ`                         | Met: the shell refuses before reading the clock, so `try_system()` reaches the Windows setting (source: `src/tz/system/mod.rs:184–195`) | Met: on Windows, `Local` reads no environment variable and calls only `GetTimeZoneInformationForYear` (source) | Met                                                               |
| A failed timezone read is reported, not a panic or UTC   | Met: `try_system()` returns an error, which becomes `ClockError::UnresolvableTimezone` (source)                         | **Not met:** `Local::now()` calls `offset_from_utc_datetime(..).unwrap()`, which panics when the Windows call fails (source) | **Not met**                                                       |
| The timezone name is available to diagnose ([§5.1](../technical-proposal.md#51-evidence)) | Met: an IANA name, mapped from the Windows identifier through CLDR `windowsZones` (documentation) | Not met: `Local` exposes only a `FixedOffset` (source)                                                              | Not met                                                           |
| Offset rules come from Windows                           | Partly: jiff selects the zone from the Windows identifier and applies the rules of its embedded tz database (documentation) | Met: Windows rules for each year from 2004, chosen by the UTC year, which chrono's own comment calls "technically wrong" (source) | Met                                                               |
| The core's types and the store design stay as written    | Met                                                                                                                     | **Not met:** `RecordedInstant`, `civil::Date`, the floor convention of store-design §4.3, D8, and properties P-4 and P-14 change | Met, with a conversion from `FixedOffset` to `jiff::tz::Offset`   |
| No `unsafe` code outside network inspection              | Met                                                                                                                     | Met                                                                                                                 | Met                                                               |
| Time libraries in the build                              | 1                                                                                                                       | 1                                                                                                                   | 2                                                                 |

The number of packages each option adds to `Cargo.lock` is not measured.

## Decision Outcome

Chosen option: "jiff 1.x in every crate, refusing to run when `TZ` is set". It is the only option that reports a
failed timezone read as a failure (§14), and it leaves the core's types and the store design as written. Refusing
`TZ` closes the one path by which `try_system()` selects a zone other than the Windows setting.

The choice fixes the following:

* jiff is the only time library. No workspace crate depends directly on `chrono`.
* `SystemClock` reads the timezone through `TimeZone::try_system()`. `clippy.toml` bans `TimeZone::system()` and
  `Zoned::now()`, which fall back to `Etc/Unknown`.
* `HostEnvironment` records whether `TZ` is present, including with an empty value. When it is, stage 1 fails before
  the clock, the network, or the store is read (D16 in [codebase-design §9](../codebase-design.md#9-decisions)).

### Consequences

* Good, because every invocation, scheduled or interactive, uses the zone that Windows is set to.
* Good, because a host whose timezone cannot be resolved produces a reported failure and no observation.
* Good, because diagnose can report the timezone name.
* Bad, because a user whose shell sets `TZ` must unset it before running Rollcall.
* Bad, because the offset follows the tz database embedded in the Rollcall build. If Windows receives a rule change
  before Rollcall is rebuilt, the stored offset can differ from the time Windows displays, permanently.
* Neutral, because the refusal can later be relaxed into honoring `TZ` and recording the timezone name. The reverse
  could not repair offsets already stored.

### Confirmation

* The dependency-edge test of [test-plan §8.3](../test-plan.md#83-dependency-edge-check-s2) rejects `chrono` as a
  direct dependency of any workspace crate.
* The `clippy.toml` bans of [codebase-design §3](../codebase-design.md#3-per-crate-design) reject the fallback
  functions.
* The shell tests `tz_set_fails_in_stage_1` and `host_environment_read_detects_tz` of
  [test-plan §5.4](../test-plan.md#54-rollcall-shell-l4-and-l5) check the refusal.

Revisit this decision if refusing `TZ` blocks a real use, if jiff gains a public function that reads the Windows
setting without consulting `TZ`, or if an offset from the embedded tz database differs from the Windows display on a
supported host.
