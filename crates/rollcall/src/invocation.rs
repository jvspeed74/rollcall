//! The stage order of the technical proposal, Section 10.2.

#![expect(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use crate::Report;
use crate::cli::Cli;
use crate::environment::HostEnvironment;
use crate::error::InvocationError;
use crate::sources::{Clock, NetworkSource};

pub fn invoke(
    cli: Cli,
    environment: &HostEnvironment,
    clock: &dyn Clock,
    network: &mut dyn NetworkSource,
) -> Result<Report, InvocationError> {
    todo!()
}
