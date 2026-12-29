use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use rollcall::{Clock, ClockError, HostEnvironment, NetworkSource, Outcome, run};
use rollcall_core::time::ClockReading;
use rollcall_detection::snapshot::Inspection;
use tempfile::TempDir;

pub const OPERATIONS: [&[&str]; 11] = [
    &["sample"],
    &["diagnose"],
    &["summary"],
    &["list", "2026-12-09", "2026-12-11"],
    &["override", "set", "2026-12-11", "remote"],
    &["override", "remove", "2026-12-11"],
    &["override", "list"],
    &["holiday", "add", "2026-12-25"],
    &["holiday", "remove", "2026-12-25"],
    &["holiday", "list"],
    &["backup"],
];

pub const INVALID_INPUTS: [&[&str]; 11] = [
    &["sample", "--unknown"],
    &["diagnose", "--unknown"],
    &["summary", "--quarter", "Q5::2026"],
    &["list", "2026-12-11", "2026-12-09"],
    &["override", "set", "2026-12-11", "absent"],
    &["override", "remove", "tomorrow"],
    &[
        "override",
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

/// One read of a replaced source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRead {
    Clock,
    Network,
}

/// A clock and a network that give scripted answers and write each read to one journal, so that a
/// test sees the order of the reads as well as their number.
pub struct FakeHost {
    pub reading: Result<ClockReading, ClockError>,
    pub inspection: Option<Inspection>,
    reads: RefCell<Vec<HostRead>>,
}

pub struct FixedClock<'host>(&'host FakeHost);

impl Clock for FixedClock<'_> {
    fn capture(self) -> Result<ClockReading, ClockError> {
        self.0.reads.borrow_mut().push(HostRead::Clock);
        self.0.reading.clone()
    }
}

pub struct FakeNetwork<'host>(&'host FakeHost);

impl NetworkSource for FakeNetwork<'_> {
    fn inspect(self) -> Inspection {
        self.0.reads.borrow_mut().push(HostRead::Network);
        self.0
            .inspection
            .clone()
            .expect("an inspection is scripted for a run that makes one")
    }
}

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
    pub host: FakeHost,
}

impl Harness {
    pub fn new() -> Self {
        let root = tempfile::tempdir().expect("a temporary directory");
        for name in ["cfg", "wd", "profile", "exe"] {
            fs::create_dir(root.path().join(name)).expect("a directory under the temporary one");
        }
        let environment = HostEnvironment {
            working_dir: root.path().join("wd"),
            profile_dir: Some(root.path().join("profile")),
            exe_dir: root.path().join("exe"),
            tz_set: false,
        };
        let harness = Self {
            root,
            environment,
            host: FakeHost {
                reading: Err(ClockError::UnresolvableTimezone),
                inspection: None,
                reads: RefCell::default(),
            },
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

    pub fn run(&self, operation: &[&str]) -> Outcome {
        let mut args: Vec<OsString> = vec![
            "rollcall".into(),
            "--config".into(),
            self.path("cfg/rollcall.toml").into(),
        ];
        args.extend(operation.iter().map(OsString::from));
        self.run_args(&args)
    }

    pub fn run_args(&self, args: &[OsString]) -> Outcome {
        run(
            args,
            &self.environment,
            FixedClock(&self.host),
            FakeNetwork(&self.host),
        )
    }

    /// Returns every read of the clock and the network, in the order they were made.
    pub fn reads(&self) -> Vec<HostRead> {
        self.host.reads.borrow().clone()
    }

    pub fn assert_untouched(&self) {
        assert_eq!(self.reads(), [], "clock and network reads");
        self.assert_store_absent();
    }

    /// Asserts that no store was opened under the configuration `cfg/rollcall.toml`. Opening one
    /// creates its directory.
    pub fn assert_store_absent(&self) {
        assert!(
            !self.path("cfg/store").exists(),
            "the store directory exists"
        );
    }
}
