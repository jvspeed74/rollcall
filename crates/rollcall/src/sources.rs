#![expect(clippy::missing_errors_doc, reason = "scaffold")]

use rollcall_core::time::ClockReading;
use rollcall_detection::snapshot::Inspection;

use crate::error::ClockError;

pub trait Clock {
    fn capture(&self) -> Result<ClockReading, ClockError>;
}

pub trait NetworkSource {
    fn inspect(&mut self) -> Inspection;
}

#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn capture(&self) -> Result<ClockReading, ClockError> {
        todo!()
    }
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy)]
pub struct SystemNetwork;

#[cfg(windows)]
impl NetworkSource for SystemNetwork {
    fn inspect(&mut self) -> Inspection {
        todo!()
    }
}
