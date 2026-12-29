use std::fs;
use std::net::Ipv4Addr;

use jiff::Timestamp;
use jiff::tz::offset;
use rollcall::{ClockError, InvocationError, Report};
use rollcall_core::time::{ClockReading, OffsetTimestamp};
use rollcall_detection::classify::{OfficeDetectionVerdict, Provenance};
use rollcall_detection::profile::{AdapterExclusion, OfficePattern, PatternIndex};
use rollcall_detection::snapshot::{
    Adapter, AdapterIndex, CandidateIndex, Inspection, InspectionFailure, Snapshot,
    SuffixCandidate, SuffixSource, Win32ErrorCode,
};
use rollcall_detection::test_util::{candidate, exclusion_text};
use rollcall_report::{CandidateDiagnosis, DiagnoseReport};

use crate::harness::{Harness, HostRead, config_toml};

fn reading() -> ClockReading {
    let timestamp: Timestamp = "2026-12-11T14:30:05.123456789Z"
        .parse()
        .expect("a timestamp");
    let at = OffsetTimestamp::new(timestamp, offset(-5)).expect("a date in range");
    ClockReading::new(at, Some("America/New_York".to_owned()))
}

/// A harness whose clock and network both answer, the network with no adapters.
fn harness() -> Harness {
    let mut harness = Harness::new();
    harness.host.reading = Ok(reading());
    harness.host.inspection = Some(Inspection::Completed(Snapshot::new(Vec::new())));
    harness
}

fn report(result: Result<Report, InvocationError>) -> DiagnoseReport {
    match result {
        Ok(Report::Diagnose(report)) => report,
        other => panic!("expected a diagnose report: {other:?}"),
    }
}

/// The candidate, `is_admitted`, the text of `matching_pattern`, and `is_match`.
type CandidateRead<'report> = (SuffixCandidate, bool, Option<&'report str>, bool);

/// The adapter's name, its IPv4 addresses, the exclusion that applies to it, and its candidates.
type AdapterRead<'report> = (
    String,
    Vec<Ipv4Addr>,
    Option<AdapterExclusion>,
    Vec<CandidateRead<'report>>,
);

fn read_candidate(diagnosis: CandidateDiagnosis<'_>) -> CandidateRead<'_> {
    (
        diagnosis.candidate().clone(),
        diagnosis.is_admitted(),
        diagnosis.matching_pattern().map(OfficePattern::as_str),
        diagnosis.is_match(),
    )
}

fn read_adapters(report: &DiagnoseReport) -> Vec<AdapterRead<'_>> {
    report
        .adapters()
        .map(|diagnosis| {
            let adapter = diagnosis.adapter();
            (
                adapter.name().to_utf8().expect("a well-formed name"),
                adapter.ipv4().to_vec(),
                diagnosis.excluded_by().cloned(),
                diagnosis.candidates().map(read_candidate).collect(),
            )
        })
        .collect()
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_reports_every_adapter_exclusion_admission_and_match() {
    use SuffixSource::{Primary, Search};

    let mut harness = harness();
    harness.write_config(&config_toml(13).replace(
        r#"patterns = ["corp.example"]"#,
        r#"
patterns = ["other.example", "*.corp.example"]
admitted_sources = ["primary"]
adapter_exclusions = [{ name = "VPN" }]
"#,
    ));
    let [vpn, wired, wired_second, loopback] = [
        [10, 8, 0, 2],
        [192, 0, 2, 10],
        [192, 0, 2, 11],
        [127, 0, 0, 1],
    ]
    .map(Ipv4Addr::from);
    harness.host.inspection = Some(Inspection::Completed(Snapshot::new(vec![
        Adapter::new(
            "VPN".into(),
            "Example Tunnel Adapter".into(),
            vec![candidate("a.corp.example", Primary)],
            vec![vpn],
        ),
        Adapter::new(
            "Ethernet 5".into(),
            "Microsoft Hyper-V Network Adapter #3".into(),
            vec![
                candidate("b.corp.example", Search),
                candidate("home.example", Primary),
                candidate("C.Corp.Example.", Primary),
            ],
            vec![wired, wired_second],
        ),
        Adapter::new(
            "Loopback Pseudo-Interface 1".into(),
            "".into(),
            vec![candidate("", Primary)],
            vec![loopback],
        ),
    ])));

    let report = report(harness.run(&["diagnose"]).result);

    assert_eq!(report.clock(), &reading());
    let pattern = Some("*.corp.example");
    assert_eq!(
        read_adapters(&report),
        [
            (
                "VPN".to_owned(),
                vec![vpn],
                Some(AdapterExclusion::Name(exclusion_text("VPN"))),
                vec![(candidate("a.corp.example", Primary), true, pattern, false)],
            ),
            (
                "Ethernet 5".to_owned(),
                vec![wired, wired_second],
                None,
                vec![
                    (candidate("b.corp.example", Search), false, pattern, false),
                    (candidate("home.example", Primary), true, None, false),
                    (candidate("C.Corp.Example.", Primary), true, pattern, true),
                ],
            ),
            (
                "Loopback Pseudo-Interface 1".to_owned(),
                vec![loopback],
                None,
                vec![(candidate("", Primary), true, None, false)],
            ),
        ]
    );
    assert_eq!(report.verdict(), OfficeDetectionVerdict::Detected);
    assert_eq!(
        report.provenance(),
        Some(Provenance::new(
            AdapterIndex::new(1),
            CandidateIndex::new(2),
            PatternIndex::new(1),
        ))
    );
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_never_opens_store() {
    let harness = harness();
    report(harness.run(&["diagnose"]).result);
    harness.assert_store_absent();
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn capture_called_at_most_once() {
    let harness = harness();
    report(harness.run(&["diagnose"]).result);
    assert_eq!(harness.reads(), [HostRead::Clock, HostRead::Network]);
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_reports_inspection_failure_without_storing() {
    let step = || "get_adapters_addresses".parse().expect("a step name");
    let code = Win32ErrorCode::new(87).expect("a failure code");
    for expected in [
        InspectionFailure::new(step(), Some(code)),
        InspectionFailure::new(step(), None),
    ] {
        let mut harness = harness();
        harness.host.inspection = Some(Inspection::Failed(expected.clone()));
        let outcome = harness.run(&["diagnose"]);
        let Err(InvocationError::DiagnoseInspectionFailed { failure }) = &outcome.result else {
            panic!("expected an inspection failure: {outcome:?}");
        };
        assert_eq!(failure, &expected);
        harness.assert_store_absent();
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn unresolvable_timezone_touches_nothing() {
    let mut harness = harness();
    harness.host.reading = Err(ClockError::UnresolvableTimezone);
    let outcome = harness.run(&["diagnose"]);
    assert!(
        matches!(
            outcome.result,
            Err(InvocationError::Clock(ClockError::UnresolvableTimezone))
        ),
        "{outcome:?}"
    );
    assert_eq!(harness.reads(), [HostRead::Clock]);
    harness.assert_store_absent();
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn relative_config_path_resolves_against_working_directory() {
    let harness = harness();
    let args = ["rollcall", "--config", "own.toml", "diagnose"].map(Into::into);
    let expected = harness.path("wd").join("own.toml");

    let outcome = harness.run_args(&args);
    let Err(InvocationError::ConfigDocument { path, .. }) = &outcome.result else {
        panic!("expected a configuration-document failure: {outcome:?}");
    };
    assert_eq!(path, &expected);
    harness.assert_untouched();

    fs::write(expected, config_toml(13)).expect("the configuration is written");
    report(harness.run_args(&args).result);
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn default_config_is_beside_executable() {
    let harness = harness();
    fs::write(harness.path("wd/rollcall.toml"), "not the default").expect("a decoy is written");
    fs::write(harness.path("exe/rollcall.toml"), config_toml(13))
        .expect("the configuration is written");
    report(
        harness
            .run_args(&["rollcall".into(), "diagnose".into()])
            .result,
    );
}
