use std::fs;

use rollcall_config::Configuration;
use rollcall_config::paths::{BackupDirectory, ConfigDocument, ProfileDirectory};
use rollcall_core::calendar::{CalendarDate, DateRange, Quarter};
use rollcall_declarations::{ManualOverride, OverrideBounds};

use crate::Report;
use crate::environment::HostEnvironment;
use crate::error::InvocationError;
use crate::ops;
use crate::sources::{ClockSource, NetworkSource};

/// What the caller asked for, before any of its paths is resolved.
#[derive(Debug)]
pub struct Request {
    /// The configuration document as the caller wrote it, or `None` for the default one.
    // FIXME: The name says configuration, but the value is the path of its document. Rename the
    // field to `config_path`, and delete this comment.
    pub config: Option<String>,
    pub operation: Operation<String>,
}

/// One operation with its inputs.
///
/// `Destination` is the backup destination: a `String` as the caller wrote it, or the
/// [`BackupDirectory`] it resolves to. Every other input is valid by its type.
#[derive(Debug)]
pub enum Operation<Destination> {
    Sample,
    Diagnose,
    QuarterSummary(Option<Quarter>),
    DailyHistory(DateRange),
    SetOverride(CalendarDate, ManualOverride),
    RemoveOverride(CalendarDate),
    ListOverrides(OverrideBounds),
    AddHoliday(CalendarDate),
    RemoveHoliday(CalendarDate),
    ListHolidays,
    Backup(Option<Destination>),
}

/// A request whose every input is valid, with the configuration it runs under.
///
/// Only [`Request::prepare`] builds one. It takes neither the clock nor the network, so no check it
/// makes depends on them, and [`Request::execute`] calls it before passing either to an operation.
///
/// Every operation's inputs are checked before the clock is read, and no operation checks its own.
/// A new input is checked in `Request::prepare` or by its type.
#[derive(Debug)]
struct PreparedRequest {
    operation: Operation<BackupDirectory>,
    configuration: Configuration,
}

impl Request {
    /// Prepares the request against `environment` and the configuration, then executes its
    /// operation.
    pub fn execute(
        self,
        environment: &HostEnvironment,
        clock: impl ClockSource,
        network: impl NetworkSource,
    ) -> Result<Report, InvocationError> {
        let PreparedRequest {
            operation,
            configuration,
        } = self.prepare(environment)?;
        match operation {
            Operation::Diagnose => {
                ops::evidence::diagnose(clock, network, configuration.detection())
                    .map(Report::Diagnose)
            }
            Operation::Sample
            | Operation::QuarterSummary(_)
            | Operation::DailyHistory(_)
            | Operation::SetOverride(..)
            | Operation::RemoveOverride(_)
            | Operation::ListOverrides(_)
            | Operation::AddHoliday(_)
            | Operation::RemoveHoliday(_)
            | Operation::ListHolidays
            | Operation::Backup(_) => todo!(),
        }
    }

    /// Refuses a set `TZ`, resolves the paths the caller wrote, then reads the configuration.
    ///
    /// The order decides which failure is reported when there are several. `--destination` is
    /// resolved before `--config`, and both before the document is read, so that what the caller
    /// wrote is reported before what the document says.
    fn prepare(self, environment: &HostEnvironment) -> Result<PreparedRequest, InvocationError> {
        if environment.tz_set {
            return Err(InvocationError::TzSet);
        }
        let profile_dir = environment.profile_directory();
        let working_dir = environment.working_directory();
        let operation = self
            .operation
            .try_map_destination(|text| {
                BackupDirectory::resolve_destination(
                    &text.parse()?,
                    working_dir.as_ref(),
                    profile_dir.as_ref(),
                )
            })
            .map_err(InvocationError::DestinationPath)?;
        let document = match self.config {
            Some(text) => text
                .parse()
                .and_then(|path| {
                    ConfigDocument::resolve(&path, working_dir.as_ref(), profile_dir.as_ref())
                })
                .map_err(InvocationError::ConfigPath)?,
            None => environment
                .executable_directory()
                .map(|directory| ConfigDocument::beside_executable(&directory))
                .map_err(InvocationError::DefaultConfigPath)?,
        };
        let configuration = read_configuration(&document, profile_dir.as_ref())?;
        Ok(PreparedRequest {
            operation,
            configuration,
        })
    }
}

impl<Destination> Operation<Destination> {
    fn try_map_destination<Resolved, E>(
        self,
        resolve: impl FnOnce(Destination) -> Result<Resolved, E>,
    ) -> Result<Operation<Resolved>, E> {
        Ok(match self {
            Self::Sample => Operation::Sample,
            Self::Diagnose => Operation::Diagnose,
            Self::QuarterSummary(quarter) => Operation::QuarterSummary(quarter),
            Self::DailyHistory(range) => Operation::DailyHistory(range),
            Self::SetOverride(date, manual_override) => {
                Operation::SetOverride(date, manual_override)
            }
            Self::RemoveOverride(date) => Operation::RemoveOverride(date),
            Self::ListOverrides(bounds) => Operation::ListOverrides(bounds),
            Self::AddHoliday(date) => Operation::AddHoliday(date),
            Self::RemoveHoliday(date) => Operation::RemoveHoliday(date),
            Self::ListHolidays => Operation::ListHolidays,
            Self::Backup(destination) => Operation::Backup(destination.map(resolve).transpose()?),
        })
    }
}

fn read_configuration(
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
