mod cli;
mod environment;
mod error;
mod invocation;
mod ops;
mod present;
mod sources;

use std::ffi::OsString;

use rollcall_core::report::{
    BackupReport, CorrectionList, DailyHistory, DiagnoseReport, HolidayList, QuarterSummary,
    SampleReport,
};
use rollcall_persistence::Removal;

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
    CorrectionSet,
    CorrectionRemoval(Removal),
    CorrectionListing(CorrectionList),
    HolidayAdded,
    HolidayRemoval(Removal),
    HolidayListing(HolidayList),
    Diagnose(DiagnoseReport),
    Sample(SampleReport),
    QuarterSummary(QuarterSummary),
    DailyHistory(DailyHistory),
    Backup(BackupReport),
}

#[expect(unused_variables, reason = "scaffold")]
pub fn run(
    args: &[OsString],
    environment: &HostEnvironment,
    clock: &dyn Clock,
    network: &mut dyn NetworkSource,
) -> Outcome {
    todo!()
}
