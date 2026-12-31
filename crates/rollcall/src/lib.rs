mod cli;
mod environment;
mod error;
mod invocation;
mod ops;
mod present;
mod sources;

use std::ffi::OsString;

use clap::Parser;
use clap::error::ErrorKind;
use rollcall_persistence::Removal;
use rollcall_report::{
    BackupReport, DailyHistory, DiagnoseReport, HolidayList, OverrideList, QuarterSummary,
    SampleReport,
};

use cli::Cli;
pub use environment::HostEnvironment;
pub use error::{ClockError, InputError, InvocationError};
pub use present::present;
#[cfg(windows)]
pub use sources::SystemNetwork;
pub use sources::{ClockSource, NetworkSource, SystemClock};

#[derive(Debug)]
#[must_use = "nothing is printed until `present` is called"]
pub struct Outcome {
    pub result: Result<Report, InvocationError>,
}

#[derive(Debug)]
pub enum Report {
    HelpOrVersion(clap::Error),
    OverrideSet,
    OverrideRemoval(Removal),
    OverrideListing(OverrideList),
    HolidayAdded,
    HolidayRemoval(Removal),
    HolidayListing(HolidayList),
    Diagnose(DiagnoseReport),
    Sample(SampleReport),
    QuarterSummary(QuarterSummary),
    DailyHistory(DailyHistory),
    Backup(BackupReport),
}

/// Runs one command line and returns its report or its failure.
///
/// `args` starts with the program name, as [`std::env::args_os`] does. Asking for help or the
/// version gives [`Report::HelpOrVersion`] whatever `environment` holds, but the help that answers
/// a missing subcommand is an [`InvocationError::Usage`] failure. Nothing is printed and the
/// process does not exit: pass the [`Outcome`] to [`present()`].
///
/// Other command lines are checked in this order, and the first check that fails decides the error:
///
/// 1. The command line, including its dates, quarter, and ranges:
///    [`Usage`](InvocationError::Usage) or [`Input`](InvocationError::Input).
/// 2. `TZ`, which must be unset: [`TzSet`](InvocationError::TzSet).
/// 3. The `--destination` path: [`DestinationPath`](InvocationError::DestinationPath).
/// 4. The `--config` path, or without one the location of the default document:
///    [`ConfigPath`](InvocationError::ConfigPath) or
///    [`DefaultConfigPath`](InvocationError::DefaultConfigPath).
/// 5. The configuration document, which is read from disk:
///    [`ConfigDocument`](InvocationError::ConfigDocument) or
///    [`Config`](InvocationError::Config).
///
/// `clock` and `network` are used only after every check passes, each at most once.
pub fn run(
    args: &[OsString],
    environment: &HostEnvironment,
    clock: impl ClockSource,
    network: impl NetworkSource,
) -> Outcome {
    let result = match Cli::try_parse_from(args) {
        Ok(cli) => cli
            .into_request()
            .map_err(InvocationError::from)
            .and_then(|request| request.execute(environment, clock, network)),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            Ok(Report::HelpOrVersion(error))
        }
        Err(error) => Err(InvocationError::Usage(error)),
    };
    Outcome { result }
}
