#![expect(dead_code, unused_variables, reason = "scaffold")]

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use rollcall_core::calendar::{CorrectionBounds, DateRange, ManualCorrection};
use rollcall_core::paths::{BackupDirectory, HostPaths};
use rollcall_core::time::CalendarDate;

use crate::error::InvocationError;

#[derive(Debug, Parser)]
#[command(name = "rollcall", version)]
pub struct Cli {
    #[arg(long, value_name = "PATH", global = true)]
    pub config: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Sample,
    Diagnose,
    Quarter {
        date: String,
    },
    List {
        from: String,
        to: String,
    },
    #[command(subcommand)]
    Override(CorrectionCommand),
    #[command(subcommand)]
    Holiday(HolidayCommand),
    Backup {
        #[arg(long, value_name = "DIRECTORY")]
        destination: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum CorrectionCommand {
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
    QuarterSummary(CalendarDate),
    DailyHistory(DateRange),
    SetCorrection(CalendarDate, ManualCorrection),
    RemoveCorrection(CalendarDate),
    ListCorrections(CorrectionBounds),
    AddHoliday(CalendarDate),
    RemoveHoliday(CalendarDate),
    ListHolidays,
    Backup(Option<BackupDirectory>),
}

impl Command {
    pub fn into_request(self, host: &HostPaths) -> Result<OperationRequest, InvocationError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_accepts_config_after_the_subcommand() {
        let cli = Cli::try_parse_from(["rollcall", "sample", "--config", "a.toml"]).unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("a.toml")));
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
    fn cli_rejects_the_former_command_and_status_names() {
        for args in [
            &["rollcall", "correction", "list"][..],
            &["rollcall", "history", "2026-12-09", "2026-12-11"],
            &["rollcall", "override", "set", "2026-12-11", "in-person"],
        ] {
            assert!(Cli::try_parse_from(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn cli_accepts_list_with_a_date_range() {
        let args = ["rollcall", "list", "2026-12-09", "2026-12-11"];
        assert!(Cli::try_parse_from(args).is_ok());
    }
}
