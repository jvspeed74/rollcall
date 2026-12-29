mod cli;
mod environment;
mod error;
mod invocation;
mod ops;
mod present;
mod sources;

use std::ffi::OsString;

use clap::Parser;
use rollcall_persistence::Removal;
use rollcall_report::{
    BackupReport, DailyHistory, DiagnoseReport, HolidayList, OverrideList, QuarterSummary,
    SampleReport,
};

use cli::Cli;
pub use environment::HostEnvironment;
pub use error::{ClockError, InvocationError};
pub use present::present;
#[cfg(windows)]
pub use sources::SystemNetwork;
pub use sources::{Clock, NetworkSource, SystemClock};

#[derive(Debug)]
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

/// Performs the operation that `args` requests and returns its result or its failure.
///
/// `args` begins with the program's name. A request for help or the version is a result, not a
/// failure.
pub fn run(
    args: &[OsString],
    environment: &HostEnvironment,
    clock: impl Clock,
    network: impl NetworkSource,
) -> Outcome {
    let result = match Cli::try_parse_from(args) {
        Ok(cli) => invocation::invoke(cli, environment, clock, network),
        Err(error) if error.use_stderr() => Err(InvocationError::Usage(error)),
        Err(help_or_version) => Ok(Report::HelpOrVersion(help_or_version)),
    };
    Outcome { result }
}
