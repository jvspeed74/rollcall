#![expect(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use rollcall_attendance::policy::DailyThreshold;
use rollcall_detection::observation::NewObservation;
use rollcall_detection::profile::DetectionProfile;
use rollcall_detection::snapshot::Inspection;
use rollcall_persistence::Store;
use rollcall_report::DiagnoseReport;

use crate::Report;
use crate::error::InvocationError;
use crate::sources::{Clock, NetworkSource};

pub(crate) fn diagnose(
    clock: impl Clock,
    network: impl NetworkSource,
    profile: &DetectionProfile,
) -> Result<DiagnoseReport, InvocationError> {
    // Capture first: unresolvable timezone rules must fail before the network is read.
    let reading = clock.capture()?;
    match network.inspect() {
        Inspection::Completed(snapshot) => {
            Ok(DiagnoseReport::assemble(reading, snapshot, profile.clone()))
        }
        Inspection::Failed(failure) => Err(InvocationError::DiagnoseInspectionFailed { failure }),
    }
}

pub(crate) fn observe(
    clock: impl Clock,
    network: impl NetworkSource,
    profile: &DetectionProfile,
) -> Result<NewObservation, InvocationError> {
    todo!()
}

pub(crate) fn sample(
    store: &mut Store,
    observation: &NewObservation,
    threshold: DailyThreshold,
) -> Result<Report, InvocationError> {
    todo!()
}
