#![expect(unused_variables, reason = "scaffold")]

use std::fmt;
use std::io;
use std::num::NonZeroI32;
use std::path::PathBuf;
use std::time::Duration;

use rollcall_backup::BackupSequenceNumber;
use rollcall_core::calendar::ParseDateError;
use rollcall_core::time::LocalDateOutOfRangeError;
use rollcall_declarations::EmptyReason;
use rollcall_detection::observation::{
    InvalidObservationNumber, InvalidStoredObservation, LocalDateMismatch,
};
use rollcall_detection::profile::{EmptyExclusionError, NoSourcesError, PatternListError};
use rollcall_detection::rules::UnknownRulesVersion;
use rollcall_detection::snapshot::InvalidInspectionStep;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("cannot open {}: engine code {code}", file.display())]
    Open {
        file: PathBuf,
        code: EngineCode,
        message: Option<String>,
    },
    #[error("{} is not a rollcall store: {found}", file.display())]
    NotARollcallStore { file: PathBuf, found: ForeignFile },
    #[error("{} has an incompatible structure: {mismatch}", file.display())]
    IncompatibleStructure {
        file: PathBuf,
        mismatch: StructureMismatch,
    },
    #[error("{} stayed busy during the switch into live mode for {deadline:?}", file.display())]
    LiveModeBusy { file: PathBuf, deadline: Duration },
    #[error("{} reports journal mode {journal_mode} after the switch into live mode", file.display())]
    LiveModeUnavailable { file: PathBuf, journal_mode: String },
    #[error("{} stayed locked for {deadline:?}", file.display())]
    Contention { file: PathBuf, deadline: Duration },
    #[error("{} holds an invalid value in {record}", file.display())]
    InvalidStoredValue {
        file: PathBuf,
        record: StoredRecord,
        #[source]
        cause: ValueDefect,
    },
    #[error("engine failure on {}: code {code}", file.display())]
    Engine {
        file: PathBuf,
        code: EngineCode,
        message: Option<String>,
    },
    #[error("cannot {action} {}", path.display())]
    Io {
        path: PathBuf,
        action: FileAction,
        #[source]
        source: io::Error,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("the backup reservation was not confirmed")]
    ReservationNotConfirmed {
        #[source]
        cause: Box<StoreError>,
    },
    #[error("the backup sequence in {} is exhausted", file.display())]
    SequenceExhausted { file: PathBuf },
    #[error("backup {} already exists at {}", sequence.get(), path.display())]
    DestinationExists {
        path: PathBuf,
        sequence: BackupSequenceNumber,
    },
    #[error("cannot create backup {} at {}", sequence.get(), path.display())]
    CreateFailed {
        path: PathBuf,
        sequence: BackupSequenceNumber,
        #[source]
        source: io::Error,
    },
    #[error("copy for backup {} to {} failed", sequence.get(), path.display())]
    CopyFailed {
        path: PathBuf,
        sequence: BackupSequenceNumber,
        #[source]
        cause: CopyFailure,
    },
    #[error(
        "copy for backup {} to {} failed and its removal failed: {removal}",
        sequence.get(),
        path.display()
    )]
    CopyAndRemovalFailed {
        path: PathBuf,
        sequence: BackupSequenceNumber,
        #[source]
        copy: CopyFailure,
        removal: io::Error,
    },
    #[error("backup {} at {} was not confirmed as the created file", sequence.get(), path.display())]
    ArtifactUnconfirmed {
        path: PathBuf,
        sequence: BackupSequenceNumber,
        #[source]
        cause: UnconfirmedArtifact,
    },
    #[error("the store did not close after backup {} at {}", sequence.get(), path.display())]
    StoreNotClosed {
        path: PathBuf,
        sequence: BackupSequenceNumber,
        #[source]
        cause: Box<StoreError>,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum UnconfirmedArtifact {
    #[error("the header cannot be read")]
    Unreadable(#[source] io::Error),
    #[error("the file has no sqlite header")]
    NoSqliteHeader,
    #[error("application id {0:#010x} is not rollcall's")]
    ApplicationId(u32),
    #[error("the header gives {header} bytes and the file has {file}")]
    Length { header: u64, file: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CopyFailure {
    #[error("engine code {code}")]
    Engine {
        code: EngineCode,
        message: Option<String>,
    },
    #[error("the integrity check reported {reported}")]
    IntegrityCheck { reported: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForeignFile {
    TooShort { length: u64 },
    NoSqliteHeader,
    ApplicationId(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureMismatch {
    UserVersion { found: i32 },
    Encoding { found: String },
    Schema,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction {
    CreateDirectory,
    ReadHeader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineCode(NonZeroI32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredText(Box<[u8]>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredRecord {
    ManualOverride {
        date: StoredText,
        attribute: OverrideAttribute,
    },
    Holiday {
        date: StoredText,
    },
    Observation {
        number: i64,
        attribute: ObservationAttribute,
    },
    Profile {
        id: i64,
        attribute: ProfileAttribute,
    },
    Snapshot {
        id: i64,
    },
    BackupReservation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideAttribute {
    Date,
    Status,
    Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationAttribute {
    Number,
    CapturedInstant,
    LocalDate,
    Evidence,
    MatchedPositions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileAttribute {
    RulesVersion,
    AdmittedSources,
    Patterns,
    Exclusions,
    ContentKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotDefect {
    #[error("format byte {found:#04x} is not 0x01")]
    UnknownFormat { found: u8 },
    #[error("a varint is not of minimal length")]
    NonMinimalVarint,
    #[error("source byte {found:#04x} is neither 0x01 nor 0x02")]
    UnknownSourceByte { found: u8 },
    #[error("a varint exceeds u32::MAX or 5 bytes")]
    VarintOverflow,
    #[error("the input ends inside a field")]
    Truncated,
    #[error("bytes follow the last adapter")]
    TrailingBytes,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValueDefect {
    #[error("the stored text is not UTF-8")]
    NotUtf8,
    #[error(transparent)]
    Date(#[from] ParseDateError),
    #[error("`{0}` is outside the domain of its column")]
    TextOutOfDomain(String),
    #[error(transparent)]
    EmptyReason(#[from] EmptyReason),
    #[error(transparent)]
    EmptyExclusion(#[from] EmptyExclusionError),
    #[error(transparent)]
    LocalDate(#[from] LocalDateMismatch),
    #[error(transparent)]
    LocalDateOutOfRange(#[from] LocalDateOutOfRangeError),
    #[error(transparent)]
    RulesVersion(#[from] UnknownRulesVersion),
    #[error(transparent)]
    Patterns(#[from] PatternListError),
    #[error(transparent)]
    AdmittedSources(#[from] NoSourcesError),
    #[error(transparent)]
    ObservationNumber(#[from] InvalidObservationNumber),
    #[error(transparent)]
    InspectionStep(#[from] InvalidInspectionStep),
    #[error("{0} is outside the domain of its column")]
    IntegerOutOfDomain(i64),
    #[error("the snapshot encoding is malformed: {0}")]
    SnapshotEncoding(#[from] SnapshotDefect),
    #[error("the stored content key disagrees with the profile rows")]
    ContentKeyMismatch,
    #[error(transparent)]
    Observation(#[from] InvalidStoredObservation),
}

impl EngineCode {
    #[must_use]
    pub fn get(self) -> i32 {
        self.0.get()
    }
}

impl fmt::Display for EngineCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.get())
    }
}

impl fmt::Display for StoredText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl fmt::Display for ForeignFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl fmt::Display for StructureMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl fmt::Display for FileAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl fmt::Display for StoredRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
