//! The calls that an inspection makes to the host, and what each call reports.
//!
//! [`Host`] has one method for each Windows call that reads the host, and [`Step`] names each of
//! those calls in a stored inspection failure. Windows identifier types appear only as the trait's
//! associated types, so a test can run an inspection against a fake host on any computer.

use std::net::Ipv4Addr;

use rollcall_detection::snapshot::{InspectionStep, Win32ErrorCode};

// Declared here because `windows-sys` is a dependency only on Windows, and this module also
// compiles in tests on other platforms. The `windows` module asserts that both values match.

/// The `IfOperStatusUp` value of an adapter's `OperStatus`.
pub(crate) const IF_OPER_STATUS_UP: i32 = 1;

/// The `ERROR_NO_DATA` code, which `GetAdaptersAddresses` returns when it finds no addresses for
/// the requested parameters.
pub(crate) const ERROR_NO_DATA: u32 = 232;

/// One method for each Windows call that reads the host, named after that function.
///
/// None of the calls changes the host.
pub(crate) trait Host {
    /// The adapter identifier that [`get_adapters_addresses`](Self::get_adapters_addresses)
    /// reports and [`convert_interface_luid_to_guid`](Self::convert_interface_luid_to_guid) takes.
    type Luid: Copy;

    /// The interface identifier that `convert_interface_luid_to_guid` returns and
    /// [`get_interface_dns_settings`](Self::get_interface_dns_settings) takes.
    type Guid: Copy;

    /// Lists every adapter that Windows reports, whatever its operational status, in the order
    /// Windows reports them.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with the call's error code if it fails, including
    /// [`ERROR_NO_DATA`], and [`CallError::UnreadableResult`] if what it wrote fails the reader's
    /// checks.
    fn get_adapters_addresses(&mut self) -> Result<Vec<ListedAdapter<Self::Luid>>, CallError>;

    /// Returns the interface identifier of the adapter that `luid` identifies.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with the call's error code if it fails.
    fn convert_interface_luid_to_guid(&mut self, luid: Self::Luid)
    -> Result<Self::Guid, CallError>;

    /// Returns the search list configured for the interface that `guid` identifies, exactly as
    /// Windows reports it, or `None` if Windows reports it as a null pointer.
    ///
    /// The list is one text whose names are separated by U+0020, U+002C, or a mix of the two. A
    /// list configured as empty is `Some` empty text, and one that was never configured is `None`.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with the call's error code if it fails, and
    /// [`CallError::UnreadableResult`] if the list fails the reader's checks, for example because
    /// it has no NUL terminator within the reader's bound.
    fn get_interface_dns_settings(
        &mut self,
        guid: Self::Guid,
    ) -> Result<Option<Vec<u16>>, CallError>;
}

/// One adapter as `GetAdaptersAddresses` reports it, with each text as UTF-16 code units.
///
/// A text that Windows reports as a null pointer is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ListedAdapter<L> {
    pub(crate) luid: L,
    pub(crate) oper_status: i32,
    pub(crate) friendly_name: Vec<u16>,
    pub(crate) description: Vec<u16>,
    /// The connection-specific suffix.
    pub(crate) dns_suffix: Vec<u16>,
    /// The texts of the adapter's `FirstDnsSuffix` list, in order.
    pub(crate) suffix_list: Vec<Vec<u16>>,
    pub(crate) unicast_addresses: Vec<UnicastAddress>,
}

/// One unicast address of an adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnicastAddress {
    Ipv4(Ipv4Addr),
    /// An address of another family, such as IPv6, identified by its `ADDRESS_FAMILY` value.
    Other {
        family: u16,
    },
}

/// A host call that did not give a usable result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallError {
    /// The call returned this code.
    Failed(Win32ErrorCode),
    /// The call succeeded, but what it wrote failed the reader's checks: a layout that its
    /// documentation does not describe, or a list or string past the reader's bounds.
    UnreadableResult,
}

/// A host call, as a stored inspection failure names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub(crate) enum Step {
    GetAdaptersAddresses,
    ConvertInterfaceLuidToGuid,
    GetInterfaceDnsSettings,
}

impl CallError {
    /// Returns the error for a failed call that returned `code`.
    ///
    /// A `code` of 0 is `NO_ERROR`, which cannot name a failure, so it gives
    /// [`UnreadableResult`](Self::UnreadableResult).
    pub(crate) fn from_code(code: u32) -> Self {
        Win32ErrorCode::new(code).map_or(Self::UnreadableResult, Self::Failed)
    }
}

impl Step {
    // A stored inspection failure names its step with this text, and stored observations are never
    // rewritten. Once a release has stored a name, never change it or use it for a different call.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Step::GetAdaptersAddresses => "get_adapters_addresses",
            Step::ConvertInterfaceLuidToGuid => "convert_interface_luid_to_guid",
            Step::GetInterfaceDnsSettings => "get_interface_dns_settings",
        }
    }
}

impl From<Step> for InspectionStep {
    fn from(step: Step) -> Self {
        step.as_str()
            .parse()
            .expect("every step name to be a valid inspection step")
    }
}
