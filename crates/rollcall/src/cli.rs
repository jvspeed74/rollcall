//! The command-line grammar and the typed request it yields.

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
    /// The configuration document; `rollcall.toml` beside the executable when absent.
    #[arg(long, value_name = "PATH", global = true)]
    pub config: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Record one observation.
    Sample,
    /// Show what an inspection finds, without recording it.
    Diagnose,
    /// Summarize the quarter that contains a date.
    Quarter { date: String },
    /// Assess every date in an inclusive range.
    History { from: String, to: String },
    /// Manage manual corrections.
    #[command(subcommand)]
    Correction(CorrectionCommand),
    /// Manage holidays.
    #[command(subcommand)]
    Holiday(HolidayCommand),
    /// Back up the store.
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
    InPerson,
    Remote,
}

/// One operation with validated inputs.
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
    /// `None` uses the configured backup directory.
    Backup(Option<BackupDirectory>),
}

impl Command {
    /// Validates the operation's inputs and resolves a destination against `host` (stage 1).
    ///
    /// # Errors
    ///
    /// Returns [`InvocationError`] if a date, a range, or a destination is invalid.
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
        let args = ["rollcall", "correction", "set", "2026-12-11", "remote"];
        let cli = Cli::try_parse_from(args.into_iter().chain(["--reason", "- flu"]));
        assert!(cli.is_ok(), "{cli:?}");
    }
}
