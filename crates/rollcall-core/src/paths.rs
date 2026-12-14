//! Directory settings and their resolution (D6, D14).

#![expect(unused_variables, reason = "scaffold")]

use std::path::{Path, PathBuf};

/// A directory as written in the configuration document or on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySetting(String);

/// What a directory is used for; UNC paths are rejected for the store only (D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryUse {
    Store,
    Backup,
}

/// The host directories that relative and profile paths resolve against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostPaths {
    pub config_dir: PathBuf,
    pub working_dir: PathBuf,
    pub profile_dir: Option<PathBuf>,
}

/// An absolute directory that passed validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDirectory(PathBuf);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DirectoryError {
    #[error("directory is empty")]
    Empty,
    #[error("`{0}` is root-relative, drive-relative, or a device path")]
    AmbiguousForm(String),
    #[error("`{0}` has a profile reference without a separator and a path after it")]
    IncompleteProfileReference(String),
    #[error("`{0}` has a `%...%` token; only `~` and `%USERPROFILE%` are recognized")]
    UnknownToken(String),
    #[error("`{0}` refers to the profile directory, and the host has none")]
    NoProfileDirectory(String),
    #[error("`{0}` is a UNC path, which the store directory does not accept")]
    UncStore(String),
}

impl DirectorySetting {
    /// # Errors
    ///
    /// Returns [`DirectoryError`] if `text` has a form that D6 rejects.
    pub fn parse(text: &str) -> Result<Self, DirectoryError> {
        todo!()
    }
}

impl HostPaths {
    /// Resolves a configuration setting against `config_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`DirectoryError`] if the setting cannot resolve for `usage`.
    pub fn resolve_setting(
        &self,
        setting: &DirectorySetting,
        usage: DirectoryUse,
    ) -> Result<ResolvedDirectory, DirectoryError> {
        todo!()
    }

    /// Resolves a command-line path against `working_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`DirectoryError`] if the path cannot resolve for `usage`.
    pub fn resolve_argument(
        &self,
        setting: &DirectorySetting,
        usage: DirectoryUse,
    ) -> Result<ResolvedDirectory, DirectoryError> {
        todo!()
    }
}

impl ResolvedDirectory {
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> HostPaths {
        HostPaths {
            config_dir: PathBuf::from(r"C:\config"),
            working_dir: PathBuf::from(r"C:\work"),
            profile_dir: Some(PathBuf::from(r"C:\Users\me")),
        }
    }

    fn resolve(
        host: &HostPaths,
        text: &str,
        usage: DirectoryUse,
    ) -> Result<ResolvedDirectory, DirectoryError> {
        DirectorySetting::parse(text).and_then(|setting| host.resolve_setting(&setting, usage))
    }

    fn assert_resolves(text: &str, expected: &str) {
        let directory = resolve(&host(), text, DirectoryUse::Store).unwrap();
        assert_eq!(directory.as_path(), Path::new(expected), "input {text:?}");
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_keeps_absolute_forms() {
        for text in [r"C:\data", r"\\?\C:\data"] {
            assert_resolves(text, text);
        }
        assert!(resolve(&host(), r"\\server\share\data", DirectoryUse::Backup).is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_resolves_relative_setting_against_config_directory() {
        assert_resolves("data", r"C:\config\data");
        assert_resolves(r"data\~\x", r"C:\config\data\~\x");
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_resolves_relative_argument_against_working_directory() {
        let setting = DirectorySetting::parse("data").unwrap();
        let directory = host()
            .resolve_argument(&setting, DirectoryUse::Backup)
            .unwrap();
        assert_eq!(directory.as_path(), Path::new(r"C:\work\data"));
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_resolves_profile_references() {
        for text in [
            r"~\data",
            "~/data",
            r"%USERPROFILE%\data",
            "%userprofile%/data",
        ] {
            assert_resolves(text, r"C:\Users\me\data");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_rejects_ambiguous_forms() {
        for text in [
            r"\data",
            "C:data",
            r"\\.\C:\data",
            "~",
            "%USERPROFILE%",
            r"~user\data",
            "~data",
            "%USERPROFILE%data",
        ] {
            assert!(
                resolve(&host(), text, DirectoryUse::Store).is_err(),
                "input {text:?}"
            );
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_unknown_token_error_names_the_recognized_tokens() {
        let error = resolve(&host(), r"%APPDATA%\data", DirectoryUse::Store).unwrap_err();
        let message = error.to_string();
        assert!(message.contains('~') && message.contains("%USERPROFILE%"));
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_profile_reference_without_profile_directory_fails() {
        let host = HostPaths {
            profile_dir: None,
            ..host()
        };
        assert!(resolve(&host, r"~\data", DirectoryUse::Store).is_err());
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_accepts_unc_for_backup_only() {
        for text in [r"\\server\share\data", r"\\?\UNC\server\share\data"] {
            assert!(
                resolve(&host(), text, DirectoryUse::Store).is_err(),
                "input {text:?}"
            );
            assert!(
                resolve(&host(), text, DirectoryUse::Backup).is_ok(),
                "input {text:?}"
            );
        }
    }
}
