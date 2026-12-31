use rollcall_core::time::ClockReading;
use rollcall_detection::snapshot::Inspection;

use crate::error::ClockError;

/// A source of the current instant for one invocation.
///
/// [`now`](Self::now) takes the source by value, so code that is generic over `ClockSource`, as
/// [`run`](crate::run) is, reads it at most once.
pub trait ClockSource {
    /// Reads the instant, its UTC offset, and the timezone name if the host supplies one.
    ///
    /// # Errors
    ///
    /// Returns [`ClockError::UnresolvableTimezone`] if the host's timezone rules cannot be
    /// resolved, and [`ClockError::LocalDateOutOfRange`] if the local date of the instant is before
    /// 0000-01-01.
    fn now(self) -> Result<ClockReading, ClockError>;
}

/// A source of one inspection of the host's network adapters.
///
/// [`inspect`](Self::inspect) takes the source by value, so code that is generic over
/// `NetworkSource`, as [`run`](crate::run) is, inspects at most once.
pub trait NetworkSource {
    fn inspect(self) -> Inspection;
}

#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl ClockSource for SystemClock {
    fn now(self) -> Result<ClockReading, ClockError> {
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
