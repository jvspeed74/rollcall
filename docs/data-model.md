# Rollcall: Data Model

| ---       | ---                                                                                                                                             |
|-----------|-------------------------------------------------------------------------------------------------------------------------------------------------|
| **Basis** | [`technical-proposal.md`](technical-proposal.md); the types under `crates/`                                                                     |
| **Scope** | Entities, relationships, the mapping from proposal terms to types, derived values, and the shape of the detection and observation types |

Crate and module structure and error types are stated in [`codebase-design.md`](codebase-design.md). The stored record
model, its invariants, and the schema are stated in [`store-design.md`](store-design.md).

---

## 1. Entities

Every other domain type is a value, compared by content.

| Entity             | Identity                                    | Lifecycle                                                        |
|--------------------|---------------------------------------------|------------------------------------------------------------------|
| Observation        | `ObservationNumber`, assigned by the store  | Appended by sample; never modified or deleted                    |
| Manual correction  | `CalendarDate`, at most one per date        | Set, replaced, or removed                                        |
| Holiday            | `CalendarDate`                              | Added (idempotent) or removed                                    |
| Backup reservation | One per store                               | `BackupSequenceNumber` only increases, except across a restore   |
| Backup artifact    | File path, derived from number and instant  | Created once; confirmed only by a reported success               |

---

## 2. Relationships

```mermaid
classDiagram
  NewObservation *-- RecordedInstant
  NewObservation *-- DetectionProfile
  NewObservation *-- Evidence
  StoredObservation *-- ObservationHeader
  StoredObservation *-- DetectionProfile
  StoredObservation *-- Evidence
  ObservationHeader *-- ObservationNumber
  ObservationHeader *-- RecordedInstant
  ObservationHeader *-- CalendarDate : local date
  ObservationHeader *-- Verdict
  Evidence o-- Snapshot : Completed
  Evidence o-- Provenance : match
  Evidence o-- InspectionFailure : Failed
  Snapshot *-- "0..*" Adapter
  Adapter *-- "0..*" SuffixCandidate
  DetectionProfile *-- MatchingRulesVersion
  DetectionProfile *-- PatternList
  DetectionProfile *-- AdmissionPolicy
  PatternList *-- "1..*" OfficePattern
  AdmissionPolicy *-- AdmittedSources
  AdmissionPolicy *-- "0..*" AdapterExclusion
```

`CalendarDate` joins corrections, holidays, and observations (by local date). No record holds a reference to another
across these three.

---

## 3. Proposal terms and types

| Proposal term                          | Type                                                                        |
|----------------------------------------|-----------------------------------------------------------------------------|
| Operation                              | `OperationRequest`, 11 variants, one per operation                          |
| Configuration                          | `Configuration`: `ReportingPolicy`, `DetectionProfile`, `ResolvedLocations` |
| Captured instant and offset            | `RecordedInstant`                                                           |
| Timezone name                          | `TimeZoneName`, carried by `ClockReading`; never stored                     |
| Local date                             | `CalendarDate`, `0000-01-01` to `9999-12-31`                                |
| Adapter name, adapter kind, DNS suffix | `OsText`: UTF-16 code units, possibly ill-formed or empty                   |
| Suffix source and candidate            | `SuffixSource { Primary, Search }`, `SuffixCandidate`                       |
| Snapshot and inspection                | `Snapshot`, `Inspection { Completed, Failed }`                              |
| Inspection failure                     | `InspectionFailure`: `InspectionStep`, `Option<Win32ErrorCode>`             |
| Office pattern and pattern list        | `OfficePattern`, `PatternList`                                              |
| Admission policy                       | `AdmissionPolicy`: `AdmittedSources`, `AdapterExclusion`                    |
| Matching rules and version             | `rules::v1`, `MatchingRulesVersion`                                         |
| Detection settings                     | `DetectionSettings` (unvalidated)                                           |
| Detection profile                      | `DetectionProfile` (validated)                                              |
| Classification                         | `classify` returns `Classification`                                         |
| Verdict and provenance                 | `Verdict`, `Provenance`                                                     |
| Observation                            | `NewObservation`, `ObservationHeader`, `StoredObservation`                  |
| Observation number                     | `ObservationNumber` (1 to `i64::MAX`)                                       |
| Office count and total count           | `DayCounts`                                                                 |
| Daily qualification                    | `DailyQualification`                                                        |
| Attendance status                      | `AttendanceStatus { InPerson, Remote }`                                     |
| Manual correction                      | `ManualCorrection`, `CorrectionReason`                                      |
| Holiday                                | A `CalendarDate` in a set; `HolidayStatus`                                  |
| Quarterly quota and daily threshold    | `QuarterlyQuota` (0 to 92), `DailyThreshold` (1 to `u32::MAX`)              |
| Quarter                                | `Quarter`, `QuarterNumber`                                                  |
| Timestamp regression                   | `TimestampRegressions`                                                      |
| Location settings                      | `ResolvedLocations`: `StoreDirectory`, `BackupDirectory`                    |
| Backup artifact                        | `BackupArtifact`                                                            |
| Backup sequence number                 | `BackupSequenceNumber` (1 to `i64::MAX`)                                    |

A **verdict** (office or non-office) belongs to one inspection. An **attendance status** (in-person or remote) belongs to
a date.

---

## 4. Detection

```rust
pub struct DetectionSettings {
    pub patterns: Vec<String>,
    pub sources: Vec<SuffixSource>,
    pub exclusions: Vec<AdapterExclusion>,
}
pub struct DetectionProfile { rules: MatchingRulesVersion, patterns: PatternList, admission: AdmissionPolicy }
pub struct PatternList { patterns: Vec<OfficePattern> }
pub enum AdmittedSources { PrimaryOnly, SearchOnly, Both }
pub enum AdapterExclusion { Name(String), Kind(String) }
pub struct Provenance { adapter: u32, candidate: u32, pattern: u32 }
```

- `DetectionProfile::parse(rules, settings)` is the only constructor of a profile. It validates patterns and
  exclusions under `rules`, requires at least one pattern and one admitted source, and returns every defect as
  `ProfileErrors`. Each invalid pattern carries a `PatternDefect`.
- Pattern validation, suffix comparison, admission, and exclusion dispatch on the profile's `MatchingRulesVersion`.
- `classify(snapshot, profile)` records, for each adapter, the exclusion that names it, and for each candidate, whether
  it is admitted and the first pattern it matches. The match and the verdict derive from that one value, so diagnose and
  sample agree.
- `Provenance` holds 0-based positions. The matched value, source, and pattern text are looked up, never copied.

---

## 5. Observations

| Type                | Holds                                               | Use                              |
|---------------------|-----------------------------------------------------|----------------------------------|
| `NewObservation`    | Instant, profile, evidence                          | Appending; classifies on creation |
| `ObservationHeader` | Number, instant, local date, verdict                | Reports                          |
| `StoredObservation` | Header, profile, evidence                           | Tests and audits                 |

- The verdict is office exactly when the evidence is `Completed` with a match.
- `ObservationHeader::new` rejects a local date that differs from the date of its instant.
- `StoredObservation::new` rejects parts that disagree. `reproduces` reclassifies the snapshot; normal reads do not call
  it.

---

## 6. Derived values

None of these is stored as an independent fact.

| Value                | Derived from                                          | By                        |
|----------------------|-------------------------------------------------------|---------------------------|
| Verdict              | Evidence                                              | `NewObservation::verdict` |
| Day counts           | The headers of one date                               | `DayCounts::tally`        |
| Daily qualification  | Day counts, daily threshold                           | `qualify`                 |
| Holiday status       | Date, whether it is a holiday                         | `HolidayStatus::of`       |
| Effective attendance | Correction, holiday status, qualification             | `effective_attendance`    |
| Quarter progress     | Every date of the quarter, quota, invocation date     | `assemble_quarter_summary` |
| Regressions          | Headers of one date in ingestion order                | `timestamp_regressions`   |

The local date is derived from the instant and offset by `time::local_date`. The store keeps a copy and rechecks it on
every read.

A quarter has 90 to 92 days, so a quota of 91 or 92 exceeds the length of some quarters.

---

## 7. Time

- An observation's valid time is its `RecordedInstant`; its ingestion order is its `ObservationNumber`.
- Corrections and holidays record current state only, with no record of when they were made.
- The date a report treats as today and the timezone name are never stored.
- A backup artifact's name carries its sequence number and the captured instant in UTC.
