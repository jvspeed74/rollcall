#![expect(dead_code, unused_variables, reason = "scaffold")]

use windows_sys::Win32::NetworkManagement::IpHelper::DNS_INTERFACE_SETTINGS;
use windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows_sys::core::GUID;

use crate::raw::{RawAdapter, RawReport, ReadError};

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
