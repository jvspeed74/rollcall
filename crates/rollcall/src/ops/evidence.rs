#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_core::attendance::policy::DailyThreshold;
use rollcall_core::detection::profile::DetectionProfile;
use rollcall_core::observation::NewObservation;
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;
use crate::sources::{Clock, NetworkSource};

pub(crate) fn diagnose(
    clock: &dyn Clock,
    network: &mut dyn NetworkSource,
    profile: &DetectionProfile,
) -> Result<Report, InvocationError> {
    todo!()
}

pub(crate) fn observe(
    clock: &dyn Clock,
    network: &mut dyn NetworkSource,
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
