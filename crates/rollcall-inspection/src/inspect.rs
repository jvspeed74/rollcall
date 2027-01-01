//! Turns what a [`Host`] reports about the network adapters into an [`Inspection`].
//!
//! Windows reports more than a snapshot holds, and in other shapes. Adapters that are not up are
//! listed beside the active ones, an adapter's DNS suffixes come from more than one place, and one
//! of those places is a single text that has to be split. This module selects, splits, and orders
//! that report.
//!
//! It reaches Windows only through [`Host`], so its tests run on any platform against a fake host.
//! A rule about what enters a snapshot belongs here, where those tests can check it.
//!
//! # Snapshot construction
//!
//! An inspection starts with the list of every adapter. Adapters that are not up are dropped before
//! anything else is asked about them, so a failing query for one of them cannot fail the
//! inspection. For each remaining adapter, the interface's GUID is looked up first and then its DNS
//! search list.
//!
//! # Suffix candidates
//!
//! A *suffix candidate* is one DNS suffix of one adapter, together with the role in which Windows
//! reports it. The *primary* candidate is the connection-specific suffix, and every adapter has
//! one, even if its value is empty. *Search* candidates are domains that Windows appends to
//! unqualified names, and they come from two lists.
//!
//! The search list of the adapter's interface is one text, so its names have to be split apart. An
//! example is `corp.example, lab.corp.example`. Windows returns the text exactly as it was
//! configured, so doubled or stray separators can occur, and the empty pieces between them are not
//! names. The entries of the adapter's `FirstDnsSuffix` list are already separate values, so an
//! empty entry is kept.
//!
//! The `FirstDnsSuffix` list cannot replace the search list. It arrives with the adapters, so it
//! looks like a way to save the extra queries, but it stayed empty in every configuration that was
//! measured, including ones with a configured search list.
//!
//! Suffix values are passed on as Windows reports them, with their letter case, trailing dots,
//! repeats, and unpaired surrogates. Choosing which values count as evidence is the job of
//! classification, and a value dropped here would be lost before it could be recorded.
//!
//! **Never add the computer's global search list to an adapter's candidates.** It is set for the
//! whole computer, so it is present at every location, and counting it would detect the office
//! wherever the computer connects.
//!
//! # Error handling
//!
//! An inspection is all or nothing. The first call that fails ends it, even after some adapters
//! have been read, so a completed snapshot holds every adapter that was up when Windows listed
//! them. The one exception is [`ERROR_NO_DATA`] from the adapter list. Windows uses it to say that
//! it found nothing to list, and it gives an empty snapshot.

use std::net::Ipv4Addr;

use rollcall_detection::snapshot::{
    Adapter, Inspection, InspectionFailure, InspectionStep, OsText, Snapshot, SuffixCandidate,
    SuffixSource, Win32ErrorCode,
};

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
enum Step {
    GetAdaptersAddresses,
    ConvertInterfaceLuidToGuid,
    GetInterfaceDnsSettings,
}

impl Step {
    // A stored inspection failure names its step with this text, and stored observations are never
    // rewritten. Once a release has stored a name, never change it or use it for a different call.
    const fn as_str(self) -> &'static str {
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

pub(crate) fn through<H: Host>(host: &mut H) -> Inspection {
    match read_snapshot(host) {
        Ok(snapshot) => Inspection::Completed(snapshot),
        Err(failure) => Inspection::Failed(failure),
    }
}

/// Builds a snapshot from what `host` reports.
///
/// # Errors
///
/// The [`InspectionFailure`] for the first `host` call that returns a [`CallError`], except that
/// [`ERROR_NO_DATA`] from [`get_adapters_addresses`](Host::get_adapters_addresses) counts as an
/// empty list.
fn read_snapshot<H: Host>(host: &mut H) -> Result<Snapshot, InspectionFailure> {
    let listed = match host.get_adapters_addresses() {
        Ok(listed) => listed,
        Err(error) if error.is_no_data() => Vec::new(),
        Err(error) => return Err(error.failure_at(Step::GetAdaptersAddresses)),
    };

    let mut adapters = Vec::new();
    for listed in listed.into_iter().filter(ListedAdapter::is_up) {
        let guid = host
            .convert_interface_luid_to_guid(listed.luid)
            .map_err(|error| error.failure_at(Step::ConvertInterfaceLuidToGuid))?;
        let search_list = host
            .get_interface_dns_settings(guid)
            .map_err(|error| error.failure_at(Step::GetInterfaceDnsSettings))?;
        adapters.push(listed.into_adapter(search_list.as_deref().unwrap_or_default()));
    }
    Ok(Snapshot::new(adapters))
}

fn search_names(search_list: &[u16]) -> impl Iterator<Item = &[u16]> {
    const SPACE: u16 = 0x0020;
    const COMMA: u16 = 0x002C;
    search_list
        .split(|&unit| unit == SPACE || unit == COMMA)
        .filter(|name| !name.is_empty())
}

impl<L> ListedAdapter<L> {
    fn is_up(&self) -> bool {
        self.oper_status == IF_OPER_STATUS_UP
    }

    fn into_adapter(self, search_list: &[u16]) -> Adapter {
        let primary = SuffixCandidate::new(OsText::new(self.dns_suffix), SuffixSource::Primary);
        let search = search_names(search_list)
            .map(<[u16]>::to_vec)
            .chain(self.suffix_list)
            .map(|name| SuffixCandidate::new(OsText::new(name), SuffixSource::Search));
        let ipv4 = self
            .unicast_addresses
            .into_iter()
            .filter_map(|address| match address {
                UnicastAddress::Ipv4(address) => Some(address),
                UnicastAddress::Other { .. } => None,
            })
            .collect();
        Adapter::new(
            OsText::new(self.friendly_name),
            OsText::new(self.description),
            std::iter::once(primary).chain(search).collect(),
            ipv4,
        )
    }
}

impl CallError {
    /// Returns [`Failed`](Self::Failed) with `code`, or
    /// [`UnreadableResult`](Self::UnreadableResult) if `code` is 0, which is `NO_ERROR`.
    pub(crate) fn from_code(code: u32) -> Self {
        Win32ErrorCode::new(code).map_or(Self::UnreadableResult, Self::Failed)
    }

    fn is_no_data(self) -> bool {
        matches!(self, CallError::Failed(code) if code.get() == ERROR_NO_DATA)
    }

    fn failure_at(self, step: Step) -> InspectionFailure {
        let os_error = match self {
            CallError::Failed(code) => Some(code),
            CallError::UnreadableResult => None,
        };
        InspectionFailure::new(step.into(), os_error)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use strum::IntoEnumIterator;

    use super::*;

    /// A host that returns the adapters and search lists it was given, identifying each adapter
    /// and its interface by the same number.
    #[derive(Default)]
    struct FakeHost {
        listed: Vec<ListedAdapter<u32>>,
        search_lists: HashMap<u32, Vec<u16>>,
        /// The step that fails, the adapter it fails for, and the error. `None` fails the step for
        /// every adapter, and `GetAdaptersAddresses` fails whatever the adapter is.
        failure: Option<(Step, Option<u32>, CallError)>,
        converted: Vec<u32>,
    }

    impl FakeHost {
        fn listing(listed: Vec<ListedAdapter<u32>>) -> Self {
            FakeHost {
                listed,
                ..FakeHost::default()
            }
        }

        fn fail(&self, step: Step, adapter: Option<u32>) -> Result<(), CallError> {
            match self.failure {
                Some((failing, at, error))
                    if failing == step && (adapter.is_none() || at.is_none() || at == adapter) =>
                {
                    Err(error)
                }
                _ => Ok(()),
            }
        }
    }

    impl Host for FakeHost {
        type Luid = u32;
        type Guid = u32;

        fn get_adapters_addresses(&mut self) -> Result<Vec<ListedAdapter<u32>>, CallError> {
            self.fail(Step::GetAdaptersAddresses, None)?;
            Ok(self.listed.clone())
        }

        fn convert_interface_luid_to_guid(&mut self, luid: u32) -> Result<u32, CallError> {
            self.fail(Step::ConvertInterfaceLuidToGuid, Some(luid))?;
            self.converted.push(luid);
            Ok(luid)
        }

        fn get_interface_dns_settings(&mut self, guid: u32) -> Result<Option<Vec<u16>>, CallError> {
            self.fail(Step::GetInterfaceDnsSettings, Some(guid))?;
            Ok(self.search_lists.get(&guid).cloned())
        }
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    /// An active adapter with no suffixes and no addresses.
    fn listed(luid: u32, friendly_name: &str) -> ListedAdapter<u32> {
        ListedAdapter {
            luid,
            oper_status: IF_OPER_STATUS_UP,
            friendly_name: units(friendly_name),
            description: units("Microsoft Hyper-V Network Adapter #3"),
            dns_suffix: Vec::new(),
            suffix_list: Vec::new(),
            unicast_addresses: Vec::new(),
        }
    }

    fn snapshot(host: &mut FakeHost) -> Snapshot {
        match through(host) {
            Inspection::Completed(snapshot) => snapshot,
            Inspection::Failed(failure) => panic!("the inspection failed: {failure:?}"),
        }
    }

    fn names(snapshot: &Snapshot) -> Vec<String> {
        snapshot
            .adapters()
            .iter()
            .map(|adapter| adapter.name().to_utf8().unwrap())
            .collect()
    }

    /// Returns each candidate of the only adapter, with its source.
    fn candidates(snapshot: &Snapshot) -> Vec<(String, SuffixSource)> {
        let [adapter] = snapshot.adapters() else {
            panic!("expected one adapter, got {}", snapshot.adapters().len());
        };
        adapter
            .candidates()
            .iter()
            .map(|candidate| (candidate.value().to_utf8().unwrap(), candidate.source()))
            .collect()
    }

    fn search(names: &[&str]) -> Vec<(String, SuffixSource)> {
        names
            .iter()
            .map(|name| ((*name).to_owned(), SuffixSource::Search))
            .collect()
    }

    fn primary(name: &str) -> (String, SuffixSource) {
        (name.to_owned(), SuffixSource::Primary)
    }

    #[test]
    fn through_drops_adapters_that_are_not_up() {
        const IF_OPER_STATUS_DOWN: i32 = 2;
        const IF_OPER_STATUS_NOT_PRESENT: i32 = 6;
        let mut host = FakeHost::listing(vec![
            ListedAdapter {
                oper_status: IF_OPER_STATUS_DOWN,
                ..listed(1, "Wi-Fi")
            },
            listed(2, "Ethernet 5"),
            ListedAdapter {
                oper_status: IF_OPER_STATUS_NOT_PRESENT,
                ..listed(3, "Ethernet 6")
            },
        ]);

        assert_eq!(names(&snapshot(&mut host)), ["Ethernet 5"]);
        assert_eq!(host.converted, [2], "only the active adapter is converted");
    }

    #[test]
    fn through_preserves_adapter_order() {
        let mut host = FakeHost::listing(vec![
            listed(1, "Ethernet 5"),
            listed(2, "Loopback Pseudo-Interface 1"),
            listed(3, "Ethernet 5"),
        ]);

        assert_eq!(
            names(&snapshot(&mut host)),
            ["Ethernet 5", "Loopback Pseudo-Interface 1", "Ethernet 5"]
        );
    }

    #[test]
    fn through_preserves_case_and_trailing_dot() {
        let mut host = FakeHost::listing(vec![ListedAdapter {
            dns_suffix: units("Probe-Primary.Rollcall.TEST."),
            ..listed(1, "Ethernet 5")
        }]);
        host.search_lists.insert(
            1,
            units("PROBE-UPPER.Rollcall.Test probe-dot.rollcall.test."),
        );

        let mut expected = vec![primary("Probe-Primary.Rollcall.TEST.")];
        expected.extend(search(&[
            "PROBE-UPPER.Rollcall.Test",
            "probe-dot.rollcall.test.",
        ]));
        assert_eq!(candidates(&snapshot(&mut host)), expected);
    }

    #[test]
    fn through_retains_empty_primary() {
        let mut host = FakeHost::listing(vec![listed(1, "Loopback Pseudo-Interface 1")]);

        assert_eq!(candidates(&snapshot(&mut host)), [primary("")]);
    }

    #[test]
    fn through_retains_repeated_values() {
        let mut host = FakeHost::listing(vec![ListedAdapter {
            dns_suffix: units("probe-dup.rollcall.test"),
            suffix_list: vec![units("probe-dup.rollcall.test")],
            ..listed(1, "Ethernet 5")
        }]);
        host.search_lists
            .insert(1, units("probe-dup.rollcall.test probe-dup.rollcall.test"));

        let mut expected = vec![primary("probe-dup.rollcall.test")];
        expected.extend(search(&["probe-dup.rollcall.test"; 3]));
        assert_eq!(candidates(&snapshot(&mut host)), expected);
    }

    #[test]
    fn through_retains_empty_suffix_list_entries() {
        let mut host = FakeHost::listing(vec![ListedAdapter {
            suffix_list: vec![units("a.test"), Vec::new(), units("b.test")],
            ..listed(1, "Ethernet 5")
        }]);

        let mut expected = vec![primary("")];
        expected.extend(search(&["a.test", "", "b.test"]));
        assert_eq!(candidates(&snapshot(&mut host)), expected);
    }

    #[test]
    fn through_emits_primary_then_interface_search_then_suffix_list() {
        let mut host = FakeHost::listing(vec![ListedAdapter {
            dns_suffix: units("p.test"),
            suffix_list: vec![units("e.test")],
            ..listed(1, "Ethernet 5")
        }]);
        host.search_lists.insert(1, units("c.test a.test"));

        let mut expected = vec![primary("p.test")];
        expected.extend(search(&["c.test", "a.test", "e.test"]));
        assert_eq!(candidates(&snapshot(&mut host)), expected);
    }

    #[test]
    fn through_drops_empty_search_names() {
        for (search_list, names) in [
            ("", &[][..]),
            ("a.test  b.test", &["a.test", "b.test"][..]),
            ("a.test,b.test", &["a.test", "b.test"][..]),
            ("a.test, b.test", &["a.test", "b.test"][..]),
            (" a.test,", &["a.test"][..]),
        ] {
            let mut host = FakeHost::listing(vec![listed(1, "Ethernet 5")]);
            host.search_lists.insert(1, units(search_list));

            let mut expected = vec![primary("")];
            expected.extend(search(names));
            assert_eq!(
                candidates(&snapshot(&mut host)),
                expected,
                "{search_list:?}"
            );
        }
    }

    #[test]
    fn through_keeps_ill_formed_utf16() {
        let mut host = FakeHost::listing(vec![ListedAdapter {
            friendly_name: vec![0x0045, 0xD800],
            ..listed(1, "")
        }]);

        let snapshot = snapshot(&mut host);
        assert_eq!(snapshot.adapters()[0].name().units(), [0x0045, 0xD800]);
    }

    #[test]
    fn through_keeps_only_ipv4_addresses() {
        const AF_INET6: u16 = 23;
        let mut host = FakeHost::listing(vec![ListedAdapter {
            unicast_addresses: vec![
                UnicastAddress::Other { family: AF_INET6 },
                UnicastAddress::Ipv4(Ipv4Addr::new(10, 1, 0, 4)),
            ],
            ..listed(1, "Ethernet 5")
        }]);

        let snapshot = snapshot(&mut host);
        assert_eq!(snapshot.adapters()[0].ipv4(), [Ipv4Addr::new(10, 1, 0, 4)]);
    }

    #[test]
    fn through_treats_no_data_as_no_adapters() {
        let mut host = FakeHost {
            failure: Some((
                Step::GetAdaptersAddresses,
                None,
                CallError::from_code(ERROR_NO_DATA),
            )),
            ..FakeHost::default()
        };

        assert_eq!(
            through(&mut host),
            Inspection::Completed(Snapshot::new(vec![]))
        );
    }

    #[test]
    fn through_reports_the_failed_step_and_code_instead_of_a_partial_snapshot() {
        const ERROR_INVALID_PARAMETER: u32 = 87;
        for step in Step::iter() {
            // A per-adapter step fails at the second adapter, after the first was read.
            // `GetAdaptersAddresses` fails before any adapter is read.
            let mut host = FakeHost {
                listed: vec![listed(1, "Ethernet 5"), listed(2, "Ethernet 6")],
                failure: Some((step, Some(2), CallError::from_code(ERROR_INVALID_PARAMETER))),
                ..FakeHost::default()
            };

            let expected = InspectionFailure::new(
                step.as_str().parse().unwrap(),
                Win32ErrorCode::new(ERROR_INVALID_PARAMETER).ok(),
            );
            assert_eq!(through(&mut host), Inspection::Failed(expected), "{step:?}");
        }
    }

    #[test]
    fn through_reports_an_unreadable_result_without_a_code() {
        for step in Step::iter() {
            let mut host = FakeHost {
                listed: vec![listed(1, "Ethernet 5")],
                failure: Some((step, None, CallError::UnreadableResult)),
                ..FakeHost::default()
            };

            let expected = InspectionFailure::new(step.as_str().parse().unwrap(), None);
            assert_eq!(through(&mut host), Inspection::Failed(expected), "{step:?}");
        }
    }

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
