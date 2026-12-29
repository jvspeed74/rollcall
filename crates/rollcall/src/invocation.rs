use std::fs;

use rollcall_config::Configuration;
use rollcall_config::paths::{ConfigDocument, PathError, ProfileDirectory};

use crate::Report;
use crate::cli::{Cli, OperationRequest};
use crate::environment::HostEnvironment;
use crate::error::InvocationError;
use crate::ops::evidence;
use crate::sources::{Clock, NetworkSource};

/// Performs the operation that `cli` requests.
///
/// The clock, the network, and the store are not touched until the environment, the configuration
/// document, and the operation's own arguments have all been accepted.
pub(crate) fn invoke(
    cli: Cli,
    environment: &HostEnvironment,
    clock: impl Clock,
    network: impl NetworkSource,
) -> Result<Report, InvocationError> {
    if environment.tz_set {
        return Err(InvocationError::TzSet);
    }
    let document =
        locate_document(cli.config.as_deref(), environment).map_err(InvocationError::ConfigPath)?;
    let configuration = load_configuration(&document, environment.profile_directory().as_ref())?;

    match cli.command.into_request(environment)? {
        OperationRequest::Diagnose => {
            evidence::diagnose(clock, network, configuration.detection()).map(Report::Diagnose)
        }
        OperationRequest::Sample
        | OperationRequest::QuarterSummary(_)
        | OperationRequest::DailyHistory(_)
        | OperationRequest::SetOverride(..)
        | OperationRequest::RemoveOverride(_)
        | OperationRequest::ListOverrides(_)
        | OperationRequest::AddHoliday(_)
        | OperationRequest::RemoveHoliday(_)
        | OperationRequest::ListHolidays
        | OperationRequest::Backup(_) => todo!(),
    }
}

/// Returns the document that `argument` names or, without one, the default document beside the
/// executable.
fn locate_document(
    argument: Option<&str>,
    environment: &HostEnvironment,
) -> Result<ConfigDocument, PathError> {
    match argument {
        Some(text) => ConfigDocument::resolve(
            &text.parse()?,
            || environment.working_directory(),
            environment.profile_directory().as_ref(),
        ),
        None => environment
            .executable_directory()
            .map(|directory| ConfigDocument::beside_executable(&directory)),
    }
}

fn load_configuration(
    document: &ConfigDocument,
    profile_dir: Option<&ProfileDirectory>,
) -> Result<Configuration, InvocationError> {
    let path = document.as_path();
    let text = fs::read_to_string(path).map_err(|source| InvocationError::ConfigDocument {
        path: path.to_owned(),
        source,
    })?;
    Configuration::parse(&text, &document.directory(), profile_dir).map_err(|source| {
        InvocationError::Config {
            path: path.to_owned(),
            source,
        }
    })
}
