//! Tests that read the real host.

#![cfg(windows)]

use std::process::Command;

use rollcall::HostEnvironment;

#[test]
#[ignore = "scaffold"]
fn host_environment_reads_userprofile() {
    let environment = HostEnvironment::read().expect("the host directories are readable");
    assert_eq!(
        environment.profile_dir,
        std::env::var_os("USERPROFILE").map(Into::into)
    );
}

#[test]
#[ignore = "scaffold"]
fn host_environment_read_detects_tz() {
    // No document exists at this path, so the run fails whatever sits beside the executable.
    let root = tempfile::tempdir().expect("a temporary directory");
    let missing = root.path().join("rollcall.toml");
    let refusal = |tz: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rollcall"));
        command.arg("--config").arg(&missing).arg("diagnose");
        match tz {
            Some(value) => command.env("TZ", value),
            None => command.env_remove("TZ"),
        };
        let output = command.output().expect("the built binary runs");
        assert!(!output.status.success(), "the named document is missing");
        String::from_utf8_lossy(&output.stderr).contains("TZ environment variable")
    };
    assert!(refusal(Some("UTC")));
    assert!(refusal(Some("")));
    assert!(!refusal(None));
}
