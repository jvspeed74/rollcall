#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_attendance::policy::DailyThreshold;
use rollcall_core::time::ClockReading;
use rollcall_detection::observation::NewObservation;
use rollcall_detection::profile::DetectionProfile;
use rollcall_detection::snapshot::Inspection;
use rollcall_persistence::Store;
use rollcall_report::DiagnoseReport;

use crate::Report;
use crate::error::{ClockError, InvocationError};
use crate::sources::{Clock, NetworkSource};

pub(crate) fn diagnose(
    clock: impl Clock,
    network: impl NetworkSource,
    profile: &DetectionProfile,
) -> Result<DiagnoseReport, InvocationError> {
    let (instant, inspection) = read_host(clock, network)?;
    match inspection {
        Inspection::Completed(snapshot) => {
            Ok(DiagnoseReport::assemble(instant, snapshot, profile.clone()))
        }
        Inspection::Failed(failure) => Err(InvocationError::DiagnoseInspectionFailed { failure }),
    }
}

/// Captures the instant, then inspects the network once.
///
/// This is the one reading that diagnose and sample both start from. The instant comes first, so
/// that unresolvable timezone rules fail before the network is read. A failed inspection is returned
/// as a value, because diagnose reports it and sample stores it.
fn read_host(
    clock: impl Clock,
    network: impl NetworkSource,
) -> Result<(ClockReading, Inspection), ClockError> {
    let instant = clock.capture()?;
    Ok((instant, network.inspect()))
}

pub(crate) fn sample(
    store: &mut Store,
    observation: &NewObservation,
    threshold: DailyThreshold,
) -> Result<Report, InvocationError> {
    todo!()
}
