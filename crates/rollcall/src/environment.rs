#![expect(
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::path::PathBuf;

use rollcall_config::paths::{ExecutableDirectory, PathError, ProfileDirectory, WorkingDirectory};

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

    /// Returns the working directory as the base of a relative command-line path.
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn working_directory(&self) -> Result<WorkingDirectory, PathError> {
        todo!()
    }

    /// Returns the profile directory, or `None` when the host reports none or reports one that
    /// is not absolute. // FIXME: docstring not accurate on `None` path
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn profile_directory(&self) -> Option<ProfileDirectory> {
        todo!()
    }

    /// Returns the directory of the executable, where the default configuration document is.
    #[expect(dead_code, reason = "scaffold")]
    pub(crate) fn executable_directory(&self) -> Result<ExecutableDirectory, PathError> {
        todo!()
    }
}
