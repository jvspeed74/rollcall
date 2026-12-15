#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_core::detection::profile::DetectionProfile;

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
