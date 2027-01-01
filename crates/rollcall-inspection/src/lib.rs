//! Read-only inspection of the network adapters on a Windows 11 host.
//!
//! `inspect` exists only when the target is Windows.

// `inspect::through` reads the host through `host::Host`, so its tests run on any platform against
// a fake host. Only the `windows` module calls Windows.
#[cfg(any(windows, test))]
mod host;
#[cfg(any(windows, test))]
mod inspect;
#[cfg(windows)]
mod windows;

/// Takes a [snapshot](rollcall_detection::snapshot::Snapshot) of the network adapters that are
/// up on this computer.
///
/// # Suffix candidates
///
/// Each adapter's [suffix candidates](rollcall_detection::snapshot::SuffixCandidate) come in this
/// order:
///
/// 1. The connection-specific suffix, as the primary candidate. An adapter without one still has
///    a primary candidate, and its value is empty.
/// 2. The names in the DNS search list of the adapter's interface, as search candidates. Spaces
///    and commas separate the names, and empty names are dropped.
/// 3. The entries of the adapter's `FirstDnsSuffix` list, as search candidates. Empty entries are
///    kept.
///
/// # Failed inspections
///
/// If Windows reports `ERROR_NO_DATA` when asked for the adapters, the inspection completes with
/// no adapters. Otherwise it fails if Windows reports an error that a retry does not clear, or
/// returns a result that cannot be read. The failure for an unreadable result has `None` as its
/// error code. An unreadable entry in the adapter list fails the inspection even if its adapter
/// is not up.
///
/// # Consistency and cost
///
/// The adapters are listed first, and then the search list of each one that is up is read, so a
/// network change during the inspection can leave old and new configuration in one snapshot. The
/// number of calls to Windows grows with the number of adapters that are up.
#[cfg(windows)]
#[must_use]
pub fn inspect() -> rollcall_detection::snapshot::Inspection {
    inspect::through(&mut windows::SystemHost)
}
