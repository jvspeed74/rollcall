//! Network inspection: one read-only reading of the host's network adapters on Windows 11.
//!
//! The only public item is `inspect`, which exists only on Windows. This is the only crate in
//! Rollcall that uses `unsafe`.

// `inspect::through` reads the host through `host::Host`, so its tests run on any platform against
// a fake host. Only the `windows` module calls Windows.
#[cfg(any(windows, test))]
mod host;
#[cfg(any(windows, test))]
mod inspect;
#[cfg(windows)]
mod windows;

/// Reads the host's network adapters once, and returns a snapshot of the active ones or the first
/// failure that stops the inspection.
///
/// An adapter is *active* if Windows reports its operational status as up. The snapshot keeps the
/// order in which Windows lists the adapters. If `GetAdaptersAddresses` returns `ERROR_NO_DATA`,
/// the snapshot holds no adapters.
///
/// Each adapter's suffix candidates are its connection-specific suffix as the primary candidate,
/// even when empty, then, as search candidates, the names in its configured search list and then
/// its `FirstDnsSuffix` list. Only its IPv4 addresses are kept. Names, descriptions, and suffixes
/// are kept as Windows reports them, including empty, repeated, and ill-formed text, except that
/// empty names in a search list are dropped.
///
/// Any other failed call, or a result that cannot be read, gives a failure, even if some adapters
/// were already read. An inactive adapter that cannot be read also fails the inspection. The
/// failure names the call, and holds its error code unless the call succeeded and its result could
/// not be read.
///
/// Changes no setting on the host.
///
/// Blocks for 1 to 3 calls to `GetAdaptersAddresses`, the later ones only when the adapter list
/// did not fit the buffer, then for 1 call each to `ConvertInterfaceLuidToGuid` and
/// `GetInterfaceDnsSettings` per active adapter, up to the first failure.
#[cfg(windows)]
#[must_use]
pub fn inspect() -> rollcall_detection::snapshot::Inspection {
    inspect::through(&mut windows::SystemHost)
}
