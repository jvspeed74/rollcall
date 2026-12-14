//! The clock and the network, the two replaceable inputs. The Diagnose slice reads them.

use rollcall_core::detection::snapshot::Inspection;
use rollcall_core::time::ClockReading;

use crate::error::ClockError;

pub trait Clock {
    /// # Errors
    ///
    /// Returns [`ClockError`] if the host's timezone rules cannot be resolved.
    fn capture(&self) -> Result<ClockReading, ClockError>;
}

pub trait NetworkSource {
    fn inspect(&mut self) -> Inspection;
}

/// The host's clock and timezone rules.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn capture(&self) -> Result<ClockReading, ClockError> {
        todo!()
    }
}

/// The host's network adapters.
#[cfg(windows)]
#[derive(Debug, Clone, Copy)]
pub struct SystemNetwork;

#[cfg(windows)]
impl NetworkSource for SystemNetwork {
    fn inspect(&mut self) -> Inspection {
        todo!()
    }
}
