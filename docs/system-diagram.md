# System Diagram

This document draws Rollcall's components, the crates that realize them, the data that passes between them, and each
operation's flow. It draws what other documents and the code state, and decides nothing. The [technical proposal](technical-proposal.md) owns the
components, their dependencies, and every observable behavior. [Decision 007](decisions/007-code-divided-into-crates-by-guarantee.md) records why the code is divided into crates.

> **Data flow is not dependency.** In the component map, an arrow leads from the component that defines a term to one
> that uses it. In every other diagram, an arrow carries data or a call. The dependencies between components are in
> [Section 12.2](technical-proposal.md#122-dependencies) of the proposal, and those between crates are in `NORMAL_EDGES` in `crates/rollcall/tests/architecture.rs`.

---

## Context Map

Each node is a bounded context and lists the terms it owns. Each arrow points from the model that defines a term to the context that uses it, and its label names the kind of relationship, as the table under the diagram defines. The one exception is the shell's dotted arrow, which points from the shell to the contexts it calls.

```mermaid
graph TB
    WIN(["Windows IP Helper API<br/>outside model"])
    CORE["<b>Core</b> · rollcall-core<br/>date · captured instant · offset<br/>local date · date range · quarter"]
    SHELL["<b>Invocation shell</b> · rollcall<br/>invocation · operation request<br/>owns no domain term"]

    subgraph Contexts["Bounded contexts"]
        INSP["<b>Network inspection</b> · rollcall-inspection<br/>the Windows adapter report"]
        DET["<b>Detection</b> · rollcall-detection<br/>snapshot · inspection failure · office pattern<br/>detection profile · matching rules · verdict<br/>provenance · observation"]
        DECL["<b>Declarations</b> · rollcall-declarations<br/>manual override · declared status<br/>override reason · holiday"]
        ATT["<b>Attendance</b> · rollcall-attendance<br/>daily threshold · quarterly quota<br/>daily qualification · attendance status<br/>effective attendance · timestamp regression"]
        CONF["<b>Configuration rules</b> · rollcall-config<br/>configuration · violation<br/>written paths · host, store, and backup directories"]
        BACK["<b>Backup rules</b> · rollcall-backup<br/>backup sequence number · artifact name"]
        REP["<b>Report assembly</b> · rollcall-report<br/>the result of each operation"]
        PERS["<b>Persistence</b> · rollcall-persistence<br/>store · live mode · backup artifact"]
    end

    WIN -->|"anticorruption layer<br/>translate: adapter report → Snapshot"| INSP
    DET -->|"conformist<br/>Inspection · Snapshot"| INSP
    DET -->|"conformist<br/>ObservationHeader · verdict"| ATT
    DECL -->|"translated<br/>DeclaredStatus → AttendanceStatus"| ATT
    DET -->|"composed<br/>DetectionProfile"| CONF
    ATT -->|"composed<br/>ReportingPolicy"| CONF
    DET -->|"conformist"| PERS
    DECL -->|"conformist"| PERS
    ATT -->|"conformist"| PERS
    BACK -->|"conformist"| PERS
    CONF -->|"conformist"| PERS
    DET -->|"downstream"| REP
    DECL -->|"downstream"| REP
    ATT -->|"downstream"| REP
    BACK -->|"downstream"| REP
    CORE -.->|"shared kernel"| Contexts
    SHELL -.->|"orchestrates"| Contexts
```

| Relationship | Meaning in Rollcall | Where |
|--------------|---------------------|-------|
| **Shared kernel** | A context that names a date, an instant, or a quarter uses Core's term unchanged, and Core uses no other context's term. | Core, and every context except Network inspection and Configuration rules, which name none |
| **Anticorruption layer** | One function converts an outside model into a context's model, so no shape of the outside model crosses the boundary. | In Network inspection, `translate` turns the Windows adapter report into Detection's `Snapshot` |
| **Conformist** | The downstream context uses the upstream type as defined and adds no translation. | Network inspection fills Detection's `Inspection` and `Snapshot`; Attendance takes `ObservationHeader` and the verdict; Persistence stores the records of Detection, Declarations, Attendance, and Backup rules through its codec, and opens the store at Configuration rules' `StoreDirectory` |
| **Translated** | The downstream context maps the upstream term into a term of its own. | Attendance turns a `DeclaredStatus` into an `AttendanceStatus` |
| **Composed** | The downstream context builds the upstream's values from its own input and validates them through the upstream's constructors. | Configuration rules builds a `DetectionProfile` and a `ReportingPolicy` |
| **Downstream** | The context assembles upstream values and conclusions into its own result types. | Report assembly over Detection, Declarations, Attendance, and Backup rules |
| **Orchestrates** | The context calls the others in order and owns no domain term. | The invocation shell |

---

## High-Level Architecture

Each box is a crate. The nodes inside name its main types and functions, and each arrow names what passes along it.

```mermaid
graph TB
    TOML[/"rollcall.toml"/]
    CLOCK(["Host clock"])
    NET(["Host network adapters"])
    DEST[("Backup directory")]
    OUT(["stdout, stderr, exit code"])

    subgraph Shell["Invocation shell — rollcall"]
        MAIN["main<br/>HostEnvironment::read"]
        RUN["run → invoke<br/>Cli → OperationRequest"]
        SRC["Clock · NetworkSource<br/>SystemClock · SystemNetwork"]
        OPS["ops<br/>evidence · reports · declarations · protection"]
        PRES["present<br/>Outcome → output and exit code"]
    end

    subgraph Config["Configuration rules — rollcall-config"]
        PAV["Configuration::parse<br/>every violation at once"]
        CONF["Configuration<br/>ReportingPolicy · DetectionProfile · locations"]
        PATHS["paths<br/>ArgumentPath · ConfigDocument<br/>StoreDirectory · BackupDirectory"]
    end

    subgraph Inspection["Network inspection — rollcall-inspection"]
        READER["reader<br/>Windows APIs · the only unsafe code"]
        TRANS["translate<br/>RawReport → Snapshot"]
    end

    subgraph Detection["Detection — rollcall-detection"]
        INSP["Inspection<br/>Snapshot or InspectionFailure"]
        PROF["DetectionProfile<br/>patterns · admission · rules version"]
        CLS["classify<br/>Classification · Provenance"]
        OBS["NewObservation<br/>instant · profile · evidence · verdict"]
    end

    subgraph Declarations["Declarations — rollcall-declarations"]
        MO["ManualOverride<br/>DeclaredStatus · OverrideReason"]
        HS["HolidayStatus<br/>none · weekday · weekend"]
    end

    subgraph Attendance["Attendance — rollcall-attendance"]
        POL["ReportingPolicy<br/>QuarterlyQuota · DailyThreshold"]
        RV["RecordView<br/>headers · overrides · holidays of a DateRange"]
        QUAL["qualify<br/>DayCounts → DailyQualification"]
        EFF["effective_attendance<br/>→ AttendanceStatus"]
        REG["timestamp_regressions"]
    end

    subgraph Backup["Backup rules — rollcall-backup"]
        BSN["BackupSequenceNumber · next_after<br/>artifact_file_name"]
    end

    subgraph Report["Report assembly — rollcall-report"]
        ASM["DiagnoseReport::assemble · SampleReport::assemble<br/>QuarterSummary::assemble · DailyHistory::assemble"]
    end

    subgraph Persistence["Persistence — rollcall-persistence"]
        STORE["Store<br/>open · append_observation · record_view<br/>overrides · holidays · backup"]
        CODEC["codec<br/>snapshot and profile encodings"]
        DB[("SQLite store<br/>WAL")]
    end

    subgraph Core["Core — rollcall-core"]
        TIME["time<br/>OffsetTimestamp<br/>ClockReading"]
        CAL["calendar<br/>CalendarDate · DateRange · Quarter"]
    end

    MAIN -->|"args, HostEnvironment"| RUN
    TOML -->|"text"| PAV
    RUN -->|"document text, document and profile directories"| PAV
    PAV --> CONF
    CONF --> PATHS
    RUN -->|"command-line paths, host directories"| PATHS
    RUN -->|"OperationRequest"| OPS
    CLOCK --> SRC
    SRC -->|"ClockReading"| OPS
    NET --> READER
    READER -->|"RawReport"| TRANS
    TRANS -->|"Snapshot"| INSP
    SRC -->|"inspect()"| READER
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

The sample operation touches the most components. The stages follow the order of work in [Section 10.2](technical-proposal.md#102-order-of-work): nothing reads the clock, the network, or the store before configuration and input are valid.

```mermaid
graph LR
    subgraph S1["① Validate"]
        A["Cli parse"]
        B["TZ guard"]
        C["Configuration::parse"]
        D["into_request"]
    end

    subgraph S2["② Capture"]
        E["Clock::capture<br/>ClockReading"]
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
    D -->|"OperationRequest::Sample"| E
    E -->|"OffsetTimestamp"| F
    F -->|"Snapshot or failure"| G
    G -->|"NewObservation"| H
    H --> I
    I -->|"DayCounts"| J
    J -->|"SampleReport"| K
```

---

## Sample — Sequence

The same operation as a sequence, including the inspection-failure path. A failed inspection is stored first and reported second, so the reported error carries the observation's number.

```mermaid
sequenceDiagram
    participant Shell as Invocation shell
    participant Config as Configuration rules
    participant Clock as Clock
    participant Net as Network inspection
    participant Det as Detection
    participant Store as Persistence
    participant Rep as Report assembly

    Shell->>Config: ConfigDocument::resolve(--config) or beside_executable()
    Config-->>Shell: ConfigDocument
    Shell->>Config: Configuration::parse(text, document directory, profile directory)
    Config-->>Shell: Configuration
    Shell->>Clock: capture()
    Clock-->>Shell: ClockReading
    Shell->>Net: inspect()
    Net-->>Shell: Inspection
    Shell->>Det: NewObservation::new(instant, profile, inspection)
    Det->>Det: profile.classify(snapshot)
    Det-->>Shell: NewObservation with verdict
    Shell->>Store: open(store directory)
    Shell->>Store: append_observation(observation)
    Store-->>Shell: ObservationNumber, DayCounts
    alt inspection completed
        Shell->>Rep: SampleReport::assemble(observation, counts, threshold)
        Rep-->>Shell: SampleReport
    else inspection failed
        Shell->>Shell: SampleInspectionFailed with the observation number
    end
    Shell->>Store: close()

    Note over Shell,Store: The store opens only after the inspection finishes,<br/>so no lock is held while Windows answers.
```

---

## Other Operations — Detailed Flow

Diagnose classifies exactly as sample does but never opens the store. Reports read one consistent view of the store and derive every conclusion again; only the quarter summary reads the clock, for the invocation's local date. Declarations operations write or list overrides and holidays and never touch an observation.

```mermaid
graph LR
    subgraph Diag["Diagnose"]
        G1["Clock::capture<br/>ClockReading"]
        G2["NetworkSource::inspect<br/>Inspection"]
        G3["DiagnoseReport::assemble<br/>runs classify"]
    end

    subgraph Summary["Quarter summary"]
        Q1["Clock::capture<br/>today"]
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

Backup rules compute the number and the name; persistence performs every step that touches a file. The proposal's [backup guarantees](technical-proposal.md#94-backup-guarantees) draw each failure path.

```mermaid
graph LR
    A["Clock::capture<br/>OffsetTimestamp"] --> B["Store::backup<br/>destination · instant"]
    B --> C["reserve<br/>next_after · durable"]
    C --> D["create<br/>artifact_file_name · exclusive"]
    D --> E["copy<br/>VACUUM INTO"]
    E --> F["confirm identity<br/>integrity check"]
    F --> G["BackupArtifact<br/>path · number"]
    G --> H["BackupReport"]
```

---

## Data Structures

The records that cross crate boundaries, by the crate that owns them. Solid arrows mean "contains"; dotted arrows mean "is derived from".

```mermaid
graph TB
    subgraph DetectionData["Detection"]
        INSP["Inspection<br/>• Snapshot, or<br/>• InspectionFailure: step · OS error code"]
        SNAP["Snapshot<br/>• active adapters, in OS order"]
        AD["Adapter<br/>• name · description as UTF-16 OsText<br/>• suffix candidates, in OS order<br/>• IPv4 addresses"]
        SC["SuffixCandidate<br/>• value · source: primary or search"]
        PROF["DetectionProfile<br/>• pattern list · admission policy<br/>• matching-rules version"]
        PROV["Provenance<br/>• adapter · candidate · pattern positions"]
        NOBS["NewObservation<br/>• OffsetTimestamp · profile<br/>• evidence · verdict"]
        HDR["ObservationHeader<br/>• number · instant · local date · verdict"]
    end

    subgraph DeclarationsData["Declarations"]
        MO["ManualOverride<br/>• DeclaredStatus: office or remote<br/>• optional OverrideReason"]
        HSTAT["HolidayStatus<br/>none · weekday · weekend"]
    end

    subgraph AttendanceData["Attendance"]
        RV["RecordView<br/>• DateRange<br/>• observation headers by date<br/>• overrides and holidays by date"]
        DC["DayCounts<br/>• date · office count · total count"]
        AS["AttendanceStatus<br/>office · remote"]
    end

    subgraph CoreData["Core"]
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

The states of the file at the store path, as `Store::open` finds and leaves it. A file that fails a check is reported and left unmodified.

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

Invocations never share a process. Each one runs its stages on one thread, and SQLite's locking orders their access to the one store under a shared 10-second deadline.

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
