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

/// What one invocation reads from the host in order to judge its network: the captured instant,
/// and the inspection made after it.
///
/// A failed inspection is part of the reading, not an error, because the operations treat it
/// differently: diagnose reports it, and sample stores it first.
struct HostReading {
    clock: ClockReading,
    inspection: Inspection,
}

impl HostReading {
    /// Captures the instant, then inspects the network.
    ///
    /// # Errors
    ///
    /// Returns [`ClockError`] if the clock gives no reading. The network is then not inspected.
    fn take(clock: impl Clock, network: impl NetworkSource) -> Result<Self, ClockError> {
        let clock = clock.capture()?;
        let inspection = network.inspect();
        Ok(Self { clock, inspection })
    }
}

/// Classifies one reading of the host under `profile`.
///
/// # Errors
///
/// Returns [`InvocationError::Clock`] if the clock gives no reading, and
/// [`InvocationError::DiagnoseInspectionFailed`] if the inspection fails.
pub(crate) fn diagnose(
    clock: impl Clock,
    network: impl NetworkSource,
    profile: &DetectionProfile,
) -> Result<DiagnoseReport, InvocationError> {
    let HostReading { clock, inspection } = HostReading::take(clock, network)?;
    match inspection {
        Inspection::Completed(snapshot) => {
            Ok(DiagnoseReport::assemble(clock, snapshot, profile.clone()))
        }
        Inspection::Failed(failure) => Err(InvocationError::DiagnoseInspectionFailed { failure }),
    }
}

#[expect(dead_code, unused_variables, reason = "scaffold")]
pub(crate) fn sample(
    store: &mut Store,
    observation: &NewObservation,
    threshold: DailyThreshold,
) -> Result<Report, InvocationError> {
    todo!()
}
