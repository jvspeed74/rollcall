#![expect(dead_code, reason = "scaffold")]

use rollcall_core::detection::snapshot::Win32ErrorCode;

pub(crate) const IF_OPER_STATUS_UP: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    GetAdaptersAddresses,
    ConvertInterfaceLuidToGuid,
    GetInterfaceDnsSettings,
}

impl Step {
    pub(crate) const ALL: [Step; 3] = [
        Step::GetAdaptersAddresses,
        Step::ConvertInterfaceLuidToGuid,
        Step::GetInterfaceDnsSettings,
    ];

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Step::GetAdaptersAddresses => "get_adapters_addresses",
            Step::ConvertInterfaceLuidToGuid => "convert_interface_luid_to_guid",
            Step::GetInterfaceDnsSettings => "get_interface_dns_settings",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawReport {
    pub(crate) adapters: Vec<RawAdapter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawAdapter {
    pub(crate) oper_status: i32,
    pub(crate) name: Vec<u16>,
    pub(crate) description: Vec<u16>,
    pub(crate) connection_suffix: Vec<u16>,
    pub(crate) interface_search_list: Vec<u16>,
    pub(crate) enumeration_suffixes: Vec<Vec<u16>>,
    pub(crate) ipv4: Vec<std::net::Ipv4Addr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadError {
    pub(crate) step: Step,
    pub(crate) os_error: Option<Win32ErrorCode>,
}
