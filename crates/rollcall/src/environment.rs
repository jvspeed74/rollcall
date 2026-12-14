//! What the shell reads from the host before anything else (stage 1a).

#![expect(unused_variables, clippy::needless_pass_by_value, reason = "scaffold")]

use std::io;
use std::path::{Path, PathBuf};

use rollcall_core::paths::HostPaths;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEnvironment {
    pub working_dir: PathBuf,
    pub profile_dir: Option<PathBuf>,
    pub exe_dir: PathBuf,
    pub tz_set: bool,
}

impl HostEnvironment {
    #[must_use]
    pub fn new(
        working_dir: PathBuf,
        profile_dir: Option<PathBuf>,
        exe_dir: PathBuf,
        tz_set: bool,
    ) -> Self {
        todo!()
    }

    /// Reads the host: `USERPROFILE`, whether `TZ` is present, and both directories.
    ///
    /// # Errors
    ///
    /// Returns an error if the working or executable directory cannot be read.
    pub fn read() -> io::Result<Self> {
        todo!()
    }

    /// The directories that paths resolve against, for a document in `config_dir`.
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn host_paths(&self, config_dir: &Path) -> HostPaths {
        todo!()
    }
}
