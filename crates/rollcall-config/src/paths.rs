#![expect(unused_variables, clippy::missing_errors_doc, reason = "scaffold")]

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySetting(String);

/// The host directories that directory settings resolve against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostPaths {
    /// The directory of the configuration document, the base of a relative setting.
    pub config_dir: PathBuf,
    /// The caller's working directory, the base of a relative command-line path.
    pub working_dir: PathBuf,
    /// The base of `~` and `%USERPROFILE%`.
    ///
    /// Resolving either token fails when this is `None` or not absolute.
    pub profile_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreDirectory(PathBuf);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupDirectory(PathBuf);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DirectoryError {
    #[error("directory is empty")]
    Empty,
    #[error("`{0}` is root-relative, drive-relative, or a device path")]
    AmbiguousForm(String),
    #[error("`{0}` has a `.` or `..` segment")]
    DotSegment(String),
    #[error("`{0}` has a profile reference without a separator and a path after it")]
    IncompleteProfileReference(String),
    #[error("`{0}` has a `%...%` token; only `~` and `%USERPROFILE%` are recognized")]
    UnknownToken(String),
    #[error("`{0}` refers to the profile directory, and the host has none")]
    NoProfileDirectory(String),
    #[error("`{0}` is a UNC path, which the store directory does not accept")]
    UncStore(String),
    #[error("`{0}` does not resolve to an absolute directory")]
    UnusableBase(String),
}

impl DirectorySetting {
    pub fn parse(text: &str) -> Result<Self, DirectoryError> {
        todo!()
    }
}

impl HostPaths {
    /// Resolves the store directory; a relative `setting` joins `config_dir`.
    ///
    /// Rejects a UNC result, including one reached through a UNC base.
    pub fn resolve_store(
        &self,
        setting: &DirectorySetting,
    ) -> Result<StoreDirectory, DirectoryError> {
        todo!()
    }

    /// Resolves the configured backup directory; a relative `setting` joins `config_dir`.
    ///
    /// Unlike [`resolve_store`](Self::resolve_store), accepts a UNC result.
    pub fn resolve_backup(
        &self,
        setting: &DirectorySetting,
    ) -> Result<BackupDirectory, DirectoryError> {
        todo!()
    }

    /// Resolves a command-line backup destination; a relative `argument` joins `working_dir`.
    ///
    /// Unlike [`resolve_store`](Self::resolve_store), accepts a UNC result.
    pub fn resolve_backup_argument(
        &self,
        argument: &DirectorySetting,
    ) -> Result<BackupDirectory, DirectoryError> {
        todo!()
    }
}

impl StoreDirectory {
    #[expect(dead_code, clippy::needless_pass_by_value, reason = "scaffold")]
    fn new(joined: PathBuf) -> Result<Self, DirectoryError> {
        todo!()
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl BackupDirectory {
    #[expect(dead_code, clippy::needless_pass_by_value, reason = "scaffold")]
    fn new(joined: PathBuf) -> Result<Self, DirectoryError> {
        todo!()
    }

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

    fn store(host: &HostPaths, text: &str) -> Result<StoreDirectory, DirectoryError> {
        DirectorySetting::parse(text).and_then(|setting| host.resolve_store(&setting))
    }

    fn backup(host: &HostPaths, text: &str) -> Result<BackupDirectory, DirectoryError> {
        DirectorySetting::parse(text).and_then(|setting| host.resolve_backup(&setting))
    }

    fn assert_resolves(text: &str, expected: &str) {
        let directory = store(&host(), text).unwrap();
        assert_eq!(directory.as_path(), Path::new(expected), "input {text:?}");
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_keeps_absolute_forms() {
        for text in [r"C:\data", r"\\?\C:\data"] {
            assert_resolves(text, text);
        }
        assert!(backup(&host(), r"\\server\share\data").is_ok());
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_resolves_relative_setting_against_config_directory() {
        assert_resolves("data", r"C:\config\data");
        assert_resolves(r"data\~\x", r"C:\config\data\~\x");
        let directory = backup(&host(), "data").unwrap();
        assert_eq!(directory.as_path(), Path::new(r"C:\config\data"));
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_resolves_relative_argument_against_working_directory() {
        let argument = DirectorySetting::parse("data").unwrap();
        let directory = host().resolve_backup_argument(&argument).unwrap();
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
            "",
            r"\data",
            "/data",
            "C:data",
            r"\\.\C:\data",
            "~",
            "%USERPROFILE%",
            r"~user\data",
            "~data",
            "%USERPROFILE%data",
            r"data\%APPDATA%",
        ] {
            assert!(store(&host(), text).is_err(), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_rejects_dot_segments() {
        for text in [
            ".",
            "..",
            "./data",
            r"..\data",
            "data/..",
            r"data\.\x",
            r"data\..\x",
            r"C:\data\..\x",
            r"~\..\x",
            "%USERPROFILE%/../x",
            r"\\?\C:\data\..\x",
            r"\\server\share\..",
        ] {
            assert_eq!(
                DirectorySetting::parse(text),
                Err(DirectoryError::DotSegment(text.to_owned())),
                "input {text:?}"
            );
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_accepts_names_that_merely_contain_dots() {
        for text in [".data", "data.v2", "a..b", r"C:\data\.cache", "~/.config"] {
            assert!(DirectorySetting::parse(text).is_ok(), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_classifies_a_device_prefix_as_ambiguous_not_a_dot_segment() {
        let text = r"\\.\C:\data";
        assert_eq!(
            DirectorySetting::parse(text),
            Err(DirectoryError::AmbiguousForm(text.to_owned()))
        );
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_unknown_token_error_names_the_recognized_tokens() {
        let error = store(&host(), r"%APPDATA%\data").unwrap_err();
        let message = error.to_string();
        assert!(message.contains('~') && message.contains("%USERPROFILE%"));
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_profile_reference_without_usable_profile_directory_fails() {
        for profile_dir in [None, Some(""), Some("profile")] {
            let host = HostPaths {
                profile_dir: profile_dir.map(PathBuf::from),
                ..host()
            };
            assert!(store(&host, r"~\data").is_err(), "{profile_dir:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_accepts_unc_for_backup_only() {
        for text in [
            r"\\server\share\data",
            "//server/share/data",
            r"\\?\UNC\server\share\data",
        ] {
            assert!(store(&host(), text).is_err(), "input {text:?}");
            assert!(backup(&host(), text).is_ok(), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_rejects_a_unc_store_reached_through_its_base() {
        let host = HostPaths {
            config_dir: PathBuf::from(r"\\server\share\config"),
            profile_dir: Some(PathBuf::from(r"\\server\share\me")),
            ..host()
        };
        for text in ["data", r"~\data"] {
            assert!(store(&host, text).is_err(), "input {text:?}");
            assert!(backup(&host, text).is_ok(), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn paths_rejects_a_base_that_is_not_absolute() {
        for base in ["", "config", "C:"] {
            let host = HostPaths {
                config_dir: PathBuf::from(base),
                working_dir: PathBuf::from(base),
                ..host()
            };
            assert!(store(&host, "data").is_err(), "base {base:?}");
            assert!(backup(&host, "data").is_err(), "base {base:?}");
            let argument = DirectorySetting::parse("data").unwrap();
            assert!(
                host.resolve_backup_argument(&argument).is_err(),
                "base {base:?}"
            );
        }
    }
}
