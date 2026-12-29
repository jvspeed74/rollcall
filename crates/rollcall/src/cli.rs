#![expect(dead_code, unused_variables, reason = "scaffold")]

use clap::{Parser, Subcommand, ValueEnum};
use rollcall_config::paths::BackupDirectory;
use rollcall_core::calendar::Quarter;
use rollcall_core::calendar::{CalendarDate, DateRange};
use rollcall_declarations::{ManualOverride, OverrideBounds};

use crate::environment::HostEnvironment;
use crate::error::InvocationError;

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

#[derive(Debug)]
pub enum OperationRequest {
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
    Backup(Option<BackupDirectory>),
}

impl Command {
    /// Checks the arguments of the requested operation, and resolves any path among them against
    /// `environment`.
    pub fn into_request(
        self,
        environment: &HostEnvironment,
    ) -> Result<OperationRequest, InvocationError> {
        match self {
            Self::Diagnose => Ok(OperationRequest::Diagnose),
            Self::Sample
            | Self::Summary { .. }
            | Self::List { .. }
            | Self::Override(_)
            | Self::Holiday(_)
            | Self::Backup { .. } => todo!(),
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
