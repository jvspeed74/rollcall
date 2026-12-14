//! The test doubles, the configuration builder, and the arguments of every operation.

use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use rollcall::{Clock, ClockError, HostEnvironment, NetworkSource, Outcome, run};
use rollcall_core::detection::snapshot::Inspection;
use rollcall_core::time::ClockReading;
use tempfile::TempDir;

/// Valid arguments for each of the 11 operations.
pub const OPERATIONS: [&[&str]; 11] = [
    &["sample"],
    &["diagnose"],
    &["quarter", "2026-12-11"],
    &["history", "2026-12-09", "2026-12-11"],
    &["correction", "set", "2026-12-11", "remote"],
    &["correction", "remove", "2026-12-11"],
    &["correction", "list"],
    &["holiday", "add", "2026-12-25"],
    &["holiday", "remove", "2026-12-25"],
    &["holiday", "list"],
    &["backup"],
];

/// The same operations, each with one invalid input.
pub const INVALID_INPUTS: [&[&str]; 11] = [
    &["sample", "--unknown"],
    &["diagnose", "--unknown"],
    &["quarter", "2026-02-30"],
    &["history", "2026-12-11", "2026-12-09"],
    &["correction", "set", "2026-12-11", "absent"],
    &["correction", "remove", "tomorrow"],
    &[
        "correction",
        "list",
        "--from",
        "2026-12-11",
        "--to",
        "2026-12-09",
    ],
    &["holiday", "add", "2026-13-01"],
    &["holiday", "remove", "tomorrow"],
    &["holiday", "list", "--unknown"],
    &["backup", "--destination", "C:data"],
];

pub struct FixedClock {
    pub calls: Cell<u32>,
    pub reading: Result<ClockReading, ClockError>,
}

impl Clock for FixedClock {
    fn capture(&self) -> Result<ClockReading, ClockError> {
        self.calls.set(self.calls.get() + 1);
        self.reading.clone()
    }
}

#[derive(Default)]
pub struct FakeNetwork {
    pub calls: u32,
    pub inspections: VecDeque<Inspection>,
}

impl NetworkSource for FakeNetwork {
    fn inspect(&mut self) -> Inspection {
        self.calls += 1;
        self.inspections
            .pop_front()
            .expect("an inspection is scripted for every call")
    }
}

/// The TOML document, with `quota` as the quarterly quota.
pub fn config_toml(quota: i64) -> String {
    format!(
        r#"
[reporting]
quarterly_quota = {quota}
daily_threshold = 2

[detection]
patterns = ["corp.example"]

[locations]
store_directory = 'store'
backup_directory = 'backup'
"#
    )
}

pub struct Harness {
    root: TempDir,
    pub environment: HostEnvironment,
    pub clock: FixedClock,
    pub network: FakeNetwork,
}

impl Harness {
    /// A temporary tree with a valid configuration document at `cfg/rollcall.toml`.
    pub fn new() -> Self {
        let root = tempfile::tempdir().expect("a temporary directory");
        for name in ["cfg", "wd", "profile", "exe"] {
            fs::create_dir(root.path().join(name)).expect("a directory under the temporary one");
        }
        let environment = HostEnvironment::new(
            root.path().join("wd"),
            Some(root.path().join("profile")),
            root.path().join("exe"),
            false,
        );
        let harness = Self {
            root,
            environment,
            clock: FixedClock {
                calls: Cell::new(0),
                reading: Err(ClockError::UnresolvableTimezone),
            },
            network: FakeNetwork::default(),
        };
        harness.write_config(&config_toml(13));
        harness
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    pub fn write_config(&self, text: &str) {
        fs::write(self.path("cfg/rollcall.toml"), text).expect("the configuration is written");
    }

    /// Runs `operation` with `--config` naming the harness document.
    pub fn run(&mut self, operation: &[&str]) -> Outcome {
        let mut args: Vec<OsString> = vec![
            "rollcall".into(),
            "--config".into(),
            self.path("cfg/rollcall.toml").into(),
        ];
        args.extend(operation.iter().map(OsString::from));
        self.run_args(&args)
    }

    /// Runs exactly `args`.
    pub fn run_args(&mut self, args: &[OsString]) -> Outcome {
        run(args, &self.environment, &self.clock, &mut self.network)
    }

    /// Stage 1 failed before the clock, the network, or the store was touched.
    pub fn assert_untouched(&self) {
        assert_eq!(self.clock.calls.get(), 0, "clock calls");
        assert_eq!(self.network.calls, 0, "network calls");
        assert!(
            !self.path("cfg/store").exists(),
            "the store directory exists"
        );
    }
}
