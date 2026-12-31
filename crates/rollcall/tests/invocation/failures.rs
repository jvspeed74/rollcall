use std::ffi::OsString;

use rollcall::{InvocationError, Report};
use rollcall_config::paths::PathError;

use crate::harness::{Harness, INVALID_INPUTS, OPERATIONS, config_toml};

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn invalid_configuration_touches_nothing() {
    for operation in OPERATIONS {
        let mut harness = Harness::new();
        harness.write_config(&config_toml(93));
        let outcome = harness.run(operation);
        let Err(InvocationError::Config { path, .. }) = &outcome.result else {
            panic!("expected an invalid configuration: {operation:?}: {outcome:?}");
        };
        assert_eq!(path, &harness.path(r"cfg\rollcall.toml"));
        harness.assert_untouched();
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn invalid_input_is_reported_before_an_invalid_configuration() {
    for operation in INVALID_INPUTS {
        let mut harness = Harness::new();
        harness.write_config(&config_toml(93));
        let outcome = harness.run(operation);
        assert!(
            matches!(
                outcome.result,
                Err(InvocationError::Usage(_)
                    | InvocationError::Input(_)
                    | InvocationError::DestinationPath(_))
            ),
            "{operation:?}: {outcome:?}"
        );
        harness.assert_untouched();
    }
}

#[test]
fn tz_set_fails_in_stage_1() {
    for operation in OPERATIONS {
        let mut harness = Harness::new();
        // The configuration is invalid too, so only a refusal that comes first reports `TZ`.
        harness.write_config(&config_toml(93));
        harness.environment.tz_set = true;
        let outcome = harness.run(operation);
        assert!(
            matches!(outcome.result, Err(InvocationError::TzSet)),
            "{operation:?}: {outcome:?}"
        );
        harness.assert_untouched();
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn missing_default_config_names_the_path_checked() {
    let mut harness = Harness::new();
    let outcome = harness.run_args(&["rollcall".into(), "sample".into()]);
    let Err(InvocationError::ConfigDocument { path, .. }) = &outcome.result else {
        panic!("expected a configuration-document failure: {outcome:?}");
    };
    assert_eq!(path, &harness.path("exe").join("rollcall.toml"));
    harness.assert_untouched();
}

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn backup_destination_needing_a_profile_directory_fails_in_stage_1() {
    let mut harness = Harness::new();
    harness.environment.profile_dir = None;
    let outcome = harness.run(&["backup", "--destination", r"~\data"]);
    assert!(
        matches!(
            &outcome.result,
            Err(InvocationError::DestinationPath(PathError::NoProfileDirectory(text)))
                if text == r"~\data"
        ),
        "{outcome:?}"
    );
    harness.assert_untouched();
}

#[test]
fn rejected_destination_is_reported_before_a_rejected_config_path() {
    let mut harness = Harness::new();
    let config = ["rollcall", "--config", "C:config"];
    let both = config
        .into_iter()
        .chain(["backup", "--destination", "C:data"]);
    let config_only = config.into_iter().chain(["backup"]);

    let outcome = harness.run_args(&both.map(Into::into).collect::<Vec<_>>());
    let Err(error @ InvocationError::DestinationPath(PathError::AmbiguousForm(text))) =
        &outcome.result
    else {
        panic!("expected a rejected destination: {outcome:?}");
    };
    assert_eq!(text, "C:data");
    assert!(error.to_string().contains("`--destination`"), "{error}");

    let outcome = harness.run_args(&config_only.map(Into::into).collect::<Vec<_>>());
    let Err(error @ InvocationError::ConfigPath(PathError::AmbiguousForm(text))) = &outcome.result
    else {
        panic!("expected a rejected configuration path: {outcome:?}");
    };
    assert_eq!(text, "C:config");
    assert!(error.to_string().contains("`--config`"), "{error}");

    harness.assert_untouched();
}

#[test]
fn tz_set_is_reported_before_a_rejected_path() {
    for args in [
        &["rollcall", "--config", "C:data", "diagnose"][..],
        &["rollcall", "backup", "--destination", "C:data"],
    ] {
        let mut harness = Harness::new();
        harness.environment.tz_set = true;
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let outcome = harness.run_args(&args);
        assert!(
            matches!(outcome.result, Err(InvocationError::TzSet)),
            "{args:?}: {outcome:?}"
        );
        harness.assert_untouched();
    }
}

#[test]
fn rejected_date_is_reported_before_tz_set() {
    let mut harness = Harness::new();
    harness.environment.tz_set = true;
    let outcome = harness.run(&["holiday", "add", "2026-13-01"]);
    let Err(InvocationError::Input(error)) = &outcome.result else {
        panic!("expected a rejected date: {outcome:?}");
    };
    assert!(error.to_string().contains("2026-13-01"), "{error}");
    harness.assert_untouched();
}

#[test]
fn help_and_version_succeed_without_configuration_while_tz_is_set() {
    for flag in ["--help", "--version"] {
        let mut harness = Harness::new();
        harness.environment.tz_set = true;
        let outcome = harness.run_args(&["rollcall".into(), flag.into()]);
        assert!(
            matches!(outcome.result, Ok(Report::HelpOrVersion(_))),
            "{flag}: {outcome:?}"
        );
        harness.assert_untouched();
    }
}
