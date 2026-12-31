use std::path::PathBuf;

use rollcall_config::paths::{
    ExecutableDirectory, ProfileDirectory, UnusableBaseError, WorkingDirectory,
};

use crate::error::InvocationError;

/// The facts of the host that an invocation depends on, as the host reports them.
///
/// Nothing here is checked when the value is built. An unusable directory fails only an invocation
/// with a path that needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEnvironment {
    pub working_dir: PathBuf,
    pub profile_dir: Option<PathBuf>,
    // FIXME: `executable_directory` and `ExecutableDirectory` spell the word out. Rename the field
    // to `executable_dir`, and delete this comment.
    pub exe_dir: PathBuf,
    /// Whether the environment sets `TZ`, even to an empty value.
    pub tz_set: bool,
}

impl HostEnvironment {
    #[expect(clippy::missing_errors_doc, reason = "scaffold")]
    pub fn read() -> Result<Self, InvocationError> {
        todo!()
    }

    /// Returns the working directory as the base of a relative command-line path.
    pub(crate) fn working_directory(&self) -> Result<WorkingDirectory, UnusableBaseError> {
        WorkingDirectory::new(self.working_dir.clone())
    }

    /// Returns the profile directory, or `None` when the host reports none or reports one that
    /// cannot serve as a base.
    pub(crate) fn profile_directory(&self) -> Option<ProfileDirectory> {
        ProfileDirectory::new(self.profile_dir.clone()?).ok()
    }

    /// Returns the directory of the executable, where the default configuration document is.
    pub(crate) fn executable_directory(&self) -> Result<ExecutableDirectory, UnusableBaseError> {
        ExecutableDirectory::new(self.exe_dir.clone())
    }
}
