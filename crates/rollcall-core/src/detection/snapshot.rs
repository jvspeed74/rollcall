//! What one inspection of the host reports. The Diagnose slice defines the contents.

/// The role in which the operating system reports a DNS suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuffixSource {
    Primary,
    Search,
}

/// The active adapters of one successful reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {}

/// A reading that could not be completed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionFailure {}

/// One reading of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inspection {
    Completed(Snapshot),
    Failed(InspectionFailure),
}
