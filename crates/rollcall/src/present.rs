//! Turns an outcome into output and an exit status.

#![expect(unused_variables, reason = "scaffold")]

use std::process::ExitCode;

use crate::Outcome;

/// Writes the outcome and returns the exit status for it.
pub fn present(outcome: &Outcome) -> ExitCode {
    todo!()
}
