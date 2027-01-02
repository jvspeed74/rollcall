# System Diagram

<!-- TODO: Say what the document is for: finding where a value comes from and which crate handles it. -->
<!-- TODO: The sections after "Crates and Components" are thin: two or three sentences and a diagram each. Consider one
     "Operations" section that explains the path of each operation through the crates, including its failures. -->

This document draws Rollcall's components, the crates that realize them, the data that passes between them, and each
operation's flow. It draws what other documents and the code state, and decides nothing. The [technical proposal](technical-proposal.md) owns the
components, their dependencies, and every observable behavior.

> **Data flow is not dependency.** In the component map, an arrow leads from the component that defines a term to one
> that uses it. In every other diagram, an arrow carries data or a call. The dependencies between components are in
> [Section 12.2](technical-proposal.md#122-dependencies) of the proposal, and those between crates are in `NORMAL_EDGES` in `crates/rollcall/tests/architecture.rs`.

---

## Component Map

<!-- TODO: Replace the arrow labels with plain words. Eight of the 14 arrows say "conformist", which the reader must look
     up in the table and which then says little. -->

Each node with a name in bold is a component, and lists the terms whose meaning it decides. Dates, date ranges, and
quarters are terms that every component shares. The label of an arrow names the kind of relationship, as the table under
the diagram defines it. Two arrows show control and not a term: the request that the Command interface passes on, and
the dotted arrow from Orchestration to the components whose work it orders.

```mermaid
graph TB
    WIN(["Windows network facilities<br/>outside Rollcall"])
    CMD["<b>Command interface</b><br/>request · presentation"]
    ORCH["<b>Orchestration</b><br/>stages · result of each operation"]

    subgraph Ordered["Components whose work is ordered"]
        TIME["<b>Timekeeping</b><br/>captured instant · offset<br/>timezone name · local date"]
        NET["<b>Network inspection</b><br/>the Windows adapter report"]
        DET["<b>Detection</b><br/>snapshot · inspection failure · office pattern<br/>detection profile · matching rules · verdict<br/>provenance · observation"]
        ATT["<b>Attendance</b><br/>reporting policy · manual override · holiday<br/>daily qualification · effective attendance<br/>timestamp regression"]
        PATHS["<b>Path resolution</b><br/>written path · store directory<br/>backup directory"]
        CONF["<b>Configuration rules</b><br/>configuration · violation"]
        PERS["<b>Persistence</b><br/>store · live mode<br/>backup sequence number · backup artifact"]
    end

    CMD -->|"request"| ORCH
    ORCH -.->|"orchestrates"| Ordered
    WIN -->|"anticorruption layer"| NET
    DET -->|"conformist<br/>snapshot · inspection failure"| NET
    TIME -->|"conformist<br/>instant · local date"| DET
    TIME -->|"conformist<br/>instant · local date"| ATT
    DET -->|"conformist<br/>observation · verdict"| ATT
    DET -->|"composed<br/>detection profile"| CONF
    ATT -->|"composed<br/>reporting policy"| CONF
    PATHS -->|"composed<br/>directories"| CONF
    TIME -->|"conformist"| PERS
    DET -->|"conformist"| PERS
    ATT -->|"conformist"| PERS
    PATHS -->|"conformist"| PERS
```

| Relationship             | Meaning in Rollcall                                                                                                     | Where                                                                                                                                  |
|--------------------------|-------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------|
| **Anticorruption layer** | One translation converts an outside model into Rollcall's terms, so no shape of the outside model crosses the boundary. | Network inspection turns the Windows adapter report into a snapshot                                                                    |
| **Conformist**           | A component uses the term of another as it is defined, and adds no translation.                                         | Network inspection fills Detection's snapshot. Attendance reads the verdicts of Detection. Persistence stores the values of the others |
| **Composed**             | A component builds the values of another from its own input, and validates them by the rules of the other.              | Configuration rules builds the detection profile, the reporting policy, and the directories                                            |
| **Orchestrates**         | A component calls others in order and decides no term of theirs.                                                        | Orchestration                                                                                                                          |

---

## Crates and Components

<!-- TODO: Name the types in the "Part" column where it is vague, such as "All but the account that the diagnose operation
     gives" and "the refusals of Timekeeping". -->

The crates and the components do not match one to one. The table lists the components that each crate realizes:

| Crate                   | Realizes                                                           | Part                                                                                                                                                                             |
|-------------------------|--------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `rollcall-core`         | Timekeeping                                                        | The instant, its offset and timezone name, and the rule for the local date. The crate also holds the calendar, whose terms every component shares                                |
| `rollcall-inspection`   | Network inspection                                                 | All of it                                                                                                                                                                        |
| `rollcall-detection`    | Detection                                                          | All but the account that the diagnose operation gives                                                                                                                            |
| `rollcall-declarations` | Attendance                                                         | The content of a declaration                                                                                                                                                     |
| `rollcall-attendance`   | Attendance                                                         | The reporting policy, qualification, effective attendance, and timestamp regressions                                                                                             |
| `rollcall-config`       | Configuration rules, Path resolution                               | All of Path resolution, and all of Configuration rules except reading the document                                                                                               |
| `rollcall-backup`       | Persistence                                                        | The numbering and naming of backup artifacts                                                                                                                                     |
| `rollcall-persistence`  | Persistence                                                        | The store, and the steps of a backup                                                                                                                                             |
| `rollcall-report`       | Detection, Attendance, Persistence, Orchestration                  | The content of the results that sample, diagnose, the reports, the listings, and backup return                                                                                   |
| `rollcall`              | Orchestration, Command interface, Timekeeping, Configuration rules | The order of work, the command line, and the presentation; the clock source and the refusals of Timekeeping; and reading the document. The crate also holds the composition root |

Each box below is a crate. The nodes inside name its main types and functions, and each arrow names what passes along
it.

```mermaid
graph TB
    TOML[/"rollcall.toml"/]
    CLOCK(["Host clock"])
    NET(["Host network adapters"])
    DEST[("Backup directory")]
    OUT(["stdout, stderr, exit code"])

    subgraph Shell["rollcall"]
        MAIN["main<br/>HostEnvironment::read"]
        RUN["run → Request::execute<br/>Cli → Request → PreparedRequest"]
        SRC["ClockSource · NetworkSource<br/>SystemClock · SystemNetwork"]
        OPS["ops<br/>evidence · reports · declarations · protection"]
        PRES["present<br/>Outcome → output and exit code"]
    end

    subgraph Config["rollcall-config"]
        PAV["Configuration::parse<br/>every violation at once"]
        CONF["Configuration<br/>ReportingPolicy · DetectionProfile · locations"]
        PATHS["paths<br/>ArgumentPath · ConfigDocument<br/>StoreDirectory · BackupDirectory"]
    end

    subgraph Inspection["rollcall-inspection"]
        THROUGH["inspect::through<br/>active adapters · suffix candidates · failed step"]
        HOST["Host · SystemHost<br/>one method per Windows call · the only unsafe code"]
    end

    subgraph Detection["rollcall-detection"]
        INSP["Inspection<br/>Snapshot or InspectionFailure"]
        PROF["DetectionProfile<br/>patterns · admission · rules version"]
        CLS["classify<br/>Classification · Provenance"]
        OBS["NewObservation<br/>instant · profile · evidence · verdict"]
    end

    subgraph Declarations["rollcall-declarations"]
        MO["ManualOverride<br/>DeclaredStatus · OverrideReason"]
        HS["HolidayStatus<br/>none · weekday · weekend"]
    end

    subgraph Attendance["rollcall-attendance"]
        POL["ReportingPolicy<br/>QuarterlyQuota · DailyThreshold"]
        RV["RecordView<br/>headers · overrides · holidays of a DateRange"]
        QUAL["qualify<br/>DayCounts → DailyQualification"]
        EFF["effective_attendance<br/>→ AttendanceStatus"]
        REG["timestamp_regressions"]
    end

    subgraph Backup["rollcall-backup"]
        BSN["BackupSequenceNumber · next_after<br/>artifact_file_name"]
    end

    subgraph Report["rollcall-report"]
        ASM["DiagnoseReport::assemble · SampleReport::assemble<br/>QuarterSummary::assemble · DailyHistory::assemble"]
    end

    subgraph Persistence["rollcall-persistence"]
        STORE["Store<br/>open · append_observation · record_view<br/>overrides · holidays · backup"]
        CODEC["codec<br/>snapshot and profile encodings"]
        DB[("SQLite store<br/>WAL")]
    end

    subgraph Core["rollcall-core"]
        TIME["time<br/>OffsetTimestamp<br/>ClockReading"]
        CAL["calendar<br/>CalendarDate · DateRange · Quarter"]
    end

    MAIN -->|"args, HostEnvironment"| RUN
    TOML -->|"text"| PAV
    RUN -->|"document text, document and profile directories"| PAV
    PAV --> CONF
    CONF --> PATHS
    RUN -->|"command-line paths, host directories"| PATHS
    RUN -->|"checked inputs, settings, sources"| OPS
    CLOCK --> SRC
    SRC -->|"ClockReading"| OPS
    SRC -->|"inspect()"| THROUGH
    NET -->|"adapter list, DNS settings"| HOST
    HOST -->|"ListedAdapter, search list, CallError"| THROUGH
    THROUGH -->|"Snapshot or InspectionFailure"| INSP
    OPS -->|"Inspection, profile, instant"| OBS
    PROF --> CLS
    INSP --> CLS
    CLS -->|"verdict, provenance"| OBS
    OPS -->|"NewObservation"| STORE
    OPS -->|"ManualOverride, holiday date"| STORE
    STORE <-->|"rows"| DB
    STORE --> CODEC
    STORE -->|"DayCounts"| QUAL
    STORE -->|"RecordView"| RV
    BSN -->|"next number, file name"| STORE
    STORE -->|"backup artifact"| DEST
    MO --> EFF
    HS --> EFF
    RV --> EFF
    QUAL --> EFF
    RV --> REG
    POL --> QUAL
    EFF --> ASM
    QUAL --> ASM
    REG --> ASM
    ASM -->|"Report"| PRES
    PRES --> OUT
    TIME -.->|"shared vocabulary"| OBS
    CAL -.->|"shared vocabulary"| RV
```

---

## Sample — Detailed Flow

<!-- TODO: Correct the diagram. `NetworkSource::inspect` takes no instant: the instant goes to `NewObservation::new`.
     `Store::open` takes only the directory: the observation goes to `append_observation`. -->
<!-- TODO: The diagram numbers seven stages, and the order of work in the proposal has six. Use the same stages, or remove
     the numbers. -->
<!-- TODO: This section and the next one draw the same operation. Consider keeping only the sequence. -->

The sample operation touches the most components. The stages follow the order of work in [Section 10.2](technical-proposal.md#102-order-of-work): nothing reads the
clock, the network, or the store before configuration and input are valid.

```mermaid
graph LR
    subgraph S1["① Validate"]
        A["Cli parse · into_request<br/>dates, quarters, ranges, statuses"]
        B["TZ guard"]
        C["resolve command-line paths<br/>document · backup destination"]
        D["Configuration::parse"]
    end

    subgraph S2["② Capture"]
        E["ClockSource::now<br/>ClockReading"]
    end

    subgraph S3["③ Inspect"]
        F["NetworkSource::inspect<br/>Inspection"]
    end

    subgraph S4["④ Classify"]
        G["NewObservation::new<br/>runs classify"]
    end

    subgraph S5["⑤ Store"]
        H["Store::open"]
        I["append_observation<br/>ObservationNumber · DayCounts"]
    end

    subgraph S6["⑥ Assemble"]
        J["SampleReport::assemble<br/>verdict · counts · qualification"]
    end

    subgraph S7["⑦ Present"]
        K["present<br/>output and exit code"]
    end

    A --> B --> C --> D
    D -->|"PreparedRequest"| E
    E -->|"OffsetTimestamp"| F
    F -->|"Snapshot or failure"| G
    G -->|"NewObservation"| H
    H --> I
    I -->|"DayCounts"| J
    J -->|"SampleReport"| K
```

---

## Sample — Sequence

<!-- TODO: The first sentence is a fragment. -->

The same operation as a sequence of requests between components, including the inspection-failure path. A failed
inspection is stored first and reported second, so the reported error carries the observation's number.

```mermaid
sequenceDiagram
    participant Cmd as Command interface
    participant Orch as Orchestration
    participant Time as Timekeeping
    participant Conf as Configuration rules
    participant Path as Path resolution
    participant Net as Network inspection
    participant Det as Detection
    participant Pers as Persistence
    participant Att as Attendance

    Cmd->>Orch: sample
    Orch->>Time: refuse a set TZ
    Orch->>Conf: read and validate the document
    Conf->>Path: resolve the directories
    Path-->>Conf: store and backup directories
    Conf-->>Orch: settings
    Orch->>Time: capture the instant
    Time-->>Orch: instant, offset
    Orch->>Net: inspect
    Net-->>Orch: snapshot or inspection failure
    Orch->>Det: classify under the detection profile
    Det-->>Orch: observation with its verdict
    Orch->>Pers: open the store and add the observation
    Pers->>Att: count the observations of the date
    Att-->>Pers: office and total counts
    Pers-->>Orch: observation number, counts
    alt inspection completed
        Orch->>Att: compare the counts with the daily threshold
        Att-->>Orch: daily qualification
        Orch->>Pers: close the store
        Orch-->>Cmd: verdict, counts, qualification
    else inspection failed
        Orch->>Pers: close the store
        Orch-->>Cmd: failure, with the observation number
    end

    Note over Orch,Pers: The store opens only after the inspection finishes,<br/>so no lock is held while Windows answers.
```

---

## Other Operations — Detailed Flow

<!-- TODO: Correct the diagram. In diagnose, the instant goes to `DiagnoseReport::assemble` and not to `inspect`.
     `list_overrides` takes date bounds and `list_holidays` takes nothing, so neither takes an override or a holiday. -->
<!-- TODO: Four groups of operations share one diagram and three sentences. Explain each group, including its failures. -->

Diagnose classifies exactly as sample does but never opens the store. Reports read one consistent view of the store and
derive every conclusion again; only the quarter summary reads the clock, for the invocation's local date. Declarations
operations write or list overrides and holidays and never touch an observation.

```mermaid
graph LR
    subgraph Diag["Diagnose"]
        G1["ClockSource::now<br/>ClockReading"]
        G2["NetworkSource::inspect<br/>Inspection"]
        G3["DiagnoseReport::assemble<br/>runs classify"]
    end

    subgraph Summary["Quarter summary"]
        Q1["ClockSource::now<br/>today"]
        Q2["requested Quarter, or the one containing today<br/>Quarter::range"]
        Q3["Store::record_view"]
        Q4["QuarterSummary::assemble<br/>view · today · ReportingPolicy"]
    end

    subgraph History["Daily history"]
        H1["DateRange::new"]
        H2["Store::record_view"]
        H3["DailyHistory::assemble<br/>view · DailyThreshold"]
    end

    subgraph Decl["Declarations"]
        D1["ManualOverride · holiday date"]
        D2["set_override · remove_override<br/>add_holiday · remove_holiday"]
        D3["list_overrides · list_holidays<br/>→ OverrideList · HolidayList"]
    end

    G1 --> G2 -->|"Snapshot"| G3
    Q1 --> Q2 -->|"DateRange"| Q3 -->|"RecordView"| Q4
    H1 -->|"DateRange"| H2 -->|"RecordView"| H3
    D1 --> D2
    D1 --> D3
```

---

## Backup — Detailed Flow

<!-- TODO: The diagram shows only success. Draw the failure paths, or remove the section and link to the steps in
     `components/persistence.md`. -->

`rollcall-backup` computes the number and the name, and `rollcall-persistence` performs every step that touches a file.
The proposal's [backup guarantees](technical-proposal.md#94-backup-guarantees) draw each failure path.

```mermaid
graph LR
    A["ClockSource::now<br/>OffsetTimestamp"] --> B["Store::backup<br/>destination · instant"]
    B --> C["reserve<br/>next_after · durable"]
    C --> D["create<br/>artifact_file_name · exclusive"]
    D --> E["copy<br/>VACUUM INTO"]
    E --> F["confirm identity<br/>integrity check"]
    F --> G["BackupArtifact<br/>path · number"]
    G --> H["BackupReport"]
```

---

## Data Structures

<!-- TODO: Consider removing this section. It copies the fields of structs, and it has already drifted: `NewObservation` has
     no verdict field, but an instant, a profile, and evidence that holds the match. -->
<!-- TODO: If the section stays, the first sentence is a fragment. -->

The records that cross crate boundaries, by the crate that owns them. Solid arrows mean "contains"; dotted arrows mean
"is derived from".

```mermaid
graph TB
    subgraph DetectionData["rollcall-detection"]
        INSP["Inspection<br/>• Snapshot, or<br/>• InspectionFailure: step · OS error code"]
        SNAP["Snapshot<br/>• active adapters, in OS order"]
        AD["Adapter<br/>• name · description as UTF-16 OsText<br/>• suffix candidates, primary first, then search<br/>• IPv4 addresses"]
        SC["SuffixCandidate<br/>• value · source: primary or search"]
        PROF["DetectionProfile<br/>• pattern list · admission policy<br/>• matching-rules version"]
        PROV["Provenance<br/>• adapter · candidate · pattern positions"]
        NOBS["NewObservation<br/>• OffsetTimestamp · profile<br/>• evidence · verdict"]
        HDR["ObservationHeader<br/>• number · instant · local date · verdict"]
    end

    subgraph DeclarationsData["rollcall-declarations"]
        MO["ManualOverride<br/>• DeclaredStatus: office or remote<br/>• optional OverrideReason"]
        HSTAT["HolidayStatus<br/>none · weekday · weekend"]
    end

    subgraph AttendanceData["rollcall-attendance"]
        RV["RecordView<br/>• DateRange<br/>• observation headers by date<br/>• overrides and holidays by date"]
        DC["DayCounts<br/>• date · office count · total count"]
        AS["AttendanceStatus<br/>office · remote"]
    end

    subgraph CoreData["rollcall-core"]
        CR["ClockReading<br/>• OffsetTimestamp · timezone name"]
        RI["OffsetTimestamp<br/>• timestamp · offset"]
        CD["CalendarDate<br/>0000-01-01 to 9999-12-31"]
    end

    INSP --> SNAP
    SNAP --> AD
    AD --> SC
    NOBS --> INSP
    NOBS --> PROF
    NOBS --> PROV
    NOBS -.->|"stored as"| HDR
    RV --> HDR
    RV --> MO
    HDR -.->|"tallied into"| DC
    DC -.->|"qualify, effective_attendance"| AS
    MO -.->|"effective_attendance"| AS
    HSTAT -.->|"effective_attendance"| AS
    CR --> RI
    RI -.->|"local_date"| CD
```

---

## Store Lifecycle

<!-- TODO: Consider removing this section. "Opening the store" in `components/persistence.md` covers it. -->
<!-- TODO: If the section stays, the first sentence is a fragment. -->

The states of the file at the store path, as `Store::open` finds and leaves it. A file that fails a check is reported
and left unmodified.

```mermaid
stateDiagram-v2
    [*] --> Unchecked: Store open
    Unchecked --> Creating: file missing or zero bytes
    Unchecked --> Refused: header, application ID, or structure mismatch
    Unchecked --> Standalone: Rollcall store not in WAL mode
    Unchecked --> Live: Rollcall store in WAL mode
    Creating --> Live: schema created, WAL enabled
    Standalone --> Live: switch into live mode
    Live --> Live: append, declarations, record_view
    Live --> [*]: close
    Refused --> [*]: reported, file unmodified

    note right of Standalone
        A backup artifact copied into place by a restore.
        The switch needs exclusive access: it fails at once
        beside a writer and waits beside a reader.
    end note

    note right of Live
        Readers proceed while one invocation writes.
        Every write starts with BEGIN IMMEDIATE.
    end note
```

---

## Concurrent Invocations

<!-- TODO: Correct "under a shared 10-second deadline". Each invocation has its own deadline, which all of its waits share. -->
<!-- TODO: Consider removing this section. "Transactions" in `components/persistence.md` covers it. -->

Invocations never share a process. Each one runs its stages on one thread, and SQLite's locking orders their access to
the one store under a shared 10-second deadline.

```mermaid
graph TB
    subgraph Invocations["Invocations, one process each"]
        S["Scheduled sample"]
        R["Report requested by the user"]
        B["Backup"]
    end

    subgraph StoreAccess["Store access"]
        W["Write lock<br/>BEGIN IMMEDIATE · one writer at a time"]
        RD["Consistent read<br/>BEGIN DEFERRED · alongside a writer"]
        CP["Consistent copy<br/>VACUUM INTO · alongside writers"]
        DL["Deadline<br/>10 s from Store::open, shared by every wait"]
    end

    DB[("SQLite store<br/>WAL")]

    S -->|"append_observation"| W
    B -->|"reserve the number, synchronous FULL"| W
    B -->|"copy into the artifact"| CP
    R -->|"record_view"| RD
    W --> DB
    RD --> DB
    CP --> DB
    S -.-> DL
    R -.-> DL
    B -.-> DL
```
