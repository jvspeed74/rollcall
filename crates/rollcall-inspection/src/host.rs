use std::net::Ipv4Addr;

use rollcall_detection::snapshot::{InspectionStep, Win32ErrorCode};

// Declared here because `windows-sys` is a dependency only on Windows, and this module also
// compiles in tests on other platforms. The `windows` module asserts that both values match.

pub(crate) const IF_OPER_STATUS_UP: i32 = 1;

/// `GetAdaptersAddresses` returns this code when it finds no addresses for the requested
/// parameters.
pub(crate) const ERROR_NO_DATA: u32 = 232;

/// The Windows calls that an inspection makes.
///
/// Text comes back as UTF-16 code units, without the terminating NUL.
pub(crate) trait Host {
    type Luid: Copy;

    type Guid: Copy;

    /// Returns every adapter that Windows lists, including those that are not up, in the order
    /// Windows lists them.
    ///
    /// # Errors
    ///
    /// - [`CallError::Failed`] with the code of the failed call, which can be [`ERROR_NO_DATA`].
    /// - [`CallError::UnreadableResult`] if the call succeeds but its result cannot be read.
    fn get_adapters_addresses(&mut self) -> Result<Vec<ListedAdapter<Self::Luid>>, CallError>;

    /// Returns the GUID of the interface that `luid` identifies.
    ///
    /// # Errors
    ///
    /// [`CallError::Failed`] with the code of the failed call.
    fn convert_interface_luid_to_guid(&mut self, luid: Self::Luid)
    -> Result<Self::Guid, CallError>;

    /// Returns the search list of the interface `guid` as one text that holds all of its names.
    ///
    /// A list configured as empty text is `Some`, and a list that was never configured is `None`.
    ///
    /// # Errors
    ///
    /// - [`CallError::Failed`] with the code of the failed call.
    /// - [`CallError::UnreadableResult`] if the call succeeds but its list cannot be read.
    fn get_interface_dns_settings(
        &mut self,
        guid: Self::Guid,
    ) -> Result<Option<Vec<u16>>, CallError>;
}

/// A text that Windows reports as a null pointer is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ListedAdapter<L> {
    pub(crate) luid: L,
    pub(crate) oper_status: i32,
    pub(crate) friendly_name: Vec<u16>,
    pub(crate) description: Vec<u16>,
    /// The connection-specific suffix.
    pub(crate) dns_suffix: Vec<u16>,
    /// The entries of the adapter's `FirstDnsSuffix` list.
    pub(crate) suffix_list: Vec<Vec<u16>>,
    pub(crate) unicast_addresses: Vec<UnicastAddress>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnicastAddress {
    Ipv4(Ipv4Addr),
    Other { family: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallError {
    Failed(Win32ErrorCode),
    /// The call succeeded, but its result could not be read, for example because a list exceeds a
    /// length limit.
    UnreadableResult,
}

/// Identifies the Win32 call that failed during an inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub(crate) enum Step {
    GetAdaptersAddresses,
    ConvertInterfaceLuidToGuid,
    GetInterfaceDnsSettings,
}

impl CallError {
    /// Returns [`Failed`](Self::Failed) with `code`, or
    /// [`UnreadableResult`](Self::UnreadableResult) if `code` is 0, which is `NO_ERROR`.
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

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use super::*;

    #[test]
    fn as_str_keeps_the_stored_name_of_every_step() {
        let names: Vec<_> = Step::iter().map(|step| (step, step.as_str())).collect();

        assert_eq!(
            names,
            [
                (Step::GetAdaptersAddresses, "get_adapters_addresses"),
                (
                    Step::ConvertInterfaceLuidToGuid,
                    "convert_interface_luid_to_guid"
                ),
                (Step::GetInterfaceDnsSettings, "get_interface_dns_settings"),
            ]
        );
    }
}
