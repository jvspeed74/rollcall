#![expect(unused_variables, reason = "scaffold")]

use std::process::ExitCode;

use crate::Outcome;

// Match every failure by name, with no wildcard arm for the rest, so that a new kind of failure
// does not compile until its presentation is decided. For the same reason, mark no error type
// `#[non_exhaustive]`: a match on such a type from another crate requires a wildcard arm.
pub fn present(outcome: &Outcome) -> ExitCode {
    todo!()
}
