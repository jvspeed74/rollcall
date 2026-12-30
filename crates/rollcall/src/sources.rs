#![expect(clippy::missing_errors_doc, reason = "scaffold")]

use rollcall_core::time::ClockReading;
use rollcall_detection::snapshot::Inspection;

use crate::error::ClockError;

/// The host clock, which one invocation reads at most once: capturing consumes the source.
pub trait Clock {
    fn capture(self) -> Result<ClockReading, ClockError>;
}

/// The host's network adapters, which one invocation inspects at most once: inspecting consumes the
/// source.
pub trait NetworkSource {
    fn inspect(self) -> Inspection;
}

#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn capture(self) -> Result<ClockReading, ClockError> {
        todo!()
    }
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy)]
pub struct SystemNetwork;

#[cfg(windows)]
impl NetworkSource for SystemNetwork {
    fn inspect(self) -> Inspection {
        todo!()
    }
}
