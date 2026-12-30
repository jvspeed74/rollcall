use std::io;
use std::path::PathBuf;

use rollcall_config::ConfigError;
use rollcall_config::paths::PathError;
use rollcall_core::calendar::{InvertedRangeError, ParseDateError, ParseQuarterError};
use rollcall_core::time::LocalDateOutOfRangeError;
use rollcall_declarations::InvertedBoundsError;
use rollcall_detection::observation::ObservationNumber;
use rollcall_detection::snapshot::InspectionFailure;
use rollcall_persistence::{BackupError, StoreError};

/// Why [`Clock::capture`](crate::Clock::capture) returned no reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ClockError {
    #[error("the host's timezone rules cannot be resolved")]
    UnresolvableTimezone,
    #[error(transparent)]
    LocalDateOutOfRange(#[from] LocalDateOutOfRangeError),
}

/// Why a date, a quarter, or a range supplied with the invocation was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    #[error(transparent)]
    ParseDate(#[from] ParseDateError),
    #[error(transparent)]
    ParseQuarter(#[from] ParseQuarterError),
    #[error(transparent)]
    InvertedRange(#[from] InvertedRangeError),
    #[error(transparent)]
    InvertedBounds(#[from] InvertedBoundsError),
}

#[derive(Debug, thiserror::Error)]
pub enum InvocationError {
    #[error("cannot read the working directory")]
    WorkingDirectory(#[source] io::Error),
    #[error("cannot find the directory of the executable")]
    ExecutableDirectory(#[source] io::Error),
    #[error(transparent)]
    Usage(#[from] clap::Error),
    #[error("cannot read the configuration document {}", path.display())]
    ConfigDocument {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid configuration document {}", path.display())]
    Config {
        path: PathBuf,
        #[source]
        source: ConfigError,
    },
    /// The `--destination` path does not parse or does not resolve. If the path is relative and the
    /// working directory cannot serve as a base, the source is [`PathError::UnusableBase`], which
    /// holds that directory and not the path.
    #[error("the path given with `--destination` is rejected")]
    DestinationPath(#[source] PathError),
    /// The `--config` path does not parse or does not resolve to a file location, and no file has
    /// been read. The source can name the working directory, as for
    /// [`DestinationPath`](Self::DestinationPath).
    #[error("the path given with `--config` is rejected")]
    ConfigPath(#[source] PathError),
    /// No `--config` was given, and the directory of the executable cannot serve as a base.
    #[error("cannot locate the default configuration document")]
    DefaultConfigPath(#[source] PathError),
    #[error(transparent)]
    Input(#[from] InputError),
    #[error(transparent)]
    Clock(#[from] ClockError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Backup(#[from] BackupError),
    #[error("the TZ environment variable is set; remove it")]
    TzSet,
    #[error(
        "the diagnosis failed at inspection step {}{}",
        failure.step(),
        failure.os_error().map_or_else(String::new, |code| format!(" with operating-system error {}", code.get()))
    )]
    DiagnoseInspectionFailed { failure: InspectionFailure },
    #[error(
        "the sample was stored as observation {} but its inspection failed at step {}{}",
        observation.get(),
        failure.step(),
        failure.os_error().map_or_else(String::new, |code| format!(" with operating-system error {}", code.get()))
    )]
    SampleInspectionFailed {
        observation: ObservationNumber,
        failure: InspectionFailure,
    },
}
