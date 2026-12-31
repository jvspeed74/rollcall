use std::ffi::OsString;
use std::fs;
use std::net::Ipv4Addr;
use std::path::Path;

use jiff::tz::offset;
use rollcall::{ClockError, InvocationError, Outcome, Report};
use rollcall_config::paths::UnusableBaseError;
use rollcall_core::time::{ClockReading, OffsetTimestamp};
use rollcall_detection::classify::OfficeDetectionVerdict;
use rollcall_detection::profile::{AdapterExclusion, ExclusionText, OfficePattern};
use rollcall_detection::snapshot::{
    Adapter, Inspection, InspectionFailure, Snapshot, SuffixCandidate, SuffixSource, Win32ErrorCode,
};
use rollcall_report::{AdapterDiagnosis, DiagnoseReport};

use crate::harness::{Harness, config_toml};

fn reading() -> ClockReading {
    let timestamp = "2026-12-11T14:30:05Z"
        .parse()
        .expect("a timestamp in RFC 3339 form");
    let at = OffsetTimestamp::new(timestamp, offset(-5)).expect("a local date in range");
    ClockReading::new(at, Some("America/New_York".to_owned()))
}

fn adapter(name: &str, candidates: &[(&str, SuffixSource)], ipv4: &[Ipv4Addr]) -> Adapter {
    let candidates = candidates
        .iter()
        .map(|&(value, source)| SuffixCandidate::new(value.into(), source))
        .collect();
    Adapter::new(name.into(), "".into(), candidates, ipv4.to_vec())
}

/// A harness whose clock can be read, and whose network returns `inspection` once.
fn harness(inspection: Inspection) -> Harness {
    let mut harness = Harness::new();
    harness.clock.reading = Ok(reading());
    harness.network.inspections.push_back(inspection);
    harness
}

fn empty_snapshot() -> Inspection {
    Inspection::Completed(Snapshot::new(Vec::new()))
}

fn diagnosed(outcome: &Outcome) -> &DiagnoseReport {
    match &outcome.result {
        Ok(Report::Diagnose(report)) => report,
        _ => panic!("expected a diagnosis: {outcome:?}"),
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_reports_every_adapter_exclusion_admission_and_match() {
    use SuffixSource::{Primary, Search};

    let vpn_address = Ipv4Addr::new(10, 8, 0, 2);
    let office_address = Ipv4Addr::new(10, 1, 2, 3);
    let mut harness = harness(Inspection::Completed(Snapshot::new(vec![
        adapter("VPN", &[("corp.example", Primary)], &[vpn_address]),
        adapter(
            "Ethernet 5",
            &[
                ("corp.example", Search),
                ("home.example", Primary),
                ("CORP.example.", Primary),
            ],
            &[office_address],
        ),
        adapter("Loopback Pseudo-Interface 1", &[], &[]),
    ])));
    harness.write_config(&config_toml(13).replace(
        "[locations]",
        "admitted_sources = [\"primary\"]\nadapter_exclusions = [{ description = \"Example Tunnel Adapter\" }, { name = \"VPN\" }]\n\n[locations]",
    ));

    let outcome = harness.run(&["diagnose"]);
    let report = diagnosed(&outcome);

    assert_eq!(report.clock(), &reading());
    let vpn = ExclusionText::new("VPN".to_owned()).expect("a nonempty text");
    let adapters: Vec<_> = report
        .adapters()
        .map(|diagnosis| {
            let name = diagnosis.adapter().name().to_utf8().expect("valid UTF-16");
            let excluded_by = diagnosis.excluded_by().cloned();
            (name, excluded_by, diagnosis.adapter().ipv4().to_vec())
        })
        .collect();
    assert_eq!(
        adapters,
        [
            (
                "VPN".to_owned(),
                Some(AdapterExclusion::Name(vpn)),
                vec![vpn_address]
            ),
            ("Ethernet 5".to_owned(), None, vec![office_address]),
            ("Loopback Pseudo-Interface 1".to_owned(), None, vec![]),
        ]
    );

    // Each candidate as (admitted, pattern it fits, decided the verdict).
    let candidates: Vec<Vec<_>> = report
        .adapters()
        .map(AdapterDiagnosis::candidates)
        .map(|candidates| {
            candidates
                .map(|candidate| {
                    let pattern = candidate.matching_pattern().map(OfficePattern::as_str);
                    (candidate.is_admitted(), pattern, candidate.is_match())
                })
                .collect()
        })
        .collect();
    let corp = Some("corp.example");
    assert_eq!(
        candidates,
        [
            vec![(true, corp, false)],
            vec![
                (false, corp, false),
                (true, None, false),
                (true, corp, true)
            ],
            vec![],
        ]
    );

    assert_eq!(report.verdict(), OfficeDetectionVerdict::Detected);
    let provenance = report.provenance().expect("a match has provenance");
    assert_eq!(
        (
            provenance.adapter().get(),
            provenance.candidate().get(),
            provenance.pattern().get()
        ),
        (1, 2, 0)
    );
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_never_opens_store() {
    let mut harness = harness(empty_snapshot());

    let outcome = harness.run(&["diagnose"]);

    assert_eq!(
        diagnosed(&outcome).verdict(),
        OfficeDetectionVerdict::NotDetected
    );
    let left: Vec<OsString> = fs::read_dir(harness.path("cfg"))
        .expect("the configuration directory is readable")
        .map(|entry| entry.expect("a directory entry").file_name())
        .collect();
    assert_eq!(left, ["rollcall.toml"], "diagnose created a file");
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn diagnose_reports_inspection_failure_without_storing() {
    let code = Win32ErrorCode::new(87).expect("a nonzero code");
    for os_error in [Some(code), None] {
        let step = "adapters".parse().expect("a valid step name");
        let expected = InspectionFailure::new(step, os_error);
        let mut harness = harness(Inspection::Failed(expected.clone()));

        let outcome = harness.run(&["diagnose"]);

        let Err(InvocationError::DiagnoseInspectionFailed { failure }) = &outcome.result else {
            panic!("expected an inspection failure: {outcome:?}");
        };
        assert_eq!(failure, &expected);
        harness.assert_no_store();
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn unresolvable_timezone_touches_nothing() {
    let mut harness = harness(empty_snapshot());
    harness.clock.reading = Err(ClockError::UnresolvableTimezone);

    let outcome = harness.run(&["diagnose"]);

    assert!(
        matches!(
            outcome.result,
            Err(InvocationError::Clock(ClockError::UnresolvableTimezone))
        ),
        "{outcome:?}"
    );
    assert_eq!(harness.clock.calls.get(), 1, "clock calls");
    assert_eq!(harness.network.calls, 0, "network calls");
    harness.assert_no_store();
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn relative_config_path_resolves_against_working_directory() {
    let mut harness = harness(empty_snapshot());
    fs::write(harness.path("wd/office.toml"), config_toml(13)).expect("the document is written");

    let outcome =
        harness.run_args(&["rollcall", "--config", "office.toml", "diagnose"].map(Into::into));

    diagnosed(&outcome);
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn default_config_is_beside_executable() {
    let mut harness = harness(empty_snapshot());
    fs::write(harness.path("exe/rollcall.toml"), config_toml(13)).expect("the document is written");

    let outcome = harness.run_args(&["rollcall", "diagnose"].map(Into::into));

    diagnosed(&outcome);
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn unusable_directory_fails_only_a_run_that_needs_it() {
    // An absolute `--config` needs neither directory.
    let mut harness = harness(empty_snapshot());
    harness.environment.working_dir = "work".into();
    harness.environment.exe_dir = "exe".into();
    diagnosed(&harness.run(&["diagnose"]));

    // The default document needs only the directory of the executable.
    let mut harness = self::harness(empty_snapshot());
    harness.environment.working_dir = "work".into();
    fs::write(harness.path("exe/rollcall.toml"), config_toml(13)).expect("the document is written");
    diagnosed(&harness.run_args(&["rollcall", "diagnose"].map(Into::into)));

    let mut harness = Harness::new();
    harness.environment.exe_dir = "exe".into();
    let outcome = harness.run_args(&["rollcall", "diagnose"].map(Into::into));
    let Err(InvocationError::DefaultConfigPath(UnusableBaseError(directory))) = &outcome.result
    else {
        panic!("expected an unusable executable directory: {outcome:?}");
    };
    assert_eq!(directory, Path::new("exe"));
    harness.assert_untouched();
}
