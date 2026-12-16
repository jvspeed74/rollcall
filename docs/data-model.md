# Rollcall Data Model Specification

**Source:** `docs/technical-proposal.md` (lines 1–1064, commit `39a40a9578145bea0a4d3c7cf9dba4e2d12a4e14`)  
**Verification Status:** Verified against main `HEAD` (`c2bc8d42c13bacdca10c108478d9fe8876d23a03`) via `git diff --quiet` with zero proposal drift.

---

## 0. Executive Summary

The Rollcall technical proposal defines a closed domain model of approximately **45 types**. To make illegal states unrepresentable at compile time and guarantee deterministic historical replays, the architecture centers on five core findings:

1. **Version-Locked Detection Types (F2):** Pattern validity, DNS suffix parsing, and adapter admission semantics are tied to specific matching-rules versions. All validated detection types live inside a closed, version-tagged `DetectionProfile` enum—making it impossible to pair V1-parsed patterns with a V2 profile label.
2. **Single Source of Truth for Verdicts (F3):** The persisted fact is `MatchOutcome` (`Office(Provenance)` or `NoMatch`). A `Verdict` (`Office` or `NonOffice`) is always a derived projection, never a separate stored field.
3. **Auditable Denormalization (F4):** `Provenance` intentionally duplicates the matched adapter slot, candidate slot, and raw pattern text to ensure historical auditability, guarded by four checkable invariants (`I1–I4`).
4. **Lightweight Reporting Projections (F17):** Reporting operations consume `ObservationSummary` (observation number, captured instant, and verdict) rather than re-reading or re-evaluating full network snapshots.
5. **Unresolved Specification Gaps:** Five findings (`F6`, `F7`, `F9`, `F10`, `F12`) identify ambiguities in the source proposal that require product owner decisions before full implementation.

---

## 1. Core Domain Architecture

### 1.1 Entities vs. Value Objects
Only **five types** in the model possess distinct identity and lifecycle state; all other types are immutable value objects compared by content:

| Entity | Identity Key | Lifecycle | Valid States |
| :--- | :--- | :--- | :--- |
| **`Observation`** | `ObservationNumber` (positive, strictly increasing store surrogate; gaps allowed) | Created by `Sample`; never mutated or deleted (except via full store restore) | `Inspected + Office`, `Inspected + NoMatch`, `Failed` |
| **`ManualCorrection`** | `CivilDate` (natural key, $\le 1$ per date) | Created, overwritten, or removed | Present or Absent |
| **`Holiday`** | `CivilDate` (set semantics) | Added (idempotently) or removed | Present or Absent |
| **`BackupSequence`** | Singleton per store | Monotonically incremented per backup reservation; rolled back only on restore | `None` (uninitialized) or `Some(last_number)` |
| **`BackupArtifact`** | File path (name uniquely derived from sequence number + UTC instant) | Created once during `Backup`; immutable thereafter | Confirmed only upon reported operation success |

### 1.2 Ownership & Relationships
* **Observations:** Each `Observation` owns an `ObservationContent`, which embeds an owned copy of the active `DetectionProfile`, a `CapturedInstant`, and a `Reading` (`Inspected` with a `Snapshot` and `MatchOutcome`, or `Failed` with an `InspectionFailure`). Physical sharing of profiles in storage is an implementation detail outside model scope.
* **Snapshots & Provenance:** A `Snapshot` contains an ordered list of `Adapter`s, each holding an ordered list of `SuffixCandidate`s (duplicates permitted) and IPv4 addresses. When `MatchOutcome::Office(Provenance)` occurs, `Provenance` references the matching `Adapter` and `SuffixCandidate` by positional index within the same snapshot, and the matching rule by exact `PatternText` within the same profile.
* **Configuration:** `Configuration` owns `ReportingPolicy`, `LocationSettings`, and a `DetectionProfile` locked to `MatchingRulesVersion::CURRENT`.
* **Calendar Joins:** `CivilDate` links `ManualCorrection`, `Holiday`, and `Observation`s (via their derived local date) through value joins rather than stored foreign keys.
* **Backups:** `BackupSequence` logically precedes `0..*` `BackupArtifact`s, though the link is not stored explicitly.

```mermaid
classDiagram
  Observation "1" *-- "1" ObservationNumber
  Observation "1" *-- "1" ObservationContent
  Observation ..> ObservationSummary : projects to
  ObservationContent "1" *-- "1" CapturedInstant
  ObservationContent "1" *-- "1" DetectionProfile
  ObservationContent "1" *-- "1" Reading
  CapturedInstant "1" *-- "1" Timestamp
  CapturedInstant "1" *-- "1" UtcOffset
  Reading "0..1" *-- "1" Snapshot : Inspected
  Reading "0..1" *-- "1" MatchOutcome : Inspected
  Reading "0..1" *-- "1" InspectionFailure : Failed
  Snapshot "1" *-- "0..*" Adapter
  Adapter "1" *-- "0..*" SuffixCandidate
  SuffixCandidate "1" *-- "1" DnsSuffix
  SuffixCandidate "1" *-- "1" SuffixSource
  MatchOutcome "0..1" *-- "1" Provenance : Office
  Provenance ..> Adapter : by position
  Provenance ..> SuffixCandidate : by position
  Provenance "1" *-- "1" PatternText
  MatchOutcome ..> Verdict : projects to
  ObservationSummary "1" *-- "1" ObservationNumber
  ObservationSummary "1" *-- "1" CapturedInstant
  ObservationSummary "1" *-- "1" Verdict
  DetectionProfile ..> MatchingRulesVersion : variant determines
  DetectionProfile "1" *-- "0..1" ProfileV1 : V1
  ProfileV1 "1" *-- "1" PatternListV1
  ProfileV1 "1" *-- "1" AdmissionPolicyV1
  PatternListV1 "1" *-- "1..*" OfficePatternV1
  OfficePatternV1 "1" *-- "1" PatternFormV1
  PatternFormV1 "1" *-- "1" DomainNameV1
  AdmissionPolicyV1 "1" *-- "1" AdmittedSourcesV1
  AdmissionPolicyV1 "1" *-- "0..*" AdapterExclusionV1
  DetectionSettingsText ..> DetectionProfile : parsed under a version
  ManualCorrection "1" *-- "1" CivilDate
  ManualCorrection "1" *-- "1" AttendanceStatus
  ManualCorrection "1" *-- "0..1" CorrectionReason
  Holiday "1" *-- "1" CivilDate
  Configuration "1" *-- "1" ReportingPolicy
  Configuration "1" *-- "1" DetectionProfile
  Configuration "1" *-- "1" LocationSettings
  ReportingPolicy "1" *-- "1" QuarterlyQuota
  ReportingPolicy "1" *-- "1" DailyThreshold
  LocationSettings "1" *-- "2" ResolvedDirectory
  BackupSequence "1" *-- "0..1" BackupSequenceNumber
  BackupArtifact "1" *-- "1" BackupSequenceNumber
  BackupArtifact "1" *-- "1" BackupArtifactName
  QuarterSummary "1" *-- "1" Quarter
  DayReport "1" *-- "0..*" ObservationNumber
  Diagnosis "1" *-- "0..*" AdapterDiagnosis
  AdapterDiagnosis "1" *-- "0..*" CandidateDiagnosis
```

---

## 2. Domain Vocabulary & Type Mapping

### 2.1 Proposal Terms to Model Types

| Domain Category | Proposal Term (§) | Model Representation | Notes |
| :--- | :--- | :--- | :--- |
| **Execution** | User, Host, Caller, Interruption (§2.2) | *Not modeled* | Excluded per non-requirement N-4; no datum identifies them |
| | Operation (§2.2) | `OperationRequest` (11-variant enum) | Sample, Diagnose, Quarter summary, Daily history, Set/Remove/List corrections, Add/Remove/List holidays, Backup |
| | Invocation (§2.2) | Transient runtime inputs | `Configuration`, `Option<CapturedInstant>`, `OperationRequest` (not stored) |
| | Configuration (§2.2, §11) | `Configuration` | Owns `ReportingPolicy`, `DetectionProfile`, and `LocationSettings` |
| **Time & Dates** | Captured instant (§2.3) | `CapturedInstant { at: Timestamp, offset: UtcOffset }` | Stored at full clock resolution |
| | Timezone rules / Offset (§2.3) | `UtcOffset` (whole seconds) | OS rules are consumed transiently to resolve the offset |
| | Timezone name (§2.3) | `TimezoneName(String)` | Used only for `Diagnose` display output; never persisted |
| | Local date / Weekday / Weekend (§2.3) | `CivilDate` | Derived via `CapturedInstant::local_date` |
| **Network & DNS** | Network adapter, active (§2.4) | `Adapter` | Inactive adapters are filtered out before snapshot creation |
| | Adapter name, adapter kind (§2.4) | `OsText(Box<[u16]>)` | Lossless storage for potentially ill-formed OS strings |
| | DNS suffix, malformed (§2.4) | `DnsSuffix(OsText)` | Stored raw; malformedness is evaluated per version (`interpret_suffix_v1`) |
| | Domain name, label (§2.4) | `DomainNameV1` | Grammar belongs to V1 matching rules |
| | Suffix source / candidate (§2.4) | `SuffixSource`, `SuffixCandidate` | `SuffixSource` is closed (`Primary`, `Search`) |
| | Snapshot / Inspection / Failure (§2.4) | `Snapshot`, `Reading`, `InspectionFailure` | `Reading` is either `Inspected` or `Failed { step, os_code }` |
| **Classification** | Office pattern, exact, subdomain, base name (§2.4) | `OfficePatternV1` with `PatternFormV1` | Raw user input preserved as `PatternText` |
| | Pattern list (§2.4) | `PatternListV1` | Exists only inside `DetectionProfile::V1` |
| | Admission policy, admitted sources, exclusion (§2.4) | `AdmissionPolicyV1`, `AdmittedSourcesV1`, `AdapterExclusionV1` | Version-specific policy rules |
| | Classification (§2.4) | Pure function | `classify(&DetectionProfile, &Snapshot) -> MatchOutcome` |
| | Match / Verdict / Provenance (§2.4) | `MatchOutcome::Office(Provenance)`, `Verdict`, `Provenance` | `Verdict` is projected from `MatchOutcome` |
| | Matching rules & version (§2.4) | `MatchingRulesVersion` | Behavior, not data; `MatchingRulesVersion` names the rule set |
| | Detection profile (§2.4) | `DetectionProfile` | Closed enum with one variant per version |
| **Attendance** | Observation / Sample (§2.4) | `Observation`, `OperationRequest::Sample` | `Observation = ObservationNumber + ObservationContent` |
| | Ingestion order, observation number (§2.4) | `ObservationNumber` | `NonZeroU64` assigned by store |
| | Office count, total count (§2.5) | `DayCounts { office, total }` | Computed on the observation side via `tally` |
| | Daily threshold / qualification (§2.5) | `DailyThreshold`, `DailyQualification` | `DailyQualification` is derived (`NoObservations`, `BelowThreshold`, `Qualifies`) |
| | Holiday / Weekday / Weekend holiday (§2.5) | `Holiday`, `HolidayStatus` | `HolidayStatus` is derived (`None`, `Weekday`, `Weekend`) |
| | Attendance status / Effective attendance (§2.5) | `AttendanceStatus` | Derived via `effective()` |
| | Manual correction (§2.5) | `ManualCorrection`, `CorrectionReason` | Keyed by `CivilDate` |
| | Quarter / Quarterly quota (§2.5) | `Quarter`, `QuarterOfYear`, `QuarterlyQuota` | Quota valid range: `0..=92` |
| | Timestamp regression (§2.5) | Derived `Vec<ObservationNumber>` | Ordered by ingestion number within a local date, compared by `Timestamp` |
| **Persistence & Config** | Store / Live mode / Durable / Flush / Restore (§2.6) | *Outside scope / Mechanisms* | Store identity validation yields `StoreNotRollcall` or `IncompatibleStructure` |
| | Backup artifact / sequence / action (§2.6) | `BackupArtifact`, `BackupArtifactName`, `BackupSequenceNumber`, `BackupSequence` | Sequence counter is `Option<BackupSequenceNumber>` |
| | The four components (§2.7) | *Not modeled* | Excluded by caller instruction |
| | Reporting / Location settings (§2.7) | `ReportingPolicy`, `LocationSettings` | Part of `Configuration` |
| | Detection settings (§2.7) | `DetectionSettingsText` $\rightarrow$ `DetectionProfile` | Unvalidated text becomes a version-tagged enum variant upon parsing |

### 2.2 Homonyms & Terminology Distinctions
* **Classification vs. Match Outcome:** *Classification* is the pure function (`classify`); `MatchOutcome` is its return value.
* **Matches vs. The Match:** *Matches* describes the predicate between a single candidate and pattern; *the match* refers to the first winning `(adapter, candidate, pattern)` triple.
* **Report:** Refers both to a reporting operation (e.g., Quarter summary, Daily history) and to a non-failure informational response (e.g., "a report that no manual correction existed").
* **Detection Settings vs. Detection Profile:** *Detection settings* (`DetectionSettingsText`) are raw, unvalidated inputs; a *detection profile* (`DetectionProfile`) is the validated result bound to a specific `MatchingRulesVersion`.
* **Verdict vs. Attendance Status:** A *verdict* (`Office` / `NonOffice`) applies to a single observation; an *attendance status* (`InPerson` / `Remote`) applies to an entire civil date.

### 2.3 Derived Values (Never Stored as Authoritative State)

| Derived Value | Minimal Inputs | Calculation Notes |
| :--- | :--- | :--- |
| **`Verdict`** | `MatchOutcome` or `Reading::Failed` tag | Projected directly (`Office` $\rightarrow$ `Office`; `NoMatch` or `Failed` $\rightarrow$ `NonOffice`) |
| **Local date** | `(Timestamp, UtcOffset)` | Derived via `CapturedInstant::local_date` |
| **`DayCounts`** | `Iterator<Item = Verdict>` for one local date | Produced by `tally` on the observation side; attendance logic receives only `DayCounts` |
| **`DailyQualification`** | `DayCounts`, `DailyThreshold` | Evaluates `NoObservations`, `BelowThreshold`, or `Qualifies` |
| **`HolidayStatus`** | `Holiday` presence, weekday of `CivilDate` | Evaluates `None`, `Weekday`, or `Weekend` |
| **Effective attendance** | `Option<AttendanceStatus>`, `HolidayStatus`, `DailyQualification` | Total 4-arm `match` covering all 27 combinations (`SC-3`) |
| **Quarter progress** | Effective attendance for all 90–92 dates in quarter, `QuarterlyQuota`, invocation local date | Produces `QuarterSummary` |
| **Regressions** | `(ObservationNumber, Timestamp)` for one local date, ordered by number | `UtcOffset` is ignored; computed on the observation side and carried only in `DayReport` |

---

## 3. Versioned Detection Architecture & Rust Type Sketches

### 3.1 Solving Version Drift (F2)
In an earlier draft, `OfficePattern` and `PatternList` were version-agnostic, allowing a profile tagged as `V2` to hold patterns parsed under `V1` rules. The revised design eliminates this by making `DetectionProfile` a **closed enum** (`pub enum DetectionProfile { V1(ProfileV1) }`) without `#[non_exhaustive]`:

* **Isolated Rule Families:** Each version variant owns its complete set of validated types (`ProfileV1`, `PatternListV1`, `OfficePatternV1`, `PatternFormV1`, `DomainNameV1`, `AdmissionPolicyV1`, `AdmittedSourcesV1`, `AdapterExclusionV1`).
* **Single Entry Point:** All fields are private. Values can only be constructed via `ProfileV1::parse(&DetectionSettingsText)` or `DetectionProfile::parse(version, text)`. Exposing `ProfileV1::parse` directly weakens no invariant while avoiding monolithic dispatcher coupling.
* **Version-Specific Suffix Interpretation (DQ1):** Because trailing-dot stripping and domain-name malformedness rules affect classification verdicts, `interpret_suffix_v1(&DnsSuffix) -> Option<DomainNameV1>` is owned by V1 while `DnsSuffix` remains raw, version-neutral evidence.
* **Round-Trip Serialization (DQ2):** `DetectionProfile::to_settings_text(&self)` delegates to the active variant's encoder, allowing the store to persist `(p.version(), p.to_settings_text())` and re-parse deterministically on read (`I22`).
* **Closed Enums (Q4):** `SuffixSource`, `MatchingRulesVersion`, `DetectionProfile`, and `InvalidDetectionSettings` omit `#[non_exhaustive]`. Adding a new version or suffix source intentionally triggers compiler errors at every match site so old rule implementations cannot silently accept unknown variants.

### 3.2 Rust Type Sketches

#### Type-Checked Core & Versioned Types (`rustc 1.100.0 --emit=metadata`)
*(Note: Time types below use standard stand-ins pending crate selection.)*

```rust
// --- Core Domain Types (sketch.rs) ---
pub struct CapturedInstant { pub at: Timestamp, pub offset: UtcOffset }
pub struct OsText(Box<[u16]>);                    // lossless OS text (O1)
pub struct DnsSuffix(OsText);                     // raw, retained as observed
pub struct DomainNameV1 { labels: Vec<Box<str>> } // >= 1 label, each nonempty (F1); V1 grammar (DQ1)
pub enum SuffixSource { Primary, Search }         // closed, never #[non_exhaustive] (Q4)
pub struct SuffixCandidate { pub value: DnsSuffix, pub source: SuffixSource }
pub struct Adapter {
    pub name: OsText,
    pub kind: OsText,
    pub candidates: Vec<SuffixCandidate>,
    pub ipv4: Vec<Ipv4Addr>,
}
pub struct Snapshot { pub adapters: Vec<Adapter> }
pub struct InspectionFailure { pub step: InspectionStep, pub os_code: Option<u32> }
pub enum MatchOutcome { Office(Provenance), NoMatch }
pub enum Verdict { Office, NonOffice }            // projection only
pub enum Reading {
    Inspected { snapshot: Snapshot, outcome: MatchOutcome },
    Failed(InspectionFailure),
}
pub struct ObservationNumber(NonZeroU64);
pub struct QuarterlyQuota(u8);                    // TryFrom<i64>: 0..=92
pub struct DailyThreshold(NonZeroU64);
pub enum AttendanceStatus { InPerson, Remote }
pub struct ManualCorrection {
    pub date: CivilDate,
    pub status: AttendanceStatus,
    pub reason: Option<CorrectionReason>,
}
pub struct Holiday(pub CivilDate);
pub struct DayCounts { office: u64, total: u64 }
pub enum DailyQualification { NoObservations, BelowThreshold, Qualifies }
pub enum HolidayStatus { None, Weekday, Weekend }
pub struct Quarter { pub year: i16, pub q: QuarterOfYear }
pub struct DateRange { first: CivilDate, last: CivilDate }
pub enum DateBounds { All, From(CivilDate), Until(CivilDate), Between(DateRange) }
pub struct BackupSequenceNumber(NonZeroU64);

// --- Versioned Detection Types (versioned.rs) ---
pub enum MatchingRulesVersion { V1 }              // closed (Q4); CURRENT = V1; TryFrom<u32>
pub struct DetectionSettingsText {
    pub patterns: Vec<String>,
    pub sources: Vec<String>,
    pub exclusions: Vec<(ExclusionTarget, String)>,
}
pub enum PatternFormV1 {
    Exact(DomainNameV1),
    Subdomain { base: DomainNameV1 },
}
fn interpret_suffix_v1(s: &DnsSuffix) -> Option<DomainNameV1>; // strips 1 trailing dot, applies V1 grammar
pub struct OfficePatternV1 { text: Box<str>, form: PatternFormV1 }
pub struct PatternListV1(Vec<OfficePatternV1>);   // guaranteed nonempty
pub enum AdmittedSourcesV1 { PrimaryOnly, SearchOnly, Both }
pub enum AdapterExclusionV1 { ByName(Box<str>), ByKind(Box<str>) }
pub struct AdmissionPolicyV1 {
    sources: AdmittedSourcesV1,
    exclusions: Vec<AdapterExclusionV1>,
}
pub struct ProfileV1 {
    patterns: PatternListV1,
    admission: AdmissionPolicyV1,
}
pub enum DetectionProfile { V1(ProfileV1) }       // closed (Q4)

impl DetectionProfile {
    pub fn parse(v: MatchingRulesVersion, t: &DetectionSettingsText) -> Result<Self, InvalidDetectionSettings>;
    pub fn version(&self) -> MatchingRulesVersion;
    pub fn pattern_texts(&self) -> impl Iterator<Item = &str>;
    pub fn to_settings_text(&self) -> DetectionSettingsText; // single variant dispatch; pair with version()
}
pub struct PatternText(Box<str>);                 // preserved verbatim as supplied
```

#### Additional Uncompiled Domain Types

```rust
pub struct Provenance {
    adapter: AdapterPosition,
    candidate: CandidatePosition,
    value: DnsSuffix,
    source: SuffixSource,
    pattern: PatternText,
}
pub struct ObservationContent {
    captured: CapturedInstant,
    profile: DetectionProfile,
    reading: Reading,
}
impl ObservationContent {
    // Sample path: computes MatchOutcome via classify
    pub fn record(
        captured: CapturedInstant,
        profile: DetectionProfile,
        inspection: Result<Snapshot, InspectionFailure>,
    ) -> Self;

    // Store decode path: re-verifies invariants I1–I4
    pub fn from_parts(
        captured: CapturedInstant,
        profile: DetectionProfile,
        reading: Reading,
    ) -> Result<Self, InvalidObservation>;

    pub fn verdict(&self) -> Verdict;
    pub fn local_date(&self) -> CivilDate;
}

pub struct Observation { number: ObservationNumber, content: ObservationContent } // Eq by number only
pub struct ObservationSummary {
    pub number: ObservationNumber,
    pub captured: CapturedInstant,
    pub verdict: Verdict,
}
pub struct TimezoneName(String);                  // display only, never stored (DM4)
pub struct CorrectionReason(Box<str>);
pub struct BackupSequence(Option<BackupSequenceNumber>);
pub struct BackupArtifactName(Box<str>);
pub struct BackupArtifact { pub path: PathBuf, pub number: BackupSequenceNumber }

pub enum DirectorySetting { ProfileRelative(PathBuf), Absolute(PathBuf), Relative(PathBuf) }
pub enum RelativeBase { ConfigDocumentDir, WorkingDir }
pub struct ResolvedDirectory(PathBuf);
pub struct ReportingPolicy { pub quota: QuarterlyQuota, pub threshold: DailyThreshold }
pub struct LocationSettings { pub store: ResolvedDirectory, pub backup: ResolvedDirectory }
pub struct Configuration {
    pub reporting: ReportingPolicy,
    pub detection: DetectionProfile,
    pub locations: LocationSettings,
}
pub enum ConfigLocation { Supplied(PathBuf), Default }

impl ProfileV1 {
    pub fn parse(t: &DetectionSettingsText) -> Result<Self, InvalidSettingsV1>;
}
pub enum InvalidDetectionSettings { V1(InvalidSettingsV1) } // closed (Q4)
pub enum InvalidSettingsV1 {
    Pattern { index: usize, reason: InvalidOfficePatternV1 },
    EmptyPatternList,
    NoAdmittedSources,
    UnknownSource(String),
    InvalidAdapterExclusion { index: usize },
}
pub enum InvalidOfficePatternV1 { MisplacedStar, Whitespace, TrailingDot, EmptyLabel, Empty }

impl DayCounts {
    pub fn new(office: u64, total: u64) -> Result<Self, OfficeExceedsTotal>;
}
pub fn tally(verdicts_of_one_date: impl Iterator<Item = Verdict>) -> DayCounts;

pub enum BackupFailure<C> {
    NotReserved { cause: C },
    DestinationExists { path: PathBuf, number: BackupSequenceNumber },
    CopyFailed { path: PathBuf, number: BackupSequenceNumber, cause: C },
    CopyFailedFileRemains {
        path: PathBuf,
        number: BackupSequenceNumber,
        copy_cause: C,
        removal_cause: C,
    },
}
```

### 3.3 Trust Boundaries & Data Pipelines

| Channel | Trust Level | Validation Strategy |
| :--- | :--- | :--- |
| **Configuration TOML** | Untrusted | Parsed into `DetectionSettingsText`, then validated via `DetectionProfile::parse(MatchingRulesVersion::CURRENT, text)`. Unknown keys are rejected (`§11.2.3`). |
| **CLI Arguments** | Untrusted | Validated using the exact same domain constructors as config; relative paths resolve against `WorkingDir`. |
| **OS Inputs** | Lossless / Potentially Ill-Formed | Adapter names, kinds, and suffixes are captured in `OsText(Box<[u16]>)` without rejection. `Ipv4Addr` is well-formed by type. |
| **Persistent Store** | Trusted Origin / Untrusted Bytes | All persisted rows are re-validated on decode (`§9.2.4`): version integer $\rightarrow$ `MatchingRulesVersion::try_from` $\rightarrow$ `DetectionProfile::parse` $\rightarrow$ `ObservationContent::from_parts` (`I1–I4`). |
| **Computed Outputs** | Trusted | Constructed exclusively via private constructors. |

**Configuration vs. Decode Pipelines:**
* **Configuration Path:** Read TOML $\rightarrow$ `DetectionSettingsText` $\rightarrow$ `DetectionProfile::parse(MatchingRulesVersion::CURRENT, text)` $\rightarrow$ store in `Configuration.detection` (never accepts a pre-built profile, guaranteeing `I21`) $\rightarrow$ `Sample` clones into `ObservationContent::record`.
* **Store-Decode Path:** Read version integer $\rightarrow$ `MatchingRulesVersion::try_from` $\rightarrow$ read `DetectionSettingsText` $\rightarrow$ `DetectionProfile::parse(version, text)` $\rightarrow$ `ObservationContent::from_parts` (re-checking `I1–I4`).

---

## 4. Operations & Error Taxonomy

### 4.1 The Eleven Supported Operations
*(Where `Removal = Removed | NotPresent` and `Ack = ()`.)*

| Operation (§5) | Extra Inputs (beyond `Configuration`) | Clock Input (§5.5) | Success Return | Operation-Specific Failures |
| :--- | :--- | :--- | :--- | :--- |
| **Sample** | None | `CapturedInstant` | `SampleOutcome::Recorded(SampleReport)` or `RecordedInspectionFailure { report, failure }` | `StoreFailure` (inspection failures are recorded as evidence, not operation failures) |
| **Diagnose** | None | `CapturedInstant` + `Option<TimezoneName>` | `Diagnosis::Inspected { timezone, captured, adapters, outcome }` | `Diagnosis::Failed { timezone, captured, failure }` *(status open: O10)* |
| **Quarter summary** | `date` | Invocation local date | `QuarterSummary { quarter, first, last, in_person, quota, still_required, days_left, weekday_holidays }` | `StoreFailure` |
| **Daily history** | `DateRange` | None | `Vec<DayReport { date, attendance, holiday, corrected, regressions }>` | `InvertedRange`, `StoreFailure` |
| **Set correction** | `date`, `status`, `reason` | None | `Ack` | `StoreFailure` |
| **Remove correction** | `date` | None | `Removal` | `StoreFailure` |
| **List corrections** | `DateBounds` | None | `Vec<ManualCorrection>` (ascending) | `InvertedRange`, `StoreFailure` |
| **Add holiday** | `date` | None | `Ack` (idempotent) | `StoreFailure` |
| **Remove holiday** | `date` | None | `Removal` | `StoreFailure` |
| **List holidays** | None | None | `Vec<Holiday>` (ascending) | `StoreFailure` |
| **Backup** | `Option<ResolvedDirectory>` (resolved vs `WorkingDir`) | `CapturedInstant` | `BackupArtifact { path, number }` | `BackupFailure<C>` |

### 4.2 Concept-Named Error Hierarchy
Rather than using a catch-all `ValueError` (which allows impossible error-channel pairs like reporting `QuotaOutOfRange` on a stored holiday), the model defines **concept-specific leaf errors** composed into **channel-specific aggregates**:

#### Leaf Errors
* `InvalidDomainNameV1 { Empty, EmptyLabel { index } }` (version-specific; reached only via `InvalidOfficePatternV1`)
* `InvalidDetectionSettings::V1(InvalidSettingsV1)`
* `UnknownMatchingRulesVersion(u32)`
* `QuotaOutOfRange(i64)` & `ThresholdNotPositive(i64)`
* `OffsetOutOfRange(i32)`
* `InvalidDate { given: String, reason: NotACalendarDate | OutOfSupportedRange }`
* `UnresolvableDirectory` (pure resolution failure; post-resolution I/O errors become `StoreFailure` or `BackupFailure`):
  * `ProfileUnknown { role: DirectoryRole, rest: PathBuf }`
  * `BaseUnknown { role: DirectoryRole, base: RelativeBase, rest: PathBuf }`
  * `MalformedReference { role: DirectoryRole, given: String }`
* `RecordRef`: `Observation { key: String } | Correction { key: String } | Holiday { key: String } | BackupSequence` (keys are unvalidated raw text because the key itself may be corrupt)
* `InvertedRange { first, last }`, `InvalidObservationNumber`, `InvalidBackupSequenceNumber`, `OfficeExceedsTotal`, `InvalidCorrectionReason`, and `InvalidObservation`

#### Aggregate Error Types
* **`InvalidConfiguration { document, setting, violation }`** — wraps `Quota`, `Threshold`, `Detection`, `Directory`, `Unrecognized`, `Missing`, or `Malformed { detail }`.
* **`ConfigDocumentUnavailable<C> { path, cause: Option<C> }`** — `cause` is `None` when the file is missing.
* **`InvalidOperationInput { argument, violation }`** — wraps `Date`, `Range`, `Status`, `Reason`, or `Directory`.
* **`InvalidStoredValue { record: RecordRef, violation }`** — wraps `Observation`, `Correction`, `Holiday`, or `BackupSequence` record violations.
* **`UnresolvableOffset { TzVariableSet { value }, RulesUnresolvable { name: Option<TimezoneName> } }`** — enforces refusal when `TZ` is set or OS timezone rules fail (`§8`).
* **`InspectionFailure { step, os_code }`** — stored evidence for `Sample`; potential failure for `Diagnose`.
* **`StoreFailure<C>`** — `Inaccessible`, `NotRollcall`, `IncompatibleStructure`, `Contention`, `LiveModeSwitchFailed`, `Damaged`, `WriteFailed`, or `Invalid { path, InvalidStoredValue }`.
* **`BackupFailure<C>`** — four distinct shapes matching `§9.4` (see Section 3.2).
* **`OperationFailure<C>`** — top-level sum of all failure aggregates above. Program defects panic (`§14.5`).

#### Generic I/O Cause Parameter (`<C>`)
I/O-bound errors are parameterized over a single program-wide cause sum type `C` (e.g., `Cause { Store(..), File(..) }`) under three strict rules:
1. All domain-required facts (file paths, sequence numbers, failure steps, existence of a second failure) live in explicit domain fields, never buried inside `C`.
2. Distinct semantic outcomes (such as `DestinationExists` vs. `CopyFailed`) are separated into distinct enum variants before wrapping `C`; domain logic never inspects `C`.
3. Dual-failure states preserve both causes explicitly (`CopyFailedFileRemains { copy_cause: C, removal_cause: C }`).

---

## 5. System Invariants & Temporal Rules

### 5.1 Complete Invariant Specification
*(Scope: **V** = Single Value, **E** = Single Entity, **X** = Cross-Entity. "Decode" indicates invariants re-checked on database read under `§9.2.4`.)*

| ID | Invariant Predicate | Scope | Source | Enforced By | Violation Result |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **I1** | Provenance adapter and candidate indices are within snapshot bounds | E | §2.4 | Validating constructor + decode | `InvalidObservation::ProvenanceOutOfRange` |
| **I2** | Provenance suffix value and source match the indexed snapshot slot | E | §2.4 | Validating constructor + decode | `ProvenanceMismatch` |
| **I3** | `Provenance.pattern` equals one of `profile.pattern_texts()` | E | §2.4 | Validating constructor + decode | `PatternNotInProfile` |
| **I4** | `classify(profile, snapshot) == outcome` under `profile.version()` | E | §6.3, SC-1 | Recording constructor computes; decode re-runs | `NotReproducible` |
| **I5** | `Office` $\iff$ `Provenance` present; `Failed` $\implies$ `NonOffice` | E | §6.3 | Type system (`Verdict` is never stored) | Unrepresentable |
| **I6** | Observation numbers are unique, positive, and increase in ingestion order | X | §2.4 | Store constraint + `NonZeroU64` | Store failure |
| **I7** | No observation is modified or deleted | X | §9.2.1 | Store constraint | Evidence loss |
| **I8** | $\le 1$ correction per date; $\le 1$ holiday per date | X | §2.5, §5.3 | Store uniqueness constraint | Duplicate assessment |
| **I9** | Backup numbers strictly increase; none reissued except across a restore | X | §9.4, SC-5 | Store durable commit | Number collision |
| **I10** | Every pattern in a profile is valid under that profile's version | V | §2.4 | Private constructors + `ProfileV1::parse` + decode | `InvalidSettingsV1::Pattern` |
| **I11** | Pattern list has $\ge 1$ entry; admitted sources are non-empty | V | §11.1 | Non-empty wrapper + 3-variant enum + decode | `EmptyPatternList` / `NoAdmittedSources` |
| **I12** | `0 <= quota <= 92` and `threshold >= 1` | V | §11.1 | Bounded integer constructors | `QuotaOutOfRange` / `ThresholdNotPositive` |
| **I13** | Stored version number is implemented; profile variant determines version | V | §6.4, R-4 | Closed enum + `TryFrom<u32>` + decode | `UnknownMatchingRulesVersion(n)` |
| **I14** | `UtcOffset` within valid bound (`O3`), in whole seconds | V | §2.3, F14 | Type constructor + decode | `OffsetOutOfRange` |
| **I15** | `DateRange.first <= DateRange.last` | V | §5.2, §5.3 | Validating constructor | `InvertedRange` |
| **I16** | `DayCounts.office <= DayCounts.total` | V | §2.5 | Guaranteed by `tally`; checked by `DayCounts::new` | `OfficeExceedsTotal` |
| **I17** | Daily history has exactly one `DayReport` per date in range, ascending | E | §5.2 | Computed query output | Defect |
| **I18** | `QuarterSummary` bounds, `in_person <= days(q) <= 92`, `still_required = max(0, quota - in_person)` | E | §5.2 | Computed query output | Defect |
| **I19** | `Diagnose` outcome equals what `Sample` would store (`SC-2`) | E | §5.1 | Single shared `classify` function | Defect |
| **I20** | Artifact filename = $f(\text{number}, \text{captured instant in UTC})$ | V | §8 | Constructor | Defect |
| **I21** | `Configuration` profile version = `MatchingRulesVersion::CURRENT` | E | §6.3 | `Configuration` accepts `DetectionSettingsText`, never a built profile | Unrepresentable |
| **I22** | `DetectionProfile::parse(p.version(), &p.to_settings_text()) == Ok(p)` | V | §6.4, §2.4 | Per-version encoder + round-trip tests | Decode failure / data drift |

### 5.2 Temporal Semantics
* **Valid Time & Transaction Order:** Valid time is the `CapturedInstant`; transaction order is the `ObservationNumber`. Corrections and holidays record only current state (`F11`).
* **Storage Matrix:**
  * *Stored:* Captured instant (at full clock resolution), fixed UTC offset (in seconds), correction dates, holiday dates, and observation numbers.
  * *Derived:* Observation local date, quarter boundaries, and weekday/weekend status.
  * *Transient / Filename Only:* `TimezoneName` (`Diagnose` display only), invocation local date (never stored), and UTC artifact creation timestamp (encoded in backup filename only).

---

## 6. Design Trade-Offs, Findings & Open Questions

### 6.1 Architectural Trade-Offs
* **Exhaustive Enums over `#[non_exhaustive]` (`Q4`):** Wildcard match arms in versioned classification logic would silently accept future variants, violating `R-4` and `§6.4`. Closed enums force explicit compile-time updates at every decision site when a new version or suffix source is added.
* **Exact `Eq` vs. Semantic Matching on `DomainNameV1`:** `DomainNameV1` implements `Eq` on exact text to satisfy provenance auditing (`§2.4`), while case-insensitive domain matching is handled by a dedicated V1 matching function.
* **Entity Equality on `Observation`:** `Observation` implements `Eq` solely by `ObservationNumber`, because two identical network snapshots captured sequentially are distinct historical observations (`§9.2.1`).
* **Strongest Reviewer Objection (Decode-Time `I4`):** Re-running `classify` on store decode requires keeping every historical rule implementation forever and turns an unversioned bug fix into an unreadable store. However, `§6.4` and `R-4` explicitly mandate refusing silent reclassification (`§3.3` principle 5), and reporting queries bypass this overhead via `ObservationSummary` (`F17`). If decode latency becomes prohibitive (estimated at $\sim 4 \times 10^6$ comparisons per quarter for 3 patterns), decode can fall back to structural checks (`I1–I3`) backed by golden `SC-1` tests.

### 6.2 Specification Findings & Gaps (`F1–F17`)
* **F1 (Permissive V1 Domain Names):** V1 domain names only forbid empty labels and dots; wildcard (`*`) and whitespace bans apply solely to *patterns*. Thus, an adapter suffix like `a b.corp.example` matches `*.corp.example`.
* **F5 (Unattainable Quotas):** Valid quotas span `0..=92`, while Q1/Q2 have 90–91 days, meaning quotas of 91–92 can be mathematically unreachable (`still_required > days_left`).
* **F8, F11, F13, F14 (Clarifications):** Observations omit timezone names intentionally (local date uses stored offset); corrections/holidays lack recording timestamps; `BackupSequence` is `None` prior to the first backup; stored offsets must be validated at decode.
* **Owner Decisions Required (`F6, F7, F9, F10, F12`):**
  * **F6:** Undefined whether `Diagnose` reports "matches" for non-admitted candidates or candidates on excluded adapters.
  * **F7:** Exact structure of `Sample` output following an inspection failure beyond "reports the failure."
  * **F9:** Whether removing a non-existent correction or holiday (`NotPresent`) is treated as a success or failure.
  * **F10:** Whether an empty string for `CorrectionReason` is normalized to `None`, kept as empty, or rejected.
  * **F12:** Whether an empty string is valid for an `AdapterExclusion` (since OS adapter names may be empty).

### 6.3 Evolution Risks
1. **Adding `MatchingRulesVersion::V2`:** Add `ProfileV2`, `InvalidSettingsV2`, and `V2` variants to `MatchingRulesVersion`, `DetectionProfile`, and `InvalidDetectionSettings`; update `CURRENT` to `V2`; keep `V1` frozen for historical store records.
2. **Adding a `SuffixSource` Variant:** Compiler errors on the closed enum will force V1 to explicitly reject the new source (`"never admitted"`), while V2 can adopt a non-empty set representation.
3. **Other Evolutions:** Adding `InspectionStep` variants is safe (renaming/removing breaks decode); `Restore` advances `BackupSequence` to $\max(\text{store}, \text{artifact})$; an `Audit` operation would consume full `ObservationContent` across an alternative profile; purge operations break `I7` safely because contiguous observation numbers are never assumed.

### 6.4 Open Questions (`O1–O14`) & Out-of-Scope Boundaries

| ID | Open Question | Candidate Options / Recommendations |
| :--- | :--- | :--- |
| **O1** | Ill-formed UTF-16 OS text (`F1`) | UTF-16 units vs. `OsString`. *Recommended:* treat ill-formed suffixes as malformed. |
| **O2** | "Whitespace" definition in V1 patterns | Unicode `White_Space` vs. ASCII-only whitespace. |
| **O3** | `UtcOffset` valid range | `±18:00`, `±25:59:59`, or host OS rules. |
| **O4** | Empty adapter exclusion text (`F12`) | Reject vs. accept. |
| **O5** | Empty correction reason (`F10`) | Normalize to `None`, reject, or keep. |
| **O6** | Backup artifact name format and timestamp precision | Unspecified in proposal. |
| **O7** | IPv4 ordering/duplicates; position index base; duplicate patterns | Unspecified in proposal. |
| **O8** | Whether `ObservationSummary` projections are re-checked on read | Unspecified in proposal. |
| **O9** | Date text syntax and default date for `Quarter summary` | Deferred to CLI design (`§19`). |
| **O10** | `Diagnose` failure status; `Sample` counts post-failure; non-admitted match reporting | *Recommended:* compute counts even after inspection failure. |
| **O11** | Whether `NotPresent` on remove operations is success or failure (`F9`) | Unspecified in proposal. |
| **O12** | `InspectionStep` enum values and OS error code width | `u32` inferred for OS code. |
| **O13** | Serialized wire/storage format of `DetectionSettingsText` | Outside scope (database engineering). |
| **O14** | Ill-formed or empty OS timezone name (`DM4`) | *Recommended:* replace invalid sequences with `U+FFFD` (display-only, never stored). |

**Explicitly Out of Scope:** Physical database schema/layout, storage engine identity markers, Rust module/crate hierarchy, CLI exit codes/formatting, date-time library selection (`jiff` types `Timestamp`, `tz::Offset`, and `civil::Date` are noted as an uncompiled mapping), and test suite implementation (`SC-1`–`SC-3`, `I1`–`I22`).

---

## Appendix: Revision History

* **Revision 4:** Resolved `DQ1` and `DQ2`. Moved `DomainNameV1` and suffix interpretation (`interpret_suffix_v1`) into V1 matching rules (`§2.1`, `§3`, `§6.1`, `§6.4`, `§6.7`), added `DetectionProfile::to_settings_text`, and introduced round-trip invariant `I22`.
* **Revision 3:** Resolved `Q1–Q5`. Removed `#[non_exhaustive]` from core enums (`§6.1`, `§6.6`), unified `UnresolvableDirectory` and `RecordRef` (`§6.4`), and established the three conditions for a single program-wide cause sum type `C`.
* **Revision 2:** Applied `DM1–DM6`. Introduced `TimezoneName`, `DayCounts::new`, `tally`, per-version `InvalidDetectionSettings`, and `BackupFailure<C>`; replaced catch-all `ValueError` with concept-named leaf and aggregate errors (`§6.4`).
* **Revision 1:** Resolved self-contradiction in `F2` by nesting all validated detection types inside the version-tagged `DetectionProfile` enum (`§6.7`) and adding invariant `I21`.