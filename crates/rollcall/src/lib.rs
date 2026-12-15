//! The invocation shell: it takes the request, orders the work, and presents the outcome.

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

/// The result of one invocation, before presentation.
#[derive(Debug)]
pub struct Outcome {
    pub result: Result<Report, InvocationError>,
}

/// What a successful operation returns. Each later slice adds its variants.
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

/// Performs the one operation that `args` names. `args` starts with the program name.
#[expect(unused_variables, reason = "scaffold")]
pub fn run(
    args: &[OsString],
    environment: &HostEnvironment,
    clock: &dyn Clock,
    network: &mut dyn NetworkSource,
) -> Outcome {
    todo!()
}
