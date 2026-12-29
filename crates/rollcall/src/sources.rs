//! The host facilities that an operation reads, as sources that a test can replace.
//!
//! Reading a source consumes it, so an invocation that is given one clock and one network source
//! cannot capture a second instant or inspect twice.

#![expect(clippy::missing_errors_doc, reason = "scaffold")]

use rollcall_core::time::ClockReading;
use rollcall_detection::snapshot::Inspection;

use crate::error::ClockError;

pub trait Clock {
    fn capture(self) -> Result<ClockReading, ClockError>;
}

pub trait NetworkSource {
    fn inspect(self) -> Inspection;
}

#[derive(Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn capture(self) -> Result<ClockReading, ClockError> {
        todo!()
    }
}

#[cfg(windows)]
#[derive(Debug)]
pub struct SystemNetwork;

#[cfg(windows)]
impl NetworkSource for SystemNetwork {
    fn inspect(self) -> Inspection {
        todo!()
    }
}
