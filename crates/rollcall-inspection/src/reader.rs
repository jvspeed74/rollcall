#![expect(dead_code, unused_variables, reason = "scaffold")]

use windows_sys::Win32::NetworkManagement::IpHelper::DNS_INTERFACE_SETTINGS;
use windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows_sys::core::GUID;

use crate::raw::{RawAdapter, RawReport, ReadError};

/// Copies what Windows reports about the host's adapters into a [`RawReport`], judging nothing.
///
/// Judgments about that data, such as dropping an inactive adapter, belong to the translation. The
/// translation needs only the data, so a test can check each of its rules on a report built by
/// hand, without calling Windows.
///
/// A reading takes three calls because `GetAdaptersAddresses` does not report the search list
/// configured for an adapter. `GetInterfaceDnsSettings` reports it but identifies the adapter by a
/// GUID, which `ConvertInterfaceLuidToGuid` derives from the LUID that `GetAdaptersAddresses`
/// reports.
///
/// # Errors
///
/// Returns a [`ReadError`] if the reading cannot be completed, even when some adapters were already
/// read.
pub(crate) fn read() -> Result<RawReport, ReadError> {
    todo!()
}

fn get_adapters_addresses() -> Result<Vec<(NET_LUID_LH, RawAdapter)>, ReadError> {
    todo!()
}

fn convert_interface_luid_to_guid(luid: NET_LUID_LH) -> Result<GUID, ReadError> {
    todo!()
}

fn get_interface_dns_settings(interface: GUID) -> Result<DNS_INTERFACE_SETTINGS, ReadError> {
    todo!()
}

fn free_interface_dns_settings(settings: &mut DNS_INTERFACE_SETTINGS) {
    todo!()
}
