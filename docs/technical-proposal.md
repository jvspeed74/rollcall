# Rollcall: Technical Proposal

| ---        | ---                                                                          |
|------------|------------------------------------------------------------------------------|
| **Status** | Approved                                                                     |
| **Date**   | 2026-11-21                                                                   |
| **Scope**  | System definition at the level of behavior, guarantees, and responsibilities |

---

<!-- TOC -->

* [Rollcall: Technical Proposal](#rollcall-technical-proposal)
    * [Abstract](#abstract)
    * [1. Introduction](#1-introduction)
        * [1.1 Motivation](#11-motivation)
        * [1.2 Purpose of this document](#12-purpose-of-this-document)
    * [2. Terminology](#2-terminology)
        * [2.1 Conventions](#21-conventions)
        * [2.2 Environment](#22-environment)
        * [2.3 Time](#23-time)
        * [2.4 Network evidence](#24-network-evidence)
        * [2.5 Attendance](#25-attendance)
        * [2.6 Records and backups](#26-records-and-backups)
        * [2.7 Components and settings](#27-components-and-settings)
    * [3. Goals, Non-goals, Design Principles, and Success Criteria](#3-goals-non-goals-design-principles-and-success-criteria)
        * [3.1 Goals](#31-goals)
        * [3.2 Non-goals](#32-non-goals)
        * [3.3 Design principles](#33-design-principles)
        * [3.4 Success criteria](#34-success-criteria)
    * [4. System Context](#4-system-context)
    * [5. Operations](#5-operations)
        * [5.1 Evidence](#51-evidence)
        * [5.2 Reports](#52-reports)
        * [5.3 Declarations](#53-declarations)
        * [5.4 Protection](#54-protection)
        * [5.5 Resource access by operation](#55-resource-access-by-operation)
    * [6. Detection Model](#6-detection-model)
        * [6.1 From the host to suffix candidates](#61-from-the-host-to-suffix-candidates)
        * [6.2 Classification and admission](#62-classification-and-admission)
        * [6.3 Fixed verdicts](#63-fixed-verdicts)
        * [6.4 Evidence retained for audit](#64-evidence-retained-for-audit)
        * [6.5 Inspection failure](#65-inspection-failure)
        * [6.6 Detection without side effects](#66-detection-without-side-effects)
    * [7. Attendance Model](#7-attendance-model)
        * [7.1 Daily qualification](#71-daily-qualification)
        * [7.2 Holidays, manual overrides, and effective attendance](#72-holidays-manual-overrides-and-effective-attendance)
        * [7.3 Quarterly progress](#73-quarterly-progress)
        * [7.4 Timestamp regressions](#74-timestamp-regressions)
    * [8. Time Model](#8-time-model)
    * [9. Persistence and Backup](#9-persistence-and-backup)
        * [9.1 The store](#91-the-store)
        * [9.2 Record guarantees](#92-record-guarantees)
        * [9.3 Durability](#93-durability)
        * [9.4 Backup guarantees](#94-backup-guarantees)
        * [9.5 Restoring a backup](#95-restoring-a-backup)
        * [9.6 Concurrent invocations](#96-concurrent-invocations)
    * [10. Invocation Model](#10-invocation-model)
        * [10.1 Lifetime](#101-lifetime)
        * [10.2 Order of work](#102-order-of-work)
        * [10.3 Interruption](#103-interruption)
    * [11. Configuration](#11-configuration)
        * [11.1 Contents](#111-contents)
        * [11.2 Rules](#112-rules)
    * [12. Logical Architecture](#12-logical-architecture)
        * [12.1 Components](#121-components)
        * [12.2 Dependencies](#122-dependencies)
        * [12.3 Rationale](#123-rationale)
        * [12.4 Technology choices](#124-technology-choices)
    * [13. Platform Support](#13-platform-support)
        * [13.1 Network sources and their translation](#131-network-sources-and-their-translation)
        * [13.2 Assumptions](#132-assumptions)
        * [13.3 Storage facts](#133-storage-facts)
    * [14. Failure Handling Principles](#14-failure-handling-principles)
    * [15. Security and Privacy](#15-security-and-privacy)
        * [15.1 Access](#151-access)
        * [15.2 Retained data](#152-retained-data)
        * [15.3 Volume](#153-volume)
    * [16. Risks](#16-risks)
    * [17. Alternatives Considered](#17-alternatives-considered)
    * [18. Open Questions](#18-open-questions)
    * [19. Deferred to Detailed Design](#19-deferred-to-detailed-design)

<!-- TOC -->
---

## Abstract

Rollcall is a command-line program that keeps a personal, local record of the days on which its user worked in person at
an office, and reports progress toward a quarterly requirement for office days. It infers, from the network
configuration of the user's own computer, whether that computer was connected to an office network; it stores the
reading taken at each sample as append-only evidence; it lets the user override the status of individual days and declare
holidays; and it produces consistent backups of its records. This proposal defines what the system is: its vocabulary,
its operations, the rules by which it reaches conclusions, the guarantees it offers about its records, and the division
of responsibilities among its parts. It deliberately stops short of low-level design.

---

## 1. Introduction

### 1.1 Motivation

An employer with a hybrid work arrangement may require a minimum number of office days per calendar quarter. Keeping
that tally by hand is error-prone: days are forgotten, holidays are miscounted, and the record cannot be checked after
the fact. A computer connected to an office network can carry evidence of that connection in its own network
configuration, in the form of the domain names that the office network assigns to it; [Section 13](#13-platform-support) records how this
evidence is read on Windows 11 and how far that reading has been verified. Rollcall reads that evidence at times chosen
by the user, records it, and turns the accumulated record into a daily and quarterly account of attendance.

### 1.2 Purpose of this document

This document fixes the definition of the system. It is intended to be read from start to
finish. The [Abstract](#abstract) and [Section 1](#1-introduction) use words in their ordinary sense. [Section 2](#2-terminology) defines every term that the rest of the
document uses in a technical sense, and each definition relies only on ordinary words and on terms defined before it.
Every section after [Section 2](#2-terminology) uses only terms defined there. Where the proposal depends on facts about operating systems
that have not yet been confirmed, it labels them as assumptions.

---

## 2. Terminology

### 2.1 Conventions

The words **must** and **must not** state requirements of the proposed system. The word **may** states either a
permitted behavior or a possible outcome that the system does not prevent. Indicative statements in Sections [5](#5-operations) through
[15](#15-security-and-privacy) that describe Rollcall's behavior are also requirements.

Statements about operating-system and database-engine behavior on which the design depends are collected in [Section 13](#13-platform-support),
where each carries one of three labels: **verified**, meaning observed directly,
by experiment or by reading the database engine's source; **measured**, meaning quantified by an experiment whose
conditions are stated; or **assumed**, meaning believed on the basis of documentation or prior work but not yet
observed.

### 2.2 Environment

**User.** The one person whose attendance Rollcall records.

**Host.** The computer on which Rollcall runs on the user's behalf, using the user's ordinary access rights.

**Caller.** Any agent outside Rollcall that starts it: the user at a terminal, or a scheduling facility that the user
has configured.

**Operation.** One unit of work that a caller may request. [Section 5](#5-operations) defines the eleven operations.

**Invocation.** One run of Rollcall, started by a caller, that performs exactly one operation and then ends.

**Configuration.** The set of settings, supplied by the user in a document that the caller identifies or that Rollcall
finds at its default location, that govern an invocation. [Section 11](#11-configuration) defines its contents.

**Interruption.** The end of an invocation without orderly completion, caused by external termination of its process, a
program defect, an operating-system crash, or loss of power to the host.

### 2.3 Time

**Captured instant.** The moment at which an invocation reads the host clock, at the full resolution that the clock
provides. An invocation captures at most one instant. Two captured instants are equal only if they are identical at that
resolution.

**Timezone rules.** The rules that assign to each instant the difference between local time and Coordinated Universal
Time (UTC) in the timezone to which the host is set. The host's setting selects the timezone; the rules themselves come
from the timezone database built into Rollcall.

**Offset.** The difference between local time and UTC that the timezone rules assign to the captured instant, to the
second.

**Timezone name.** The identifier of the timezone rules, when the host supplies one.

**Local date.** The calendar date of a captured instant, evaluated at its offset.

**Weekday** and **weekend date.** A date is a weekday if it falls on Monday through Friday, and a weekend date if it
falls on Saturday or Sunday. The classification belongs to the date itself, not to the date on which an operation runs.

### 2.4 Network evidence

**Network adapter.** A network interface reported by the host operating system. An adapter is **active** when the
operating system reports its operational status as up.

**Adapter name.** The name that the operating system shows the user for an adapter. It may be empty, and it need not
be unique among the adapters of one host.

**Adapter description.** The text that the operating system shows for the device behind an adapter, such as
`Microsoft Hyper-V Network Adapter #3`. It may be empty, and it need not be unique among the adapters of one host.

**Domain name** and **label.** A domain name is a sequence of nonempty labels separated by single dots, such as
`corp.example`, whose labels are `corp` and `example`. A label contains no character with the Unicode `White_Space`
property.

**DNS suffix.** A text that the operating system associates with an adapter for the purpose of name resolution. A DNS
suffix is compared after one trailing dot, if present, is removed. A DNS suffix is **malformed** if it is not valid
UTF-16 or if, after that removal, it is not a domain name. An empty or malformed DNS suffix is retained as observed.

**Suffix source.** The role in which the operating system reports a DNS suffix. There are two sources:

- **primary**: the single connection-specific domain name of an adapter;
- **search**: a domain that the operating system appends to unqualified names during resolution.

**Suffix candidate.** One DNS suffix reported for one adapter, together with its suffix source.

**Snapshot.** The complete list of active adapters produced by one successful reading of the host, in the order the
operating system reports them. For each adapter it contains the adapter name, the adapter description, the adapter's
suffix candidates, and the adapter's IPv4 addresses. The suffix candidates begin with the primary candidate, and the
search candidates follow in the order that [Section 13.1](#131-network-sources-and-their-translation) states. A snapshot
may contain no adapters.

**Inspection failure.** The outcome of a reading of the host that could not be completed. It identifies the step that
failed and, when the operating system supplies one, the operating system's error code. A partially completed reading is
an inspection failure, never a snapshot.

**Inspection.** One reading of the host's active adapters. An inspection produces either a snapshot or an inspection
failure.

**Office pattern.** A pattern, supplied by the user, that identifies the office network. A pattern takes one of two
forms:

- an **exact** pattern is a domain name containing no `*`, such as `corp.example`; it matches only a DNS suffix equal to
  that name;
- a **subdomain** pattern is `*.` followed by a domain name containing no `*`, called its **base name**, such as
  `*.corp.example`; it matches any DNS suffix formed by adding one or more labels in front of the base name, such as
  `host.corp.example` or `a.b.corp.example`, but not the base name itself and not a name that merely ends in the same
  characters, such as `evil-corp.example`.

Every other text is an invalid pattern: in particular, a text containing `*` anywhere other than as a whole leftmost
label, a text containing a character with the Unicode `White_Space` property (such as U+0020, U+00A0, or U+3000), a
text ending in a dot, and a text with an empty label. Comparison treats the ASCII letters A through Z as equal to a
through z and treats every other character as equal only to itself. An empty or malformed DNS suffix matches no office
pattern.

**Pattern list.** The ordered list of office patterns in force for an invocation.

**Admission policy.** The rule that decides which suffix candidates may produce a match. It consists of:

- the set of **admitted suffix sources**; a candidate whose source is not admitted never matches;
- a list of **adapter exclusions**; each exclusion names either an adapter name or an adapter description, and excludes
  every adapter whose whole name, or respectively description, equals that text under the comparison that office
  patterns use. The text must not be empty, because an empty text would exclude every adapter whose name or description
  is empty.

**Classification.** The application of a pattern list and an admission policy to a snapshot. Classification examines the
adapters in snapshot order and skips excluded adapters. Within each remaining adapter it examines the admitted suffix
candidates in order, and for each candidate it tries the office patterns in pattern-list order. The first adapter,
candidate, and pattern that match form the **match**.

**Matching rules.** The pattern forms, the comparison rule, the meaning of admission and exclusion, and the order of
classification, all as stated above. Each revision of the matching rules has a distinct **version**.

**Detection profile.** The pattern list, the admission policy, and the version of the matching rules, taken together. To
classify a snapshot with a detection profile is to apply its pattern list and admission policy under that version of the
matching rules.

**Verdict.** The outcome reached for one inspection: **office detected** when classification of its snapshot finds a
match, and **office not detected** when classification finds no match or when the inspection failed.

**Provenance.** The identification of a match: the matched adapter, by its position in the snapshot; the matched suffix
candidate, by its position within that adapter, with its value and source; and the matched office pattern exactly as the
user supplied it.

**Observation.** The stored record of one inspection made in order to record attendance. It contains the captured
instant with its offset, either the snapshot or the inspection failure, the detection profile in force, the verdict,
and, for an office-detected verdict, its provenance. The local date of an observation is the local date of its recorded
instant and offset.

**Sample.** The act of capturing an instant, performing one inspection, classifying the snapshot when there is one, and
storing the resulting observation. The operation that performs it is the **sample operation**.

**Ingestion order.** The order in which observations are stored. Each observation receives an **observation number**, a
positive integer that increases in ingestion order and is independent of the clock.

### 2.5 Attendance

**Office count** and **total count.** For one local date, the number of observations with an office-detected verdict and
the number of all observations, respectively.

**Daily threshold.** A positive integer set in the configuration.

**Daily qualification.** The assessment of one date from its observations alone. A date is in exactly one of three
states: **no observations**; **below threshold**, when it has observations and its office count is less than the daily
threshold; and **qualifies**, when its office count is at least the daily threshold. Because the daily threshold is at
least 1, a date with no observations cannot qualify.

**Holiday.** A date that the user has declared a non-working day. A **weekday holiday** is a holiday that is a weekday;
a **weekend holiday** is a holiday that is a weekend date.

**Attendance status.** Either **office** or **remote**, as applied to a date. It is distinct from the verdict of an
observation, and an office-not-detected verdict does not by itself make a date remote.

**Manual override.** A user-recorded attendance status for one date, with an optional free-text reason. An empty
reason is the same as no reason. A date has at most one manual override.

**Declaration.** A fact about a date that the user asserts: a holiday or a manual override. A declaration is not
derived from any observation.

**Effective attendance.** The attendance status of a date, determined in this order of precedence:

1. a manual override, if one exists, decides;
2. otherwise, a weekday holiday is office;
3. otherwise, the date is office exactly when it qualifies.

A date with no observations, no holiday, and no manual override is therefore remote.

**Office day.** A date whose effective attendance is office.

**Quarter.** A calendar year together with one of its four quarters: January through March, April through June, July
through September, or October through December, each inclusive. The quarter **containing** a date is the quarter of that
date's year whose months include the date's month.

**Quarterly quota.** The number of office days, set in the configuration, required in every quarter.

**Timestamp regression.** An observation whose captured instant is strictly earlier than the latest captured instant
among the observations of the same local date that precede it in ingestion order. The first observation of a local date
is never a timestamp regression, and an observation whose instant equals that latest instant is not one.

### 2.6 Records and backups

**Store.** The single local database in which Rollcall keeps its records, together with the companion files that the
database engine manages beside it. [Section 9.1](#91-the-store) lists its contents.

**Live mode.** The mode in which the store operates during normal use, which allows readers to proceed while one
invocation writes. A file copied out of the store is produced in a different, standalone mode.

**Durable.** A change is durable when it is guaranteed to survive a subsequent loss of power to the host or crash of its
operating system, provided the storage device honors requests to flush data to it.

**Backup artifact.** A file that contains a complete, consistent copy of the store and opens without the store's
companion files.

**Backup sequence number.** A positive integer that Rollcall reserves durably before it creates each backup artifact.

**Backup.** The act of reserving a backup sequence number and copying the store into a backup artifact. The operation
that performs it is the **backup operation**.

**Restore.** The replacement of the store by a backup artifact, performed by the user outside Rollcall ([Section 9.5](#95-restoring-a-backup)).

**Flush.** A request that the operating system write a file's data to the storage device.

### 2.7 Components and settings

**Component.** A group of related responsibilities behind one interface, which hides one design decision from every
other component. A component is a division of responsibility; it does not state how the code is divided.

**Pure.** A rule or a component is pure when it performs no input or output, never reads the clock, and receives every
input as a value.

**Timekeeping.** The component that captures the instant and determines its offset and its local date.

**Network inspection.** The component that performs inspections and translates the operating system's report into a
snapshot or an inspection failure.

**Detection.** The component that applies the matching rules, in every version, and reaches the verdict of each
inspection.

**Attendance.** The component that determines the effective attendance of every date and the progress toward the
quarterly quota.

**Path resolution.** The component that determines the location named by a path that the user or the caller has written.

**Configuration rules.** The component that reads the configuration document and reports every violation in it.

**Persistence.** The component that owns the store and backups.

**Orchestration.** The component that performs each operation by ordering the work of the other components.

**Command interface.** The component that receives the caller's request and presents its outcome.

**Composition root.** The part of Rollcall that begins every invocation, passes to the components the facts of its
environment as values, and connects the components to one another. It reaches no conclusion and is not a component.

[Section 12](#12-logical-architecture) states the responsibilities and dependencies of the nine components in full.

**Reporting policy.** The quarterly quota and the daily threshold.

**Detection settings.** The pattern list and the admission policy.

**Location settings.** The directory that holds the store and the default directory for backup artifacts.

[Section 11](#11-configuration) states the constraints and defaults of every setting.

---

## 3. Goals, Non-goals, Design Principles, and Success Criteria

### 3.1 Goals

| ID  | Goal                                                                                                                                                                                  |
|-----|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| G-1 | Record, at each sample, what the host's network showed and the verdict reached from it, as append-only evidence with its provenance, subject to the durability limits of [Section 9.3](#93-durability). |
| G-2 | Report effective attendance for any range of dates and progress toward the quarterly quota for any quarter.                                                                           |
| G-3 | Allow the user to record manual overrides and manage holidays without altering any observation.                                                                                       |
| G-4 | Retain with each observation enough evidence to explain its verdict and to identify the observations that a different detection profile would have classified differently.            |
| G-5 | Produce backup artifacts that are consistent, open independently, never overwrite an existing file, and are numbered by a sequence whose reservations survive power loss.             |
| G-6 | Run on Windows 11 hosts that have x64 or ARM64 processors, with the user's ordinary access rights and no supporting services beyond those of the operating system.                    |

### 3.2 Non-goals

| ID  | Non-goal                                                                                | Reason                                                                                                                           |
|-----|-----------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------|
| N-1 | Scheduling. Rollcall does not decide when to sample, and keeps no resident process.     | The operating system provides a scheduling facility (assumption A-8); owning another would add a long-lived process for no gain. |
| N-2 | Proof of physical presence.                                                             | A matching DNS suffix shows a network connection, not the user's location.                                                       |
| N-3 | Changing the host's network configuration, resolving names, or contacting another host. | Rollcall observes the host; it does not act on the network.                                                                      |
| N-4 | Serving more than one user, or sharing a store across hosts.                            | The record is personal and local.                                                                                                |
| N-5 | Detection by resolved host names or by address ranges.                                  | Reserved as possible future detection methods ([Section 17](#17-alternatives-considered)).                                                                      |
| N-6 | Repairing a damaged store, or migrating a store to a different structure.               | Silent repair or migration can destroy evidence; Rollcall reports such a store instead.                                          |
| N-7 | Hosts other than Windows 11, including Linux, macOS, and other releases of Windows.     | Each platform requires its own reader, its own verified evidence, and its own maintenance.                                       |

### 3.3 Design principles

1. **Evidence before conclusions.** Each observation records what was observed and the detection profile applied to it.
2. **Fixed verdicts, derived assessments.** The verdict of an observation is fixed when the observation is stored. Every
   other conclusion, including daily qualification, effective attendance, and quarterly progress, is derived each time a
   result is produced and is never stored.
3. **One invocation, one operation.** Each invocation performs one operation and ends.
4. **Least access.** Each operation reads or writes only the resources it needs ([Section 5.5](#55-resource-access-by-operation)).
5. **Refusal over guessing.** Rollcall never substitutes a default for something it cannot determine: unresolvable
   timezone rules, an inaccessible store, or an invalid stored value causes a reported failure, not a silent fallback.
6. **Contained operating-system dependence.** Operating-system-specific network code is confined to one component, and
   every other dependence on the operating system is confined to the component that owns the affected resource or to the
   composition root. The rules that reach conclusions contain no operating-system-specific code.

### 3.4 Success criteria

| ID   | Criterion                                                                                                                                                                                                                                                                                                  |
|------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| SC-1 | For every observation with a snapshot, applying its recorded detection profile to its recorded snapshot reproduces its recorded verdict and provenance exactly.                                                                                                                                            |
| SC-2 | For the same snapshot and the same detection profile, the sample operation and the diagnose operation reach the same verdict and provenance.                                                                                                                                                               |
| SC-3 | Effective attendance agrees with the precedence of [Section 2.5](#25-attendance) for all 27 combinations of manual override (none, office, remote), holiday status (none, weekday holiday, weekend holiday), and daily qualification (no observations, below threshold, qualifies).                        |
| SC-4 | Every backup artifact reported as complete opens on its own and passes the database engine's full integrity check, including when another invocation writes to the store during the copy.                                                                                                                  |
| SC-5 | No two backup operations on one store receive the same backup sequence number, except across a restore ([Section 9.5](#95-restoring-a-backup)).                                                                                                                                                                                      |
| SC-6 | The complete test suite passes on Windows 11 for each supported processor architecture; [Section 13](#13-platform-support) states, for each architecture, whether the suite ran natively or under emulation. |

---

## 4. System Context

Rollcall runs entirely on the host. A caller starts an invocation; the invocation reads the configuration, reads the
host clock and network facilities as its operation requires, reads and writes the store as its operation requires,
returns its result to the caller, and ends.

```mermaid
flowchart TB
    caller(["Caller: the user or a scheduling facility"])
    subgraph host["Host"]
        config[/"Configuration document"/]
        inv["Rollcall invocation"]
        clock["Host clock"]
        net["Host network facilities"]
        store[("Store: database and companion files")]
        dest[("Backup destination")]
    end
    caller -->|" starts one invocation "| inv
    inv -->|" result "| caller
    config -->|" read "| inv
    clock -->|" read "| inv
    net -->|" read "| inv
    inv <-->|" read and write "| store
    inv -->|" backup artifacts "| dest
```

No other application process participates. Rollcall requires no database server, no background service of its own, and
no elevated privileges. More than one invocation may run at the same time against the same store, for example a
scheduled sample and a report requested by the user; [Section 9.6](#96-concurrent-invocations) states how they coexist.

---

## 5. Operations

Rollcall offers eleven operations in four groups.

### 5.1 Evidence

| Operation    | Behavior                                                                                                                                                                                                                                                                               | Result                                                                                                                                                                                                                                       |
|--------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Sample**   | Captures the instant, performs one inspection, classifies the snapshot with the current detection profile, and stores exactly one observation. When the inspection fails, it stores an observation with the inspection failure and an office-not-detected verdict, and then reports the failure. | The verdict, the local date, that date's office and total counts including the new observation, and the date's daily qualification.                                                                                                          |
| **Diagnose** | Captures the instant, performs one inspection, and classifies the snapshot with the current detection profile. It never reads or writes the store.                                                                                                                                     | The timezone name and captured instant; every active adapter with its suffix candidates, IPv4 addresses, and whether it is excluded; for each candidate, whether it is admitted, whether it matches, and the first office pattern that it matches; and the verdict with its provenance. |

### 5.2 Reports

| Operation           | Behavior                                                                                                                                     | Result                                                                                                                                                                                            |
|---------------------|----------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Quarter summary** | Selects the requested quarter, by default the one containing the invocation's local date, and assesses every date in it.                     | The quarter and its first and last dates; the number of office days; the quarterly quota; the number of days still required; the number of days left; and the weekday holidays in the quarter.    |
| **Daily history**   | Assesses every date in a requested inclusive range, in ascending order, including dates with no observations. An inverted range is rejected. | For each date: its effective attendance, whether it is a holiday, whether it has a manual override, and the observation numbers of its timestamp regressions.                                     |

The number of days still required is the quarterly quota minus the number of office days, or zero if that difference
is negative. The number of days left is the number of dates in the selected quarter that are on or after the
invocation's local date: the whole quarter when the quarter lies in the future, and zero when it lies in the past.

### 5.3 Declarations

| Operation             | Behavior                                                                                                                                         | Result                                                         |
|-----------------------|--------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------|
| **Set override**      | Creates or replaces the manual override for one date. Replacing a manual override replaces its reason.                                           | Acknowledgment.                                                |
| **Remove override**   | Deletes the manual override for one date.                                                                                                        | Acknowledgment, or a report that no manual override existed.   |
| **List overrides**    | Lists manual overrides in ascending date order, optionally bounded below, above, or both, inclusively. An inverted pair of bounds is rejected.   | Each manual override's date, attendance status, and reason.    |
| **Add holiday**       | Declares one date a holiday. Declaring an existing holiday succeeds and creates no duplicate.                                                    | Acknowledgment.                                                |
| **Remove holiday**    | Removes one holiday.                                                                                                                             | Acknowledgment, or a report that the date was not a holiday.   |
| **List holidays**     | Lists all holidays in ascending date order.                                                                                                      | The holiday dates, possibly none.                              |

Declarations never alter an observation, and each of these operations changes only its own kind of record.

### 5.4 Protection

| Operation  | Behavior                                                                                                                                                   | Result                                                     |
|------------|------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------|
| **Backup** | Performs one backup into the configured backup directory, or into a destination directory supplied with the invocation. The directory must exist. [Section 9.4](#94-backup-guarantees) states its guarantees. | The backup artifact's path and its backup sequence number. |

### 5.5 Resource access by operation

Each operation accesses only the resources marked in the following table.

| Operation                         | Configuration | Clock | Network | Store          | Backup destination |
|-----------------------------------|---------------|-------|---------|----------------|--------------------|
| Sample                            | read          | read  | read    | read and write | —                  |
| Diagnose                          | read          | read  | read    | —              | —                  |
| Quarter summary                   | read          | read  | —       | read           | —                  |
| Daily history                     | read          | —     | —       | read           | —                  |
| Set override, Remove override     | read          | —     | —       | read and write | —                  |
| List overrides, List holidays     | read          | —     | —       | read           | —                  |
| Add holiday, Remove holiday       | read          | —     | —       | read and write | —                  |
| Backup                            | read          | read  | —       | read and write | write              |

An operation marked "read" for the store never changes its records. Any operation that uses the store creates it when it
does not exist and places it in live mode when it is not ([Section 9.5](#95-restoring-a-backup)); the database engine may also update its
companion files during a read.

---

## 6. Detection Model

### 6.1 From the host to suffix candidates

An inspection reads every active adapter and, for each, the DNS suffixes that the operating system associates with it.
The operating system reports these in its own form; Network inspection ([Section 12.1](#121-components)) translates that report into suffix
candidates. The translation assigns each value its suffix source, preserves the order in which the operating system
reports adapters and values, and reports every value, including empty and repeated values. It applies no judgment about
which values matter: every rule that can affect a verdict belongs to classification. [Section 13.1](#131-network-sources-and-their-translation) records the
translation.

### 6.2 Classification and admission

Classification follows the definition in [Section 2.4](#24-network-evidence). Its two policy inputs are the pattern list and the admission
policy:

- the **pattern list** states which domain names identify the office;
- the **admission policy** states which suffix sources may count as office evidence, and which adapters are never
  considered.

The following diagram traces one classification, from the outcome of an inspection to the verdict.

```mermaid
flowchart TD
    insp(["Inspection"]) --> snap{"Snapshot obtained?"}
    snap -->|" no: inspection failure "| nonoffice["Verdict: office not detected"]
    snap -->|" yes "| adapter{"Another adapter, in snapshot order?"}
    adapter -->|" none left "| nonoffice
    adapter -->|" next adapter "| excluded{"Adapter excluded?"}
    excluded -->|" yes "| adapter
    excluded -->|" no "| candidate{"Another admitted candidate, in order?"}
    candidate -->|" none left "| adapter
    candidate -->|" next candidate "| pattern{"Another office pattern, in pattern-list order?"}
    pattern -->|" none left "| candidate
    pattern -->|" next pattern "| matches{"Candidate matches pattern?"}
    matches -->|" no "| pattern
    matches -->|" yes "| office["Verdict: office detected, with provenance"]
```

The admission policy exists because a domain name can appear on a host for reasons unrelated to location. Virtual
private network software can install the office domain on its tunnel adapter, as a primary or search candidate, when the
user connects from elsewhere (assumption A-3). An adapter exclusion naming the tunnel adapter's name or description is
the means of preventing an office-detected verdict from such a candidate.

The proposed default admission policy admits both the primary and the search source and contains no adapter exclusions.
[Section 18](#18-open-questions) records this default as open for confirmation.

### 6.3 Fixed verdicts

The verdict of an observation is reached once, when the observation is stored, using the detection profile in force at
that moment, and it is never reached again. A later change to the pattern list, the admission policy, or the matching
rules affects only observations stored after the change. As a result, the verdicts of past observations do not depend on
the current configuration, and the office counts of past dates change only when observations are added to them or when
the store returns to an earlier committed state (Sections [9.3](#93-durability) and [9.5](#95-restoring-a-backup)).

For every observation that contains a snapshot, applying its recorded detection profile to its recorded snapshot
reproduces its recorded verdict and provenance. An office-detected verdict always has provenance, and an
office-not-detected verdict never does.

### 6.4 Evidence retained for audit

Each observation retains its complete snapshot, including adapters that the admission policy excluded and candidates it
did not admit, together with the detection profile that produced its verdict. This retention serves two purposes:

1. it explains every verdict, because the evidence, the profile, and the provenance are all on record;
2. it makes it possible to determine, for any alternative detection profile whose matching rules Rollcall implements,
   which past observations would have received a different verdict.

Rollcall retains the ability to apply every version of the matching rules that appears in its record. Retained evidence
never changes a stored verdict; the user changes the effective attendance of a past date by recording a manual
override for it.

### 6.5 Inspection failure

When an inspection fails, the sample operation stores an observation that contains the inspection failure and an
office-not-detected verdict, and only then reports the failure to the caller. An inspection failure is therefore
distinguishable in the record from a completed inspection that found no match. If the observation cannot be stored, the
storage failure is reported instead, and no observation exists. The diagnose operation reports an inspection failure
without storing anything, and gives neither the captured instant nor a verdict with it.

### 6.6 Detection without side effects

Inspection only reads. Rollcall never changes adapter settings, never resolves names, never contacts another host, and
never combines readings from more than one inspection into one snapshot.

---

## 7. Attendance Model

### 7.1 Daily qualification

Daily qualification is derived from the office count of a date and the daily threshold in the current configuration.
Because verdicts are fixed ([Section 6.3](#63-fixed-verdicts)), adding observations to a date can raise its office count but never lower it;
under an unchanged daily threshold, a date that qualifies continues to qualify unless the store returns to an earlier
committed state. A change to the daily threshold may change the daily qualification of any date, past or future, without
any change to the record.

### 7.2 Holidays, manual overrides, and effective attendance

Effective attendance is derived for every date from its manual override, its holiday status, and its daily
qualification, by the precedence stated in [Section 2.5](#25-attendance):

```mermaid
flowchart TD
    date(["Date"]) --> manualOverride{"Manual override?"}
    manualOverride -->|" office "| office["Office"]
    manualOverride -->|" remote "| remote["Remote"]
    manualOverride -->|" none "| holiday{"Weekday holiday?"}
    holiday -->|" yes "| office
    holiday -->|" no "| qualification{"Daily qualification"}
    qualification -->|" qualifies "| office
    qualification -->|" below threshold or no observations "| remote
```

Its consequences are as follows:

- a manual override applies to a date with no observations and to a holiday;
- a weekday holiday is an office day without any observations;
- a weekend holiday is reported as a holiday but receives no automatic credit; it is an office day only by daily
  qualification or by manual override.

### 7.3 Quarterly progress

The quarter summary counts each date of the selected quarter at most once, according to its effective attendance. It
includes dates later than the invocation's local date: a future weekday holiday or a future manual override to office
already counts toward the quarter. The quarterly quota is the same for every quarter.

### 7.4 Timestamp regressions

The captured instants of observations need not increase in ingestion order: a time correction can set the host clock
back, and concurrent samples can be stored in an order different from the order of their captured instants, because each
sample captures its instant before it opens the store ([Section 10.2](#102-order-of-work)). Rollcall never alters or discards an observation
for this reason. Daily history instead reports, for each date, the observation numbers of its timestamp regressions.
Comparison uses captured instants, never local wall-clock times, so a change of offset, such as the repeated local hour
at the end of daylight-saving time, does not by itself produce a timestamp regression. Because timestamp regressions are
defined within one local date, a backward clock movement across midnight that places an observation on an earlier local
date is reported only when that earlier date already holds an observation with a later captured instant; its position
relative to the observations of the later date is not reported.

---

## 8. Time Model

An invocation that needs the clock captures one instant and uses it throughout. The timezone rules determine the offset
of that instant. An observation records the captured instant and its offset, and its local date is determined by them;
one rule in Timekeeping defines that determination. Because the timezone rules are built into Rollcall, the offset can
differ from the time that the host displays when the host has received a rule change that the Rollcall build predates.

Rollcall works with dates from 0000-01-01 through 9999-12-31. A date outside that range is invalid input, and an
invocation that captures an instant whose local date lies outside it fails.

If the host's timezone setting names rules that cannot be resolved, no reliable offset exists, and the invocation fails
before it reads the network or the store; Rollcall never assumes UTC in their place. Every invocation whose environment
sets the `TZ` variable, even to an empty value, fails before it reads the configuration, whether or not its operation
reads the clock, because the variable can name rules other than the host's setting. A host that supplies no timezone
name is not a failure, provided its timezone rules yield an offset.

Results that depend on the current date, such as the number of days left in a quarter, use the invocation's local date.
Each backup artifact is named with the captured instant, expressed in UTC to the whole second, and its backup sequence
number, as in `rollcall-20251215T143005Z-42.sqlite3`, so that its name is unique and does not depend on the host's
timezone.

---

## 9. Persistence and Backup

### 9.1 The store

The store is a single local database file, managed by an embedded database engine ([Section 12.4](#124-technology-choices)), together with the
companion files that the engine maintains beside it. It holds observations, including their snapshots or inspection
failures and their detection profiles; manual overrides; holidays; and the most recently reserved backup sequence
number. The store must reside on a file system local to the host. Any operation that uses the store creates it, and the
directory that contains it, when they do not exist. Rollcall creates no other directory: a backup into a directory that
does not exist fails.

### 9.2 Record guarantees

1. **Append-only evidence.** No operation modifies or deletes an observation. Each sample adds exactly one observation;
   repeated samples are never merged.
2. **Atomic changes.** Each sample, each change to a manual override, and each change to holidays is applied
   completely or not at all. Everything that an observation contains is committed together.
3. **Consistent reports.** Each report reads observations, manual overrides, and holidays from one consistent view of
   the store, so that a change committed by a concurrent invocation is either wholly included or wholly excluded.
4. **Validation on read.** A stored value that violates its rules causes a reported failure; Rollcall never substitutes
   a default for an invalid stored value.
5. **No repair or migration.** A store that fails identity or structure validation is reported and left unmodified.
   Damage is reported when the database engine encounters it. Apart from the engine's own recovery of incomplete changes
   and the switch into live mode ([Section 9.5](#95-restoring-a-backup)), Rollcall never repairs, migrates, or otherwise rewrites a store.

### 9.3 Durability

All guarantees in this section assume a storage device that honors requests to flush data to it.

Ordinary changes, which are observations, manual overrides, and holidays, are committed without forcing them to the
storage device at each commit. A loss of power or a crash of the operating system can therefore discard ordinary changes
committed since the database engine last forced its files to the device; the store then returns to one earlier committed
state, in which recently added records may be absent and recently removed manual overrides or holidays may be present
again. This proposal does not bound the size of that window; it depends on the engine's schedule for forcing its files
to the device. On Windows 11, a flush reaches the storage device (assumption A-6).

The reservation of a backup sequence number is the one change that receives the strongest durability the host provides:
once Rollcall confirms a reservation, the number remains consumed even if power is lost immediately afterward.

### 9.4 Backup guarantees

A backup proceeds in a fixed order, and each step depends on the success of the one before it:

1. **Reserve.** Rollcall reserves the next backup sequence number and confirms that the reservation is durable.
2. **Create.** Rollcall creates the destination file exclusively. If a file already exists at that path, the backup
   fails and the existing file is left untouched. If the file cannot be created for another reason, such as a missing
   directory, the backup fails and no file is created. The reserved number is consumed in both cases.
3. **Copy.** Rollcall writes into the new file a consistent copy of the store that includes every change committed
   before the copy began. The copy must open on its own, without the store's companion files. When it is complete,
   Rollcall confirms, where the platform allows, that the file at the path is the one it created, and the copy must then
   pass the database engine's full integrity check. During the copy, the database engine writes a temporary file beside
   the destination.
4. **Release and report.** Rollcall closes every resource it holds and only then reports success with the backup
   artifact's path and backup sequence number.

```mermaid
flowchart TD
    reserve["Step 1: reserve the next backup sequence number and confirm durability"]
    create["Step 2: create the destination file exclusively"]
    copy["Step 3: copy a consistent store into the new file"]
    release["Step 4: release every resource"]
    success(["Success: path and backup sequence number"])
    noFile["Failure: no file created"]
    collision["Failure: existing file untouched, number consumed"]
    notCreated["Failure: no file created, number consumed"]
    cleanup["Remove the file this backup created"]
    removed["Failure: number consumed"]
    residual["Failure: both causes and the remaining path reported"]
    kept["Failure: file left in place, path and number reported"]
    reserve -->|" confirmed "| create
    reserve -->|" not confirmed "| noFile
    create -->|" created "| copy
    create -->|" path already exists "| collision
    create -->|" creation failed "| notCreated
    copy -->|" complete "| release
    copy -->|" failed "| cleanup
    copy -->|" file not confirmed as the one created "| kept
    cleanup -->|" removed "| removed
    cleanup -->|" removal failed "| residual
    release -->|" released "| success
    release -->|" store did not close "| kept
```

A reserved backup sequence number is never issued again by the same store, whether the backup succeeds, fails, or is
interrupted; [Section 9.5](#95-restoring-a-backup) states the one exception.

If the copy fails, including by failing the integrity check, Rollcall attempts to remove the file it created and no
other; if removal also fails, Rollcall reports both failures and the path of the remaining file. In two cases Rollcall
leaves the file in place and reports a failure with its path and backup sequence number:

- Rollcall cannot confirm that the file at the path is the one it created, so removing it could delete another program's
  file;
- the copy is complete, but the store does not close.

Rollcall does not remove the temporary file that the database engine writes beside the destination. A reported success
does not guarantee that the backup artifact itself survives a loss of power that follows immediately. Backup sequence
numbers order reservations; when backups overlap, they do not order backup artifacts by the freshness of their contents.

### 9.5 Restoring a backup

None of the eleven operations performs a restore; the user restores a backup artifact by copying it into the place of
the store. A restore must be performed while no invocation is running, and the replaced store's companion files must be
removed before the backup artifact is copied into place, because a companion file left from the replaced store can
corrupt the restored store. A restore discards every record made after the backup artifact was taken, and it returns the
backup sequence to the number recorded in the artifact, so numbers issued after that point can be issued again.

A backup artifact is in standalone mode. When Rollcall opens a store, it first confirms that the file is a Rollcall
store with a compatible structure; only then, and only if necessary, does it switch the store into live mode. A file
that fails this identity check is reported and left unmodified.

### 9.6 Concurrent invocations

Any number of invocations may use one store at the same time. The database engine's locking serializes their changes.
Every change requests write access at its start, so that contention is resolved by waiting rather than by failure
partway through. When an invocation cannot obtain access within a bounded waiting time, it fails and reports contention
rather than proceeding. The switch into live mode ([Section 9.5](#95-restoring-a-backup)) cannot proceed while another invocation reads or
writes the store: it waits within the bounded waiting time while another invocation reads it, fails at once if another
invocation is writing to it, and proceeds when other invocations merely have it open ([Section 13.3](#133-storage-facts)). Two concurrent
backups never receive the same backup sequence number and never lose a reservation.

---

## 10. Invocation Model

### 10.1 Lifetime

Each invocation performs one operation and ends. Rollcall keeps no process running between invocations and owns no
schedule; the user's scheduling facility starts the sample operation at whatever cadence the user chooses.

A run of Rollcall that is asked only for help or for its version performs no operation, so it is not an invocation. It
answers and ends successfully, without reading the configuration and whether or not the environment sets the `TZ`
variable.

### 10.2 Order of work

Every invocation proceeds through the following stages, omitting those its operation does not need:

1. read and validate the entire configuration and the operation's inputs, resolve every directory once, and, before
   reading the configuration, refuse an environment that sets the `TZ` variable;
2. capture the instant;
3. perform the inspection;
4. open the store;
5. perform the operation;
6. release every resource and deliver the result.

```mermaid
flowchart LR
    s1["Refuse a set TZ, validate configuration and inputs, resolve directories"] --> s2["Capture the instant"]
    s2 --> s3["Perform the inspection"]
    s3 --> s4["Open the store"]
    s4 --> s5["Perform the operation"]
    s5 --> s6["Release resources, deliver the result"]
```

The order has two consequences. An environment that sets the `TZ` variable, an invalid configuration, an invalid input,
or unresolvable timezone rules end the invocation before the network or the store is touched. The inspection completes
before the store is opened, so a sample never holds the store open while it waits on the operating system.

When several failures of the first stage apply, the invocation reports the first of these:

1. a command line that is not valid, or that names no valid date, quarter, range, or attendance status;
2. an environment that sets the `TZ` variable;
3. a rejected backup destination path, supplied with the invocation;
4. a rejected configuration document path, supplied with the invocation;
5. a configuration document that cannot be located or read, or that is invalid.

What the caller supplied with the invocation is therefore reported before what the document says, whichever component
rejects it. A failure that rejects a supplied path states which of the two paths it is.

### 10.3 Interruption

Rollcall installs no handler for termination requests; external termination therefore causes an interruption. After an
interruption, the store remains consistent, because the database engine recovers any incomplete change on its next use.
An interrupted sample has stored either its whole observation or none of it. An interrupted backup may leave an empty,
partial, or complete file at its destination, possibly with the temporary file named after it; none of these is
confirmed as a backup artifact, Rollcall does not remove them later, and only a reported success confirms a backup
artifact. The backup sequence number of an interrupted backup is consumed if its reservation was confirmed, and may be
consumed even if confirmation was never received.

---

## 11. Configuration

### 11.1 Contents

The caller may identify the configuration document when it starts an invocation. When it does not, the document is
the file `rollcall.toml` in the directory that holds the running Rollcall executable. If the document does not exist,
whether the caller identified it or not, the invocation fails and reports the path it checked; Rollcall looks in no
other place. In particular, no environment variable names the document: a terminal and a scheduling facility can start
Rollcall with different environments, and would then read different configurations without a sign of it. When Rollcall is
started through a link to its executable, the default document is the one beside the link (assumption A-9).

The document is TOML. The configuration has three parts.

| Part                   | Setting                 | Key                            | Constraint                            | Default                               |
|------------------------|-------------------------|--------------------------------|---------------------------------------|---------------------------------------|
| **Reporting policy**   | Quarterly quota         | `reporting.quarterly_quota`    | An integer from 0 through 92          | None; required                        |
|                        | Daily threshold         | `reporting.daily_threshold`    | An integer from 1 through 4,294,967,295 | None; required                      |
| **Detection settings** | Pattern list            | `detection.patterns`           | At least one office pattern, all of them valid | None; required               |
|                        | Admitted suffix sources | `detection.admitted_sources`   | At least one of `primary` and `search`, in exactly that letter case; repeats count once | Primary and search (provisional, Q-1) |
|                        | Adapter exclusions      | `detection.adapter_exclusions` | Any number; each a nonempty `name` or `description` | None                    |
| **Location settings**  | Store directory         | `locations.store_directory`    | A directory                           | None; required                        |
|                        | Backup directory        | `locations.backup_directory`   | A directory                           | None; required                        |

```toml
[reporting]
quarterly_quota = 13
daily_threshold = 2

[detection]
patterns = ["corp.example", "*.corp.example"]
admitted_sources = ["primary", "search"]
adapter_exclusions = [{ name = "VPN" }, { description = "Example Tunnel Adapter" }]

[locations]
store_directory = 'data'
backup_directory = '~\backup'
```

A backup invocation may supply its own destination directory, which applies to that invocation only.

### 11.2 Rules

1. **Validated before use.** Every setting is validated before the invocation touches the clock, the network, or the
   store, including settings that the requested operation does not use. A validation failure reports every violation in
   the document, not only the first. A document that is not valid TOML is one failure.
2. **Fixed per invocation.** The configuration is read once per invocation and does not change during it.
3. **Unrecognized settings are rejected** (provisional, Q-4). A setting that Rollcall does not define causes a
   validation failure, so that a misspelled setting cannot silently leave its intended value at a default.
4. **Directories resolve once.** A directory setting, and a path supplied with the invocation, may begin with a
   reference to the user's profile directory. A relative directory in the configuration document resolves against the
   directory that holds the document; a relative path supplied with the invocation, whether a configuration document or
   a backup destination, resolves against the working directory in which the invocation started. Each invocation
   resolves its directories once and never falls back to a different location if access fails. The following rules
   apply to directory settings and to the configuration document and backup destination supplied with the invocation:
   - The reference to the profile directory is `~` or `%USERPROFILE%`, in any letter case, at the start of the text and
     followed by `\` or `/` and a relative path. A reference with no separator and path after it, such as `~` or
     `~user`, is rejected, and so is any reference when no absolute profile directory is known.
   - No other variable is expanded. A text with two or more `%` in one segment, once a reference at the start is
     removed, is rejected, and the failure names the two recognized references. A single `%` is accepted, so `100%` is
     an ordinary name.
   - `/` and `\` separate segments alike, except in a path that begins with `\\?\`. After the drive or share, repeated
     separators count as one and trailing separators are ignored.
   - An empty text, a root-relative path (`\dir`), a drive-relative path (`C:dir`), and a device path (beginning with
     `\\.\`) are rejected. So is any other text that begins as an absolute path but names neither a drive nor a share,
     such as `\\server` or `\\?\Volume{…}\`, and a path that begins with `\\?\` and contains `/`.
   - A text with a segment that is exactly `.` or `..` is rejected wherever it appears, including after a profile
     reference. A name that merely contains dots, such as `.data` or `data.v2`, is not a dot segment. If
     dot segments were accepted, one text could name two directories, depending on whether the path begins with `\\?\`
     (assumption A-10).
   - No other name is checked. Whether the operating system accepts a name is reported when the path is used. A
     name that ends in a dot or a space is therefore accepted, although `data.` and `data` can name one directory
     (assumption A-10). The store or the backup is then placed in the directory that Windows opens, and nothing is lost.
   - A network path (`\\server\share`, including its `\\?\UNC\` form) is accepted for a backup directory. It is rejected
     for the store directory, also when the setting becomes one by resolving against a network directory.
   - A configuration document supplied with the invocation must name a file. A text that names only a drive or share
     root, such as `C:\` or `\\server\share`, or that ends in a separator is rejected.
   - The working directory, the profile directory, and the directory that holds the executable serve as bases only
     when each is valid Unicode and an absolute path on a drive or share with no `.` or `..` segment. Two or more `%` in
     one segment of such a directory are ordinary characters. An invocation that needs the working directory or the
     executable's directory fails when it is not; a profile directory that is not counts as unknown.
5. **Effect of change.** A change to the reporting policy applies to every result produced afterward, including results
   for past dates. A change to the detection settings applies only to samples taken afterward ([Section 6.3](#63-fixed-verdicts)).

---

## 12. Logical Architecture

### 12.1 Components

Rollcall consists of nine components. Three of them are pure: Detection, Attendance, and Path resolution.

| Component               | Hidden decision                                                   | Responsibility                                                                                                                                                                                                                                                                                                                                                                              | Restriction                                                                                                                                                                                                                                        |
|-------------------------|-------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Timekeeping**         | How an instant acquires an offset and a local date.               | The captured instant, its offset, and its timezone name; the determination of the local date; and the refusal of timezone rules that cannot be resolved, of a local date outside the range of [Section 8](#8-time-model), and of an environment that sets the `TZ` variable.                                                                                                                                 | The only component that reads the host clock.                                                                                                                                                                                                      |
| **Network inspection**  | How the host reports its network configuration.                   | The reader for Windows 11, and the translation from its report to a snapshot or an inspection failure.                                                                                                                                                                                                                                                                                      | The only part of Rollcall that contains operating-system-specific network code, and the only part whose own code may use low-level operating-system interfaces that bypass the memory-safety checks of the implementation language ([Section 12.4](#124-technology-choices)). |
| **Detection**           | What counts as evidence of the office.                            | The validity of office patterns and of the admission policy; the matching rules and their versions; classification; the verdict and its provenance; the account that the diagnose operation gives of each adapter and suffix candidate; and the content of an observation.                                                                                                                  | Pure.                                                                                                                                                                                                                                              |
| **Attendance**          | How observations and declarations determine the status of a date. | The validity of the reporting policy; the content of a declaration; office and total counts; daily qualification; effective attendance; the assessment of a quarter and of a range of dates; and timestamp regressions.                                                                                                                                                                     | Pure. Its declarations refer to no observation and to no verdict.                                                                                                                                                                                  |
| **Path resolution**     | What a written path means.                                        | The accepted forms of a path; the directory against which each path resolves; and the refusal of a network path as the store directory.                                                                                                                                                                                                                                                     | Pure.                                                                                                                                                                                                                                              |
| **Configuration rules** | How the user writes settings down.                                | Locating and reading the configuration document; the settings that it may contain and their defaults; and the report of a missing document and of every violation in the document.                                                                                                                                                                                                          | The only component that reads the configuration document.                                                                                                                                                                                          |
| **Persistence**         | How records are kept and copied.                                  | The store and backups: creation, identity and structure validation, the switch into live mode, atomic changes, consistent reads, the assignment of observation numbers, durable reservation, the numbering and naming of backup artifacts, exclusive creation, copying, the integrity check, and removal after a failed copy.                                                               | The only component that uses the database engine.                                                                                                                                                                                                  |
| **Orchestration**       | Which work each operation requires, and in what order.            | The order of the stages of [Section 10.2](#102-order-of-work), including when Timekeeping applies each of its refusals; the choice of the resources that each operation accesses ([Section 5.5](#55-resource-access-by-operation)); the quarter or the backup destination of a request that names none; the choice of the failure to report when more than one occurs; and the gathering of each result from the components that determine its parts. | Contains no attendance or detection rule.                                                                                                                                                                                                          |
| **Command interface**   | How a caller states a request and receives its outcome.           | The command-line syntax; the rejection of an input that names no valid date, quarter, range, or attendance status; and the presentation of results and failures.                                                                                                                                                                                                                            | Contains no attendance or detection rule.                                                                                                                                                                                                          |

The composition root is the one part of Rollcall that belongs to no component. It determines whether the environment
sets the `TZ` variable, and it reads the working directory of the invocation, the user's profile directory, and the
directory of the running executable.

### 12.2 Dependencies

A component depends on another when it requests the other's work or applies the other's rules. The use of a term defined
in [Section 2](#2-terminology) is not a dependency, and neither is the receipt of a value that another component produced.

```mermaid
flowchart TD
    command["Command interface"]
    orchestration["Orchestration"]
    config["Configuration rules"]
    persistence["Persistence"]
    paths["Path resolution"]
    detection["Detection"]
    attendance["Attendance"]
    time["Timekeeping"]
    network["Network inspection"]
    command --> orchestration
    orchestration --> config
    orchestration --> persistence
    orchestration --> paths
    orchestration --> detection
    orchestration --> attendance
    orchestration --> time
    orchestration --> network
    config --> paths
    config --> detection
    config --> attendance
    persistence --> detection
    persistence --> attendance
    persistence --> time
```

Each arrow points from a component to a component it depends on.

Timekeeping, Network inspection, Detection, Attendance, and Path resolution depend on no other component. Configuration
rules depend on Detection, Attendance, and Path resolution, each of which judges the settings whose meaning it owns.
Persistence depends on Detection, Attendance, and Timekeeping, whose rules it applies when it validates a stored value.
Orchestration depends on every component except the Command interface, and only the Command interface depends on
Orchestration. Neither Persistence nor Network inspection depends on the other.

### 12.3 Rationale

Each component hides a design decision that is difficult or likely to change, so that a change to the decision changes
one component. The items below give the reasons for the boundaries and the restrictions of [Section 12.1](#121-components) that do not
follow from the hidden decision alone.

1. Detection and Attendance are pure and contain no operating-system-specific code, so every rule that reaches a verdict
   or an attendance status can be tested on any development computer without a network or a database. Path resolution is
   also pure, but it accepts only Windows paths: a test that resolves a real directory of the computer it runs on passes
   only on Windows.
2. The translation from the operating system's report to suffix candidates does not need to run on Windows 11, so it can
   be tested on any development computer; only the reader that calls the operating system requires Windows 11.
3. Confining the database engine to Persistence keeps its internal mechanisms, including any concurrent work within the
   database library, invisible to the rest of the system. Backups belong to the same component because the reservation,
   the copy, and the integrity check of [Section 9.4](#94-backup-guarantees) all rely on the engine.
4. Confining low-level operating-system interfaces to Network inspection keeps the code written for the other eight
   components free of operations that bypass memory-safety checks.
5. Within an invocation, work is sequential. Persistence completes each request before returning, so no other component
   runs or waits on concurrent work. The composition root supplies the sources from which Timekeeping and Network
   inspection read the host, so every operation can be exercised with controlled time and controlled network readings.
6. Path resolution is separate from Configuration rules because the rules of [Section 11.2](#112-rules) for paths apply equally to a
   path that the caller supplies with an invocation.
7. Timekeeping judges whether the timezone rules can be trusted, because it alone determines an offset from them.
   Orchestration decides when that judgment is made, because only Orchestration knows what must not happen before it.

### 12.4 Technology choices

Rollcall is implemented in Rust and keeps its records with the embedded SQLite database engine. Rust provides memory
safety by default and produces a single executable that requires no runtime installation. SQLite provides atomic
transactions, consistent reads alongside a concurrent writer, and the ability to write a consistent copy of a live store
into a new file while other invocations continue to use it. It requires no server and keeps one database file and the
companion files it manages. Rollcall carries its own copy of the engine rather than using the one supplied with the
operating system, so that Rollcall's build fixes the engine version and the engine behavior recorded in [Section
13.3](#133-storage-facts) holds for the copy that runs. The selection of libraries is deferred to detailed design.

---

## 13. Platform Support

### 13.1 Network sources and their translation

Inspection reads two facilities of Windows 11: the adapter enumeration, which reports every adapter with its operational
status, displayed name, device description, connection-specific suffix, suffix list, and addresses; and the
per-interface settings of the operating system's DNS client, which report the search list configured for one adapter.

| Element of the snapshot   | Source on Windows 11                                                                                                                                                                                                                                                                                         | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
|---------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Active adapters, in order | The adapters of every address family that the adapter enumeration reports with operational status up, in the order it reports them. An enumeration that reports `ERROR_NO_DATA`, which Microsoft describes as no addresses found for the requested parameters, gives an empty snapshot.                      | Verified: 3 adapters on each Windows 11 host and 2 on the Windows Server host, all up, the loopback adapter among them; when every interface was requested, the enumeration also reported adapters that were not present, 20 and 12 adapters in all. That the order follows the route metric is assumed from operating-system documentation.                                                                                                                                                                                                                                              |
| Adapter name              | The adapter's displayed name.                                                                                                                                                                                                                                                                                | Verified: values such as `Ethernet 5` and `Loopback Pseudo-Interface 1`, equal to the names that the operating system's own adapter listing shows.                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Adapter description       | The adapter's device description.                                                                                                                                                                                                                                                                            | Verified: values such as `Microsoft Hyper-V Network Adapter #3`, to which the operating system had appended an instance number.                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Primary candidate         | The connection-specific suffix. An adapter without one has a primary candidate whose value is empty.                                                                                                                                                                                                         | Verified: both a suffix assigned by the network's address-assignment service and a suffix configured on the adapter were reported, with letter case and a trailing dot exactly as configured. On adapters without one, such as the loopback adapter, it was reported as empty text.                                                                                                                                                                                                                                                                                                       |
| Search candidates         | The names in the adapter's own search list from the DNS client, in configured order, followed by the adapter enumeration's suffix list (assumption A-2). The search list is one text whose names are separated by spaces, commas, or both; an empty text before, between, or after separators is not a name. | Verified for the first: a configured list of three domains was reported in order, as one text separated by spaces, with letter case, trailing dots, and a repeated value exactly as configured. Lists written with commas, with a comma and a space, with two spaces in a row, with a leading or a trailing space, and as empty text were each reported exactly as written, and a list that was never configured was reported as absent. Microsoft's documentation of the setting names both the comma and the space as separators. The second was empty in every configuration observed. |
| IPv4 addresses            | The adapter's unicast IPv4 addresses.                                                                                                                                                                                                                                                                        | Verified: equal to the addresses that the operating system's own configuration listing shows.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |

The host's global search list is not read: it belongs to no adapter, and [Section 17](#17-alternatives-considered) records why it is not attached to
every adapter. The result is an ordered list of active adapters, each with an ordered list of suffix candidates. All
classification takes place in Detection.

Every observation in this section, and in [Section 13.3](#133-storage-facts) where stated, was made in runs of one probe
program on hosted continuous-integration virtual machines, in each of which one adapter was connected to a network that
assigned its address and connection-specific suffix through the network's address-assignment service. Two runs were made
on 2026-11-23 (UTC). A third, on 2026-12-31 (UTC), wrote and read back the search lists that the table describes as
written. The hosts were Windows 11 Enterprise 10.0.26200 on ARM64, running the probe built for ARM64 and, under
emulation, built for x64; and, as a stand-in for x64 Windows 11 (assumption A-4), Windows Server 2025 Datacenter
10.0.26100 on x64. The first two runs used the images `win11-vs2026-arm64`, version 20261115.219.1, and `win25-vs2026`,
version 20261116.315.1; the third used `windows-11-vs2026-arm64`, version 20261213.244.1, and `windows-2025-vs2026`,
version 20261213.340.1. The three configurations agreed in every run on every value except assigned suffixes, addresses,
and adapter numbering.

### 13.2 Assumptions

| ID  | Assumption                                                                                                                                                                                                                               | Consequence if false                                                                                                         |
|-----|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|
| A-1 | An office network assigns its domain to a Windows 11 host as the connection-specific suffix of the connected adapter or as one of that adapter's search candidates ([Section 13.1](#131-network-sources-and-their-translation)).                                                       | The office network leaves no candidate that the admission policy can admit, and detection by DNS suffix cannot recognize it. |
| A-2 | The adapter enumeration's suffix list holds search domains associated with the adapter, such as a list delivered by the network's address-assignment service.                                                                            | The translation drops the list or assigns it another source; search domains delivered that way may be absent from snapshots. |
| A-3 | Virtual private network software can install the office domain on its tunnel adapter, as its connection-specific suffix or as one of its search candidates.                                                                              | The admission-policy discussion of [Section 6.2](#62-classification-and-admission) overstates the risk it addresses.                                             |
| A-4 | On x64 processors, Windows 11 reports the values described in [Section 13.1](#131-network-sources-and-their-translation) as they were observed for x64 code under emulation on ARM64 Windows 11 and natively on x64 Windows Server 2025.                                               | The translation for x64 hosts changes; no other component changes.                                                           |
| A-5 | The user's profile directory is given by the user-profile setting in every session that starts Rollcall, including sessions started by the scheduling facility. It was observed only in the session of a continuous-integration service. | Only the source of the profile directory changes, in the composition root; the resolution rule is unchanged.                |
| A-6 | On Windows 11, a flush reaches the storage device.                                                                                                                                                                                       | The durability of [Section 9.3](#93-durability), including the durable reservation of backup sequence numbers, does not hold.                  |
| A-7 | Exclusive creation of a file at a path that does not exist is honored on every file system that holds a backup destination. It was observed only on local NTFS volumes ([Section 13.3](#133-storage-facts)).                                                   | Backup step 2 cannot guarantee that an existing file is never overwritten.                                                   |
| A-8 | Windows 11 provides a facility that can start a program at intervals chosen by the user.                                                                                                                                                 | The user needs a separately installed scheduler.                                                                             |
| A-9 | The operating system reports the location of the running executable as the path of the link through which it was started. Verified for a hard link on 2026-12-11, on Windows 11 Home 10.0.26300 with rustc 1.100.0. Not tested for a symbolic link. | Rollcall looks for the default configuration document beside the executable that the link refers to.                         |
| A-10 | In a path that does not begin with `\\?\`, Windows resolves `.` and `..` in the text of the path and removes a dot or a space at the end of a name. In a path that begins with `\\?\`, it does neither.                                  | The reason for rejecting dot segments in [Section 11.2](#112-rules) does not hold, and `data.` and `data` name two directories. |

### 13.3 Storage facts

| Fact                                                                                                                                                                                                                                                                                                                                                                              | Label                                   |
|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------|
| When the database engine opens a database file beside which it finds a leftover companion file, it applies that companion file before any check that Rollcall performs through the engine.                                                                                                                                                                                        | Verified (engine source)                |
| The switch into live mode requires exclusive access. It fails at once, without waiting, when another connection is writing to the store; it waits for up to the bounded waiting time while another connection is reading the store, and fails if that reading continues past it; and a connection that has the store open but is neither reading nor writing does not prevent it. | Verified (engine source and experiment) |
| A backup artifact produced by the copy procedure of [Section 9.4](#94-backup-guarantees) opened on its own, in standalone mode, and included changes still held in the live store's companion files.                                                                                                                                                                                                       | Verified                                |
| On local NTFS volumes of the hosts described in [Section 13.1](#131-network-sources-and-their-translation), creating a file exclusively at a path that already held a file or a directory failed, and the existing file's content was unchanged.                                                                                                                                                                                | Verified                                |
| On the same volumes, in 1,000 trials per volume of four concurrent exclusive creations at one new path, exactly one creation succeeded in every trial.                                                                                                                                                                                                                            | Measured                                |

The experiment for the second fact was made on 2026-12-11 with SQLite 3.55.0 on a Windows 11 Home 10.0.26300 host, on a
local NTFS volume. With a waiting time of 5,000 ms, the switch failed after 5,491 ms beside a connection that was reading
the store, failed after 1 ms beside a connection that was writing to it, and succeeded beside an open connection that was
doing neither.

---

## 14. Failure Handling Principles

1. **No effect before validation.** An environment that sets the `TZ` variable, an invalid configuration, invalid
   operation input, or unresolvable timezone rules end the invocation before any record is written.
2. **No partial results.** A failed operation returns a failure, never a partial result presented as success.
3. **Inspection failure is evidence.** In the sample operation, an inspection failure becomes a stored observation
   before it is reported ([Section 6.5](#65-inspection-failure)).
4. **Refusal over repair.** An invalid stored value, an incompatible store, or an unusable location is reported, never
   repaired, replaced, or bypassed.
5. **Defects interrupt.** A program defect ends the invocation as an interruption; it is never reported as an ordinary
   failure of the requested operation.
6. **Failures are specific.** A reported failure identifies what failed and the resource involved.

The classification of failures into categories, and their presentation to callers, is deferred to detailed design.

---

## 15. Security and Privacy

### 15.1 Access

Rollcall runs with the user's ordinary access rights and requires no elevated privileges. It opens no connection to
another host. Its records reside only in the store and in the backup destinations that the user selects.

### 15.2 Retained data

Each observation that contains a snapshot retains the adapter name, adapter description, suffix candidates, and IPv4
addresses of every active adapter at the moment of the sample, whether or not the adapter was relevant to the verdict.
Over time this record forms a detailed history of the networks to which the host was connected, including home, travel,
and public networks, from which the user's locations can be inferred. Because observations are append-only, no operation
removes this history, and every backup artifact contains it in full.

### 15.3 Volume

At an assumed cadence of one sample every 5 minutes on a host that runs continuously, a store receives 105,120
observations in a 365-day year. The size of one observation's content is estimated at 74 to 4,666 bytes, on the
following basis:

- per adapter, an adapter name and an adapter description of 8 to 64 bytes each, 1 to 5 suffix candidates of 8 to 64
  bytes plus 1 byte for the source, and 1 to 3 IPv4 addresses of 4 bytes each, giving 29 to 465 bytes;
- 2 to 10 active adapters, giving 58 to 4,650 bytes;
- 16 bytes for the captured instant and offset.

The estimate excludes the database engine's per-record overhead and the space taken by detection profiles, whose storage
is deferred to detailed design. On that basis the content of the store grows by 7.8 to 490.5 MB (decimal) per year. Both
figures are estimates; neither has been measured.

---

## 16. Risks

| ID   | Risk                                                                                                                                                                                                                  | Basis                                                                                                                      | Consequence                                                                                                                                                         | Mitigation                                                                                                                                                                                                                                    |
|------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| R-1  | An admission policy that is too broad produces office-detected verdicts for connections made from elsewhere, such as through a virtual private network. The proposed default admits such a connection's domain ([Section 6.2](#62-classification-and-admission)). | Assumption A-3.                                                                                                            | Because verdicts are fixed, the affected observations keep an office-detected verdict permanently.                                                                  | Adapter exclusions, which match a whole adapter name or description, so an instance number that the operating system appends or changes ([Section 13.1](#131-network-sources-and-their-translation)) can defeat one; manual overrides for affected dates; retained evidence to identify them. |
| R-2  | An admission policy that is too narrow produces office-not-detected verdicts for office connections.                                                                                                                  | The primary and search sources are distinct ([Section 2.4](#24-network-evidence)), and an office network need not assign its domain in both roles. | Office-detected verdicts are under-counted permanently, so affected dates may fail to qualify.                                                                      | The proposed default admits both sources; manual overrides.                                                                                                                                                                                   |
| R-3  | Retained evidence forms a location history that no operation removes.                                                                                                                                                 | [Section 15.2](#152-retained-data).                                                                                                              | Disclosure of the store or of a backup artifact exposes the user's movements.                                                                                       | Local storage only; the user chooses backup destinations; retention controls are open (Q-3).                                                                                                                                                  |
| R-4  | A change to the matching rules made without a new version makes the audit record misleading.                                                                                                                          | [Section 6.4](#64-evidence-retained-for-audit) relies on the recorded version identifying the rules that produced each verdict.                               | An audit attributes a verdict to the wrong rules.                                                                                                                   | Every revision of the matching rules receives a distinct version, and every version in the record remains implemented.                                                                                                                        |
| R-5  | The first invocation to open a restored store fails at once if another invocation is writing to the store, and fails after the bounded waiting time if another invocation reads it for longer than that time, because the switch into live mode requires exclusive access. This applies to reports as well. | Database engine source and experiment ([Section 13.3](#133-storage-facts)). | A report or sample fails after a restore.                                                                                                                           | [Section 9.5](#95-restoring-a-backup) requires that restores take place while no invocation runs; a later invocation succeeds.                                                                                                                                          |
| R-6  | Ordinary changes can be lost on power loss or operating-system crash.                                                                                                                                                 | [Section 9.3](#93-durability).                                                                                             | Recent observations, manual overrides, or holidays may be absent, and recently removed ones may reappear.                                                           | Accepted: the strongest durability is reserved for backup sequence numbers, where reuse would be harmful.                                                                                                                                     |
| R-7  | Restoring a backup returns the backup sequence to an earlier number.                                                                                                                                                  | [Section 9.5](#95-restoring-a-backup).                                                                                                               | Backup sequence numbers issued after the restored artifact was taken can be issued again; artifact names remain distinct because they include the captured instant. | Documented restore procedure; a restore operation is open (Q-5).                                                                                                                                                                              |
| R-8  | A later release that changes the structure of the store cannot open stores created by earlier releases, because Rollcall does not migrate stores (N-6).                                                               | [Section 9.2](#92-record-guarantees) item 5.                                                                                                        | Upgrading Rollcall can make an existing store unusable.                                                                                                             | The identity check reports the incompatibility without modifying the store; an explicit, user-invoked migration is open (Q-6).                                                                                                                |
| R-9  | A scheduling facility that stops starting the sample operation produces no observations and no warning.                                                                                                               | Rollcall owns no schedule (N-1).                                                                                           | Affected dates other than weekday holidays are remote unless overridden.                                                                                            | Daily history shows dates with no observations; the user verifies the schedule.                                                                                                                                                               |
| R-10 | A relative path supplied with an invocation, such as a configuration document or a backup destination, resolves against the working directory of the invocation, which a scheduling facility may set differently from a terminal. | [Section 11.2](#112-rules) rule 4.                                                                                                       | Scheduled and interactive invocations read different configurations or write backups to different places.                                                       | Relative directories inside the configuration document resolve against the document's directory, and the default document is found beside the executable, so an invocation that supplies no relative path is unaffected. Recommend absolute paths on the command line. |

---

## 17. Alternatives Considered

| Alternative                                                                                                                               | Reason not chosen                                                                                                                                                                                                                                                                                                                                                                 |
|-------------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Derive verdicts when results are produced**, from the retained evidence and the current detection profile.                              | This would let a policy correction reclassify history, but results for past periods would change whenever the detection settings change, and every report would repeat the classification of every observation in its range. Fixed verdicts make past results stable, and the retained evidence still identifies affected observations for correction.                            |
| **Reduce each adapter to one DNS suffix** inside the reader.                                                                              | The selection rule would live in the reader instead of in classification, and the values not selected would be lost before they could be recorded.                                                                                                                                                                                                                                |
| **Other detection signals**: the name of the wireless network, the identity of the network gateway, or the range of the host's addresses. | A DNS suffix is present on both wired and wireless connections and is assigned by the office network's administrators. A wireless network name is absent on wired connections; a gateway identity requires reading address-resolution data; private address ranges are reused by home networks. Resolved names and address ranges remain reserved for future consideration (N-5). |
| **A resident background service** that samples on a timer.                                                                                | It duplicates the host's scheduling facility and adds a long-running process with its own lifecycle and failure modes.                                                                                                                                                                                                                                                            |
| **A separate database server.**                                                                                                           | One user on one host needs no server; an embedded engine provides the required transactions and consistency.                                                                                                                                                                                                                                                                      |
| **Store daily assessments** alongside the evidence.                                                                                       | A change to the daily threshold, a manual override, or a holiday would require recomputing stored assessments, which could then disagree with their inputs.                                                                                                                                                                                                                       |
| **Back up by copying the database file directly.**                                                                                        | A direct copy can miss committed changes held in the companion files and can capture an inconsistent state.                                                                                                                                                                                                                                                                       |
| **Treat the host's global search list as search candidates of every adapter.**                                                            | The global list is configured for the host rather than learned from the connected network, so it is present at every location; counting it would produce office-detected verdicts wherever the host connects.                                                                                                                                                                     |

---

## 18. Open Questions

| ID  | Question                                                                                                                                                                                                            | Proposed answer                                                                                    |
|-----|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------|
| Q-1 | Which suffix sources should the default admission policy admit?                                                                                                                                                     | Both the primary and the search source ([Section 6.2](#62-classification-and-admission)), with the limitation recorded in R-1.         |
| Q-2 | Should Rollcall provide an operation that reports which past observations an alternative detection profile would classify differently?                                                                              | Not in the first release; the retained evidence makes it possible later.                           |
| Q-3 | Should the user be able to limit or purge retained network evidence?                                                                                                                                                | Unresolved. Any such control conflicts with the append-only guarantee and requires its own design. |
| Q-4 | Should unrecognized configuration settings be rejected?                                                                                                                                                             | Yes ([Section 11.2](#112-rules) rule 3), pending confirmation.                                                   |
| Q-5 | Should Rollcall provide a restore operation that refuses to run while the store is in use, removes the replaced store's companion files, and carries the backup sequence forward so that no number is issued twice? | Yes, in a later release.                                                                           |
| Q-6 | Should a later release offer an explicit, user-invoked migration of a store to a new structure?                                                                                                                     | Unresolved; N-6 excludes only silent migration.                                                    |

---

## 19. Deferred to Detailed Design

This proposal does not settle the following matters. Each has one owner:

| Matter                                                                                  | Owner                                                               |
|-----------------------------------------------------------------------------------------|---------------------------------------------------------------------|
| The representation of records in the store, and the store's structure                   | [Persistence](components/persistence.md); `crates/rollcall-persistence/src/schema.rs`            |
| The bounded waiting time for store access                                               | [Persistence](components/persistence.md#waiting-for-the-store)                                                         |
| The internal structure of each component and the interfaces between them                | The code                                                            |
| The command-line syntax and the defaults of operation inputs                            | `crates/rollcall/src/cli.rs`                                        |
| The classification of failures                                                          | `StoreError`, `BackupError`, and `InvocationError` in the code      |
| The presentation of failures, the format of results, and the exit statuses              | Undecided                                                           |
| The delivery plan                                                                       | Kept outside the repository                                         |
| The selection of libraries, and the form of distribution                                | [`decisions/`](decisions/)                                                        |
| The testing strategy                                                                    | [Testing](testing.md)                                                             |
