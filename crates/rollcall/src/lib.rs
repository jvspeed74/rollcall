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

pub fn run(
    args: &[OsString],
    environment: &HostEnvironment,
    clock: impl Clock,
    network: impl NetworkSource,
) -> Outcome {
    let result = match Cli::try_parse_from(args) {
        Ok(cli) => cli
            .into_request()
            .map_err(InvocationError::from)
            .and_then(|request| request.perform(environment, clock, network)),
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
