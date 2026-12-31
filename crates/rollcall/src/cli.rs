use clap::{Parser, Subcommand, ValueEnum};
use rollcall_core::calendar::{CalendarDate, DateRange, Quarter};
use rollcall_declarations::{DeclaredStatus, ManualOverride, OverrideBounds, OverrideReason};

use crate::error::InputError;
use crate::invocation::{Operation, Request};

#[derive(Debug, Parser)]
#[command(name = "rollcall", version)]
pub struct Cli {
    #[arg(long, value_name = "PATH", global = true)]
    pub config: Option<String>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Sample,
    Diagnose,
    Summary {
        #[arg(long, value_name = "Qn::YYYY")]
        quarter: Option<String>,
    },
    List {
        from: String,
        to: String,
    },
    #[command(subcommand)]
    Override(OverrideCommand),
    #[command(subcommand)]
    Holiday(HolidayCommand),
    Backup {
        #[arg(long, value_name = "DIRECTORY")]
        destination: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum OverrideCommand {
    Set {
        date: String,
        status: StatusArgument,
        #[arg(long, allow_hyphen_values = true)]
        reason: Option<String>,
    },
    Remove {
        date: String,
    },
    List {
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum HolidayCommand {
    Add { date: String },
    Remove { date: String },
    List,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum StatusArgument {
    Office,
    Remote,
}

impl Cli {
    /// Parses every date, quarter, and range, leaving the `--config` and `--destination` paths as
    /// written.
    pub fn into_request(self) -> Result<Request, InputError> {
        Ok(Request {
            config: self.config,
            operation: self.command.into_operation()?,
        })
    }
}

impl Command {
    fn into_operation(self) -> Result<Operation<String>, InputError> {
        Ok(match self {
            Self::Sample => Operation::Sample,
            Self::Diagnose => Operation::Diagnose,
            Self::Summary { quarter } => {
                let quarter = quarter.map(|text| text.parse::<Quarter>()).transpose()?;
                Operation::QuarterSummary(quarter)
            }
            Self::List { from, to } => {
                Operation::DailyHistory(DateRange::new(from.parse()?, to.parse()?)?)
            }
            Self::Override(command) => command.into_operation()?,
            Self::Holiday(command) => command.into_operation()?,
            Self::Backup { destination } => Operation::Backup(destination),
        })
    }
}

impl OverrideCommand {
    fn into_operation(self) -> Result<Operation<String>, InputError> {
        Ok(match self {
            Self::Set {
                date,
                status,
                reason,
            } => {
                let reason = reason.and_then(OverrideReason::from_input);
                Operation::SetOverride(date.parse()?, ManualOverride::new(status.into(), reason))
            }
            Self::Remove { date } => Operation::RemoveOverride(date.parse()?),
            Self::List { from, to } => {
                let from = from.map(|text| text.parse::<CalendarDate>()).transpose()?;
                let to = to.map(|text| text.parse::<CalendarDate>()).transpose()?;
                Operation::ListOverrides(OverrideBounds::new(from, to)?)
            }
        })
    }
}

impl HolidayCommand {
    fn into_operation(self) -> Result<Operation<String>, InputError> {
        Ok(match self {
            Self::Add { date } => Operation::AddHoliday(date.parse()?),
            Self::Remove { date } => Operation::RemoveHoliday(date.parse()?),
            Self::List => Operation::ListHolidays,
        })
    }
}

impl From<StatusArgument> for DeclaredStatus {
    fn from(status: StatusArgument) -> Self {
        match status {
            StatusArgument::Office => Self::Office,
            StatusArgument::Remote => Self::Remote,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_accepts_config_after_the_subcommand() {
        let cli = Cli::try_parse_from(["rollcall", "sample", "--config", "a.toml"]).unwrap();
        assert_eq!(cli.config.as_deref(), Some("a.toml"));
    }

    #[test]
    fn cli_accepts_a_reason_that_starts_with_a_hyphen() {
        let args = ["rollcall", "override", "set", "2026-12-11", "remote"];
        let cli = Cli::try_parse_from(args.into_iter().chain(["--reason", "- flu"]));
        assert!(cli.is_ok(), "{cli:?}");
    }

    #[test]
    fn cli_accepts_office_and_remote_as_override_statuses() {
        for status in ["office", "remote"] {
            let args = ["rollcall", "override", "set", "2026-12-11", status];
            assert!(Cli::try_parse_from(args).is_ok(), "{status}");
        }
    }

    #[test]
    fn cli_accepts_list_with_a_date_range() {
        let args = ["rollcall", "list", "2026-12-09", "2026-12-11"];
        assert!(Cli::try_parse_from(args).is_ok());
    }

    #[test]
    fn cli_accepts_summary_with_and_without_a_quarter() {
        for args in [
            &["rollcall", "summary"][..],
            &["rollcall", "summary", "--quarter", "Q3::2026"],
        ] {
            assert!(Cli::try_parse_from(args).is_ok(), "{args:?}");
        }
    }

    #[test]
    fn cli_rejects_a_positional_date_after_summary() {
        let args = ["rollcall", "summary", "2026-12-11"];
        assert!(Cli::try_parse_from(args).is_err());
    }
}
