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
use crate::sources::{ClockSource, NetworkSource};

/// Reads the host once and reports how `profile` classifies what it found.
///
/// # Errors
///
/// Returns [`InvocationError::Clock`] if the clock cannot be read, and then leaves the network
/// unread. Returns [`InvocationError::DiagnoseInspectionFailed`] if the inspection fails.
pub(crate) fn diagnose(
    clock: impl ClockSource,
    network: impl NetworkSource,
    profile: &DetectionProfile,
) -> Result<DiagnoseReport, InvocationError> {
    let (clock_reading, inspection) = read_clock_then_network(clock, network)?;
    match inspection {
        Inspection::Completed(snapshot) => Ok(DiagnoseReport::assemble(
            clock_reading,
            snapshot,
            profile.clone(),
        )),
        Inspection::Failed(failure) => Err(InvocationError::DiagnoseInspectionFailed { failure }),
    }
}

/// Reads the clock, then inspects the network once.
///
/// The clock comes first, so that a failure to read it leaves the network unread. A failed
/// inspection is returned as a value, because diagnose reports it and sample stores it.
fn read_clock_then_network(
    clock: impl ClockSource,
    network: impl NetworkSource,
) -> Result<(ClockReading, Inspection), ClockError> {
    let clock_reading = clock.now()?;
    Ok((clock_reading, network.inspect()))
}

pub(crate) fn sample(
    store: &mut Store,
    observation: &NewObservation,
    threshold: DailyThreshold,
) -> Result<Report, InvocationError> {
    todo!()
}
