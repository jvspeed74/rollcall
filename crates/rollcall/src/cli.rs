//! The command-line grammar and the typed request it yields.

#![expect(dead_code, reason = "scaffold")]

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use rollcall_core::calendar::{CorrectionBounds, DateRange, ManualCorrection};
use rollcall_core::paths::DirectorySetting;
use rollcall_core::time::CalendarDate;

use crate::error::InvocationError;

#[derive(Debug, Parser)]
#[command(name = "rollcall", version)]
pub struct Cli {
    /// The configuration document; `rollcall.toml` beside the executable when absent.
    #[arg(long, value_name = "PATH")]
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
        #[arg(long)]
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
    Backup(Option<DirectorySetting>),
}

impl Command {
    /// Validates the operation's inputs (stage 1).
    ///
    /// # Errors
    ///
    /// Returns [`InvocationError`] if a date, a range, or a destination is invalid.
    pub fn into_request(self) -> Result<OperationRequest, InvocationError> {
        todo!()
    }
}
