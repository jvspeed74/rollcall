//! The inspection itself, run through any [`Host`].

use rollcall_detection::snapshot::{
    Adapter, Inspection, InspectionFailure, OsText, Snapshot, SuffixCandidate, SuffixSource,
};

use crate::host::{
    CallError, ERROR_NO_DATA, Host, IF_OPER_STATUS_UP, ListedAdapter, Step, UnicastAddress,
};

/// Runs an inspection through `host`, and returns a snapshot of its active adapters or the first
/// failure that stops the inspection.
///
/// An adapter is *active* if its operational status is up. `host` is asked for the interface
/// identifier and search list of active adapters only, so neither call can fail for an inactive
/// adapter. [`get_adapters_addresses`](Host::get_adapters_addresses) reads inactive adapters too,
/// so one that cannot be read still fails the inspection.
///
/// [`ERROR_NO_DATA`] from that call gives a snapshot with no adapters. Any other error gives a
/// failure, never a snapshot of the adapters already read.
///
/// Each adapter's suffix candidates are its connection-specific suffix as the primary candidate,
/// even when it is empty, then the names of its search list, then its `FirstDnsSuffix` list, both
/// as search candidates. Of its unicast addresses, only the IPv4 addresses are kept.
///
/// Adapter order is preserved. Names, descriptions, connection-specific suffixes, and
/// `FirstDnsSuffix` texts are kept as reported, including empty, repeated, and ill-formed text. A
/// search list is split into its names, and empty names are dropped.
pub(crate) fn through<H: Host>(host: &mut H) -> Inspection {
    match read_snapshot(host) {
        Ok(snapshot) => Inspection::Completed(snapshot),
        Err(failure) => Inspection::Failed(failure),
    }
}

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

/// Returns the non-empty names in `search_list`, in order, where U+0020 and U+002C each separate
/// names.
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
    use std::net::Ipv4Addr;

    use rollcall_detection::snapshot::Win32ErrorCode;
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
}
