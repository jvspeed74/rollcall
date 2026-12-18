# Architecture

This document records the method and the principles that shape Rollcall's component structure, and the alternatives that were rejected. Apply them when you add a component, move a type between crates, or add a dependency. The [technical proposal](technical-proposal.md#12-logical-architecture) owns the components, their restrictions, and their dependencies, and states why each restriction exists; this document owns the method and the principles that divide Rollcall into those components.

---

## Intent

* **Core is a kernel:** `rollcall-core` holds only the civil-time vocabulary that every other crate shares, which is `time` and the civil `calendar` module. It holds no domain rule beyond the validity of its own values.
* **One crate per bounded context:** Detection, Declarations, Attendance, Configuration rules, Backup rules, and Report assembly each own a crate, as do Persistence, Network inspection, and the Invocation shell. The [proposal](technical-proposal.md#121-components) defines each one.
* **The system reads as a data pipeline:** facts enter from two sources, are joined and evaluated, and are assembled into results. The [system diagram](system-diagram.md) draws each component's main types and each operation's flow in full.

```mermaid
flowchart LR
    host(["Host network"]) --> inspection["Network inspection"]
    inspection -->|" Inspection "| detection["Detection"]
    user(["User commands"]) --> declarations["Declarations"]
    detection -->|" Observation "| attendance["Attendance"]
    declarations -->|" ManualOverride, holidays "| attendance
    attendance -->|" AttendanceStatus "| report["Report assembly"]
    report --> shell["Invocation shell"]
```

> **The pipeline is a reading, not the dependency graph.** Data flows from inspection into detection, but `rollcall-inspection` depends on `rollcall-detection`, not the reverse, and `NewObservation::new` in detection calls `classify` itself. Draw both pictures and keep them apart; `NORMAL_EDGES` in `crates/rollcall/tests/architecture.rs` is the dependency graph.

---

## Principles

Each principle states its rule, the test that applies it, and the place in this codebase that grounds it.

1. **The kernel holds shared vocabulary only.**
   * *Test:* at least two contexts use the item, and it encodes no rule beyond its own validity.
   * *Grounding:* `CalendarDate`, `DateRange`, and `Quarter` pass. Backup numbering fails: it has rules of its own (successor, exhaustion, file naming), so it lives in `rollcall-backup`. `AttendanceStatus` fails: it is attendance's conclusion, not shared vocabulary.
2. **A bounded context is a crate.**
   * *Test:* the concepts share one vocabulary and change for one reason.
   * *Grounding:* `rollcall-detection` holds the snapshot, the profile, the matching rules, classification, and the observation record. They change together when the meaning of "office detected" changes.
3. **Platform and I/O code depend on the domain, never the reverse.**
   * *Test:* no crate other than the shell depends on a crate that uses `unsafe` or the database engine.
   * *Grounding:* the `Snapshot` types live in `rollcall-detection`, and `rollcall-inspection` depends on them to fill them. Nothing depends on `rollcall-inspection` except the shell.
4. **The context that gives a type its meaning owns it, not the code that produces it.**
   * *Test:* list the type's producers and consumers, and whether it is persisted. A type with more than one producer, or one that is stored, belongs to the context that interprets it.
   * *Grounding:* `Snapshot` has two producers, inspection's `translate` and persistence's `decode_snapshot`. Its lifetime follows the append-only store, not the Windows reader, so detection owns it.
5. **Each source context names its own facts; only the joining context interprets them.**
   * *Test:* no source crate's type is also the joining crate's output.
   * *Grounding:* detection reports an `OfficeDetectionVerdict` and declarations report a `DeclaredStatus`. Attendance alone turns them into an `AttendanceStatus`. `DeclaredStatus` and `AttendanceStatus` have the same two variants; that duplication is the accepted cost of the separation.
6. **One name, one meaning. Rename before you split.**
   * *Test:* search the proposal and the code for every sense in which a name is used.
   * *Grounding:* "calendar" means the civil calendar, as in `CalendarDate`, calendar year, and calendar quarter. Overrides and holidays are **declarations**, after the proposal's own verb: the user *declares* a holiday. `persistence::declarations` and `ops::declarations` carry the same name.
7. **Split by the consequence of failure, not by topic.**
   * *Test:* ask whether the code can damage the store, and whether it can run without input or output.
   * *Grounding:* backup is three things in three crates. The procedure that can damage the store (`BackupSteps`, `backup_with`, `Store::backup`) lives in `rollcall-persistence`. The pure numbering and naming rules live in `rollcall-backup`, testable on any computer. `BackupReport` lives in `rollcall-report`.
8. **Break a cycle by moving the shared value down or the composer up, never by weakening a guarantee.**
   * *Test:* every guarantee that held before the change still holds after it.
   * *Grounding:* the reporting-policy values (`DailyThreshold`, `QuarterlyQuota`, `ReportingPolicy`) live in `rollcall-attendance` because qualification uses them. `rollcall-config` sits above detection and attendance, because `Configuration` holds a `DetectionProfile` and a `ReportingPolicy`. Both moves keep the guarantee that the configuration reports every violation at once.
9. **Enforce every boundary with the build.**
   * *Test:* each boundary has a mechanism that fails the build when it is crossed.
   * *Grounding:*
     * A missing edge is the strongest ban: among the pure crates, only `rollcall-core` has a normal dependency on `jiff`, and only `rollcall-config` depends on `toml`.
     * Each of the seven pure crates (core, detection, declarations, attendance, config, backup, report) has a `clippy.toml` that bans clock, environment, and file access.
     * The workspace lint `unsafe_code = "forbid"` covers every crate except `rollcall-inspection`, which keeps its own lint table.
     * `workspace_dependency_graph_matches_spec` in `crates/rollcall/tests/architecture.rs` fails on any edge missing from `NORMAL_EDGES` or present without being listed.
10. **Justify a split by the guarantee it enforces.**
    * *Test:* name the guarantee the split makes structural.
    * *Grounding:* `rollcall-declarations` has no edge to `rollcall-detection`, so a declaration cannot name an observation. As a module inside attendance, which depends on detection, nothing would stop it. Commit history is not the measure while most function bodies are `todo!()` scaffolding: as read on 2026-12-17, detection files appeared in 3 of the 98 most recent commits.
11. **Leave room, but do not build ahead.**
    * *Test:* a small crate is acceptable when its boundary is enforced and the condition that grows it is written down.
    * *Grounding:* `rollcall-backup` holds 40 lines and `rollcall-declarations` 165 (measured with `wc -l` on 2026-12-17). The `FIXME` above `HolidayStatus` records the missing holiday type.

---

## Method

Follow these steps to change the component structure.

1. **Map the imports.** Run `rg -n 'use crate::' crates/<crate>/src` and draw the module graph. Mark every cycle.
2. **Separate meanings.** For each name that covers more than one concept, decide each concept's name before moving anything (principle 6).
3. **Profile each type.** List its producers, its consumers, whether it is persisted, and whether it is platform-specific (principles 3 and 4).
4. **Place each type and resolve each cycle.** Move a shared value down or a composer up (principle 8). A placement that needs a cycle is wrong.
5. **Write the trade-offs.** State what the change gains and what it costs, and the condition under which to revisit it.
6. **Extract from the top of the graph down.** Move the crate that nothing depends on first, so every intermediate commit builds. Use one pull request per crate, and keep moves of code apart from changes to its API.
7. **Get an independent review.** Verify each finding against the code before acting on it.

> **Every crate change updates `crates/rollcall/tests/architecture.rs`.** `WORKSPACE_MEMBERS`, `NORMAL_EDGES`, the `valid_packages` fixture, and the expected list in `normal_edge_violations_reports_missing_edge` all change with the graph.

---

## Rejected Alternatives

| Alternative | Why it was rejected |
|-------------|---------------------|
| A single decision core holding every rule | One crate would mix `jiff`, `toml`, and every domain rule. Result assembly would import from every other module, and no boundary inside the crate would be enforced. |
| `Snapshot` in Network inspection, re-exported by Detection | Detection, Attendance, Configuration rules, Report assembly, and Persistence would all depend on the crate that uses `unsafe` and `windows-sys`. It also gives the type to one of its two producers (principle 4). |
| A separate crate for the snapshot types | It splits detection's input from the rules that interpret it and enforces no guarantee that owning it in detection does not. |
| Configuration inside core | `Configuration` holds a `DetectionProfile`, and the observation record needs core's time types, so core and detection would depend on each other. |
| Configuration holding raw detection settings | The shell would parse the profile afterwards, splitting validation in two and merging two lists of violations to report every violation at once. |
| The observation record in attendance | An observation is the record of one classification, and `NewObservation::new` runs `classify`. Attendance reads only `ObservationHeader`. |
| Backup rules in the kernel | Backup numbering and naming are rules, not shared vocabulary (principle 1), and restore checks will join them. |
| Report assembly in the shell | The shell contains no attendance or detection rule, and assembling a result applies those rules. |
| Report assembly split across the contexts | Report assembly is one layer over every context. Splitting it would scatter the result types across Detection, Declarations, Attendance, and Backup rules. |
| "Calendar" as the name of the declarations context | It collides with the civil meaning of `CalendarDate`, calendar year, and calendar quarter. |
| One calendar crate for civil arithmetic and declarations | It moves the conflation of two contexts into a new crate. |
| `AttendanceStatus` in declarations or in the kernel | In declarations, a source would own the joining context's output (principle 5). In the kernel, core would hold a domain conclusion (principle 1). |
| Declarations as a module of attendance | Attendance depends on detection, so a module could name observations. A crate with no edge to detection cannot (principle 10). |

---

## Accepted Costs and Revisit Triggers

**Accepted costs:**

* **Edges to maintain:** ten crates and 28 normal edges, each listed in `NORMAL_EDGES`.
* **Configuration copies:** seven `clippy.toml` files that clippy does not merge, so their ban lists can drift apart.
* **A spelled-twice concept:** `DeclaredStatus` and `AttendanceStatus` have the same variants.
* **A heavier store:** `rollcall-persistence` depends on `rollcall-config` only for `StoreDirectory` and `BackupDirectory`, which brings `toml` into its dependency graph.

**Revisit triggers:**

* **When the `clippy.toml` ban lists differ:** add a test in `crates/rollcall/tests/architecture.rs` that every pure crate bans at least core's `std` entries.
* **When persistence's dependency on `toml` matters:** move `StoreDirectory` and `BackupDirectory` into a crate below config.
* **When holidays gain a rule,** such as recurrence or import from another calendar: add the holiday type that the `FIXME` in `rollcall-declarations` describes.
* **When `rollcall-report` changes with every context change:** fold each result view into the context it projects, such as `DiagnoseReport` into detection.
* **When a second detection method arrives,** such as a wireless network name: it extends `Snapshot`, the codec, and the store's schema, under a new matching-rules version.
* **When the restore checks of [open question](technical-proposal.md#18-open-questions) Q-5 are built:** they belong in `rollcall-backup`.
* **When Network inspection reads a second platform:** rename `Win32ErrorCode` and `InspectionStep`, which carry Windows-specific names into Detection.
