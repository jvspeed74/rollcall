#![cfg(windows)]

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::process::Command;

use rollcall_detection::snapshot::{Inspection, OsText};
use rollcall_inspection::inspect;

fn text(text: &OsText) -> String {
    format!("{:?}", String::from_utf16_lossy(text.units()))
}

/// Run with `--nocapture` to compare the printed snapshot with `ipconfig /all`.
#[test]
fn inspect_completes_on_this_host() {
    let inspection = inspect();

    let Inspection::Completed(snapshot) = inspection else {
        panic!("the inspection failed: {inspection:?}");
    };
    for adapter in snapshot.adapters() {
        println!("{} ({})", text(adapter.name()), text(adapter.description()));
        for candidate in adapter.candidates() {
            println!("  {:?} {}", candidate.source(), text(candidate.value()));
        }
        println!("  IPv4 {:?}", adapter.ipv4());
    }
    assert!(
        snapshot
            .adapters()
            .iter()
            .any(|adapter| adapter.ipv4().contains(&Ipv4Addr::LOCALHOST)),
        "no adapter has the loopback address 127.0.0.1"
    );
}

/// Returns each interface's connection-specific suffix and search list, keyed by interface name,
/// as the CIM class `MSFT_DNSClient` reports them.
fn msft_dnsclient() -> HashMap<String, (String, Vec<String>)> {
    // `Get-DnsClient` reads the same class, but PowerShell must first load the cmdlet's module,
    // which makes the query slower.
    const SCRIPT: &str = "$ErrorActionPreference = 'Stop'; \
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new(); \
        Get-CimInstance -Namespace root/StandardCimv2 -ClassName MSFT_DNSClient | \
        ForEach-Object { \
        ($_.InterfaceAlias, $_.ConnectionSpecificSuffix, \
        ($_.ConnectionSpecificSuffixSearchList -join ' ')) -join [char]9 }";
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .output()
        .expect("powershell.exe starts");
    assert!(
        output.status.success(),
        "the MSFT_DNSClient query failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("the script sets UTF-8 output")
        .lines()
        .map(|line| {
            let [name, suffix, search_list] = line.split('\t').collect::<Vec<_>>()[..] else {
                panic!("expected three fields, got {line:?}");
            };
            let search_list = search_list.split_whitespace().map(str::to_owned).collect();
            (name.to_owned(), (suffix.to_owned(), search_list))
        })
        .collect()
}

// TODO: Consider an integration-test CI job that runs this test with `--ignored`, separate from the
// job that runs on every pull request.
#[test]
#[ignore = "starts PowerShell, which took up to 12.5 s in CI"]
fn inspect_agrees_with_get_dnsclient() {
    let inspection = inspect();
    let reported = msft_dnsclient();

    let Inspection::Completed(snapshot) = inspection else {
        panic!("the inspection failed: {inspection:?}");
    };
    let mut compared_a_search_list = false;
    for adapter in snapshot.adapters() {
        let name = adapter.name().to_utf8().unwrap();
        let candidates: Vec<String> = adapter
            .candidates()
            .iter()
            .map(|candidate| candidate.value().to_utf8().unwrap())
            .collect();
        let (suffix, search_list) = reported
            .get(&name)
            .unwrap_or_else(|| panic!("MSFT_DNSClient does not report {name:?}"));

        assert_eq!(&candidates[0], suffix, "primary suffix of {name:?}");
        // Names from the `FirstDnsSuffix` list can follow the search list, so only the start is
        // compared.
        assert!(
            candidates[1..].starts_with(search_list),
            "search list of {name:?}: inspected {:?}, reported {search_list:?}",
            &candidates[1..]
        );
        compared_a_search_list |= !search_list.is_empty();
    }
    assert!(
        compared_a_search_list,
        "no adapter that is up has a search list; configure one on an adapter and run this again"
    );
}
