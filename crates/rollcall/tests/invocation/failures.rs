use rollcall::{InvocationError, Report};

use crate::harness::{Harness, INVALID_INPUTS, OPERATIONS, config_toml};

#[test]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn invalid_configuration_touches_nothing() {
    for operation in OPERATIONS {
        let harness = Harness::new();
        harness.write_config(&config_toml(93));
        let outcome = harness.run(operation);
        assert!(
            matches!(outcome.result, Err(InvocationError::Config { .. })),
            "{operation:?}: {outcome:?}"
        );
        harness.assert_untouched();
    }
}

#[test]
#[cfg_attr(windows, ignore = "scaffold")]
#[cfg_attr(not(windows), ignore = "directory resolution passes only on Windows")]
fn invalid_input_touches_nothing() {
    for operation in INVALID_INPUTS {
        let harness = Harness::new();
        let outcome = harness.run(operation);
        assert!(
            matches!(
                outcome.result,
                Err(InvocationError::Usage(_)
                    | InvocationError::Input(_)
                    | InvocationError::Path(_))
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
    let harness = Harness::new();
    let outcome = harness.run_args(&["rollcall".into(), "sample".into()]);
    let Err(InvocationError::ConfigDocument { path, .. }) = &outcome.result else {
        panic!("expected a configuration-document failure: {outcome:?}");
    };
    assert_eq!(path, &harness.path("exe").join("rollcall.toml"));
    harness.assert_untouched();
}

#[test]
#[ignore = "scaffold"]
fn backup_destination_needing_a_profile_directory_fails_in_stage_1() {
    let mut harness = Harness::new();
    harness.environment.profile_dir = None;
    let outcome = harness.run(&["backup", "--destination", r"~\data"]);
    assert!(
        matches!(outcome.result, Err(InvocationError::Path(_))),
        "{outcome:?}"
    );
    harness.assert_untouched();
}

#[test]
fn help_and_version_are_results_and_a_missing_operation_is_a_failure() {
    let harness = Harness::new();
    for argument in ["--help", "--version"] {
        let outcome = harness.run_args(&["rollcall".into(), argument.into()]);
        assert!(
            matches!(outcome.result, Ok(Report::HelpOrVersion(_))),
            "{argument}: {outcome:?}"
        );
    }
    let outcome = harness.run_args(&["rollcall".into()]);
    assert!(
        matches!(outcome.result, Err(InvocationError::Usage(_))),
        "{outcome:?}"
    );
    harness.assert_untouched();
}
