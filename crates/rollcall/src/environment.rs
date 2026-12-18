#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::path::{Path, PathBuf};

use rollcall_config::paths::HostPaths;

use crate::error::InvocationError;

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

    pub fn read() -> Result<Self, InvocationError> {
        todo!()
    }

    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn host_paths(&self, config_dir: &Path) -> HostPaths {
        todo!()
    }
}
