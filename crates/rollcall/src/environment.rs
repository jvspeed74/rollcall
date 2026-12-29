use std::path::PathBuf;

use rollcall_config::paths::{ExecutableDirectory, PathError, ProfileDirectory, WorkingDirectory};

use crate::error::InvocationError;

/// The facts about the process and its host that an invocation depends on, gathered once before
/// it starts.
///
/// The directories are kept as the host reports them. Each is checked only when an invocation
/// needs it as the base of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEnvironment {
    pub working_dir: PathBuf,
    /// `None` if the host names no profile directory.
    pub profile_dir: Option<PathBuf>,
    /// The directory that holds the running executable.
    pub exe_dir: PathBuf,
    /// Whether the `TZ` environment variable is present, even with an empty value.
    pub tz_set: bool,
}

impl HostEnvironment {
    #[expect(clippy::missing_errors_doc, reason = "scaffold")]
    pub fn read() -> Result<Self, InvocationError> {
        todo!()
    }

    /// Returns the working directory as the base of a relative command-line path.
    pub(crate) fn working_directory(&self) -> Result<WorkingDirectory, PathError> {
        WorkingDirectory::new(self.working_dir.clone())
    }

    /// Returns the profile directory, or `None` if the host names none or names one that cannot
    /// serve as a base.
    pub(crate) fn profile_directory(&self) -> Option<ProfileDirectory> {
        ProfileDirectory::new(self.profile_dir.clone()?).ok()
    }

    /// Returns the directory of the executable, where the default configuration document is.
    pub(crate) fn executable_directory(&self) -> Result<ExecutableDirectory, PathError> {
        ExecutableDirectory::new(self.exe_dir.clone())
    }
}
