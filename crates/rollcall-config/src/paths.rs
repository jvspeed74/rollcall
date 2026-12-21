#![expect(
    dead_code,
    unused_variables,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

//! Paths the user writes, the host directories they resolve against, and the directories they
//! resolve to.
//!
//! Where a path was written decides the directory it resolves against, and the type of the parsed
//! text records it. A path given on the command line is an [`ArgumentPath`] and joins the
//! [`WorkingDirectory`]. A directory setting in the configuration document is a crate-private
//! `ConfiguredPath` and joins the [`DocumentDirectory`]. A profile reference (`~` or
//! `%USERPROFILE%`) joins the [`ProfileDirectory`] instead, from either source.
//!
//! Each `resolve` function takes one kind of text and the one base it allows, so a command-line
//! path cannot reach a function for settings, and no function accepts the wrong base.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// A path given on the command line, checked but not yet joined to the working directory.
///
/// Parsing rejects an empty text, a root-relative path (`\dir`), a drive-relative path
/// (`C:dir`), a device path (`\\.\`), any `.` or `..` segment, and any `%…%` token other than a
/// leading `%USERPROFILE%`. [`Display`](fmt::Display) writes back the text exactly as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentPath(WrittenPath);

/// A directory setting from the configuration document, checked but not yet joined to the
/// document's directory.
///
/// Parsing follows the same rules as [`ArgumentPath`]. [`Display`](fmt::Display) writes back the
/// text exactly as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfiguredPath(WrittenPath);

/// A path as the user wrote it, from either source: the text that [`ArgumentPath`] and
/// [`ConfiguredPath`] share, parsed by the rules listed on [`ArgumentPath`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct WrittenPath {
    /// The text as written, kept for messages.
    text: String,
    /// What the text is anchored to, classified once while parsing.
    anchor: Anchor,
}

/// What a [`WrittenPath`] is anchored to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Anchor {
    /// The text names an absolute path, so no base is used.
    Absolute(AbsolutePath),
    /// The text began with `~` or `%USERPROFILE%`, then a separator and this path.
    Profile(RelativePath),
    /// The text is relative to the base its source selects.
    Relative(RelativePath),
}

/// An absolute Windows path, classified once.
///
/// Joining a [`RelativePath`] to it cannot fail, because every segment is already checked.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AbsolutePath {
    root: Root,
    segments: Vec<Segment>,
    /// The path with `\` separators, rendered once from `root` and `segments`.
    path: PathBuf,
}

/// The form an absolute path begins with.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Root {
    /// `C:\`
    Drive(char),
    /// `\\?\C:\`
    VerbatimDrive(char),
    /// `\\server\share`
    Unc { server: String, share: String },
    /// `\\?\UNC\server\share`
    VerbatimUnc { server: String, share: String },
}

/// One or more [`Segment`]s.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativePath(Vec<Segment>);

/// One path component: nonempty, never `.` or `..`, with no separator and no `%…%` token.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment(String);

/// The working directory the invocation started in, the base of a relative command-line path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkingDirectory(AbsolutePath);

/// The user's profile directory, the base of `~` and `%USERPROFILE%`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDirectory(AbsolutePath);

/// The directory that holds the running executable, where the default configuration document
/// is found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutableDirectory(AbsolutePath);

/// The directory that holds the configuration document, the base of a relative setting.
///
/// Only [`ConfigDocument::directory`] builds one, so it is always the parent of a resolved
/// document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentDirectory(AbsolutePath);

/// The location of the configuration document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDocument(AbsolutePath);

/// The directory that holds the store. Never a network path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreDirectory(AbsolutePath);

/// The directory that backups are written to. May be a network path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupDirectory(AbsolutePath);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    #[error("path is empty")]
    Empty,
    #[error("`{0}` is root-relative, drive-relative, or a device path")]
    AmbiguousForm(String),
    #[error("`{0}` has a `.` or `..` segment")]
    DotSegment(String),
    #[error("`{0}` has a profile reference without a separator and a path after it")]
    IncompleteProfileReference(String),
    #[error("`{0}` has a `%...%` token; only `~` and `%USERPROFILE%` are recognized")]
    UnknownToken(String),
    #[error("`{0}` refers to the profile directory, and no absolute profile directory is known")]
    NoProfileDirectory(String),
    #[error("`{0}` is a UNC path, which the store directory does not accept")]
    UncStore(String),
    #[error("`{0}` names a directory, not a file")]
    NoFileName(String),
    #[error("`{}` cannot serve as a base directory", .0.display())]
    UnusableBase(PathBuf),
}

impl FromStr for ArgumentPath {
    type Err = PathError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl fmt::Display for ArgumentPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ConfiguredPath {
    type Err = PathError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl fmt::Display for ConfiguredPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for WrittenPath {
    type Err = PathError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

impl fmt::Display for WrittenPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl WrittenPath {
    /// Returns the absolute path this text names: its own, `relative_base` joined with it, or
    /// `profile_dir` joined with it, as its anchor decides.
    fn resolve_against(
        &self,
        relative_base: &AbsolutePath,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<AbsolutePath, PathError> {
        todo!()
    }
}

impl AbsolutePath {
    /// Classifies a directory the host reported.
    fn from_host(path: PathBuf) -> Result<Self, PathError> {
        todo!()
    }

    fn join(&self, relative: &RelativePath) -> Self {
        todo!()
    }

    fn is_unc(&self) -> bool {
        todo!()
    }
}

impl WorkingDirectory {
    pub fn new(path: PathBuf) -> Result<Self, PathError> {
        todo!()
    }
}

impl ProfileDirectory {
    pub fn new(path: PathBuf) -> Result<Self, PathError> {
        todo!()
    }
}

impl ExecutableDirectory {
    pub fn new(path: PathBuf) -> Result<Self, PathError> {
        todo!()
    }
}

impl ConfigDocument {
    /// Resolves a document path given on the command line; a relative `text` joins
    /// `working_dir`.
    pub fn resolve(
        text: &ArgumentPath,
        working_dir: &WorkingDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        todo!()
    }

    /// The default document, `rollcall.toml` in `executable_dir`.
    #[must_use]
    pub fn beside_executable(executable_dir: &ExecutableDirectory) -> Self {
        todo!()
    }

    /// The directory that holds the document.
    #[must_use]
    pub fn directory(&self) -> DocumentDirectory {
        todo!()
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0.path
    }
}

impl StoreDirectory {
    /// Resolves the store directory setting; a relative `text` joins `document_dir`.
    ///
    /// Rejects a UNC result, including one reached through a UNC base.
    pub(crate) fn resolve(
        text: &ConfiguredPath,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        todo!()
    }

    fn new(path: AbsolutePath) -> Result<Self, PathError> {
        todo!()
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0.path
    }
}

impl BackupDirectory {
    /// Resolves the backup directory setting; a relative `text` joins `document_dir`.
    ///
    /// Unlike [`StoreDirectory::resolve`], accepts a UNC result.
    pub(crate) fn resolve(
        text: &ConfiguredPath,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        todo!()
    }

    /// Resolves a backup destination given on the command line; a relative `text` joins
    /// `working_dir`.
    ///
    /// Unlike the store directory, a backup destination may be a UNC path.
    pub fn resolve_destination(
        text: &ArgumentPath,
        working_dir: &WorkingDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        todo!()
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn working_dir() -> WorkingDirectory {
        WorkingDirectory::new(PathBuf::from(r"C:\work")).unwrap()
    }

    fn profile_dir() -> ProfileDirectory {
        ProfileDirectory::new(PathBuf::from(r"C:\Users\me")).unwrap()
    }

    /// The directory of the document at `document`, an absolute path.
    fn document_dir_of(document: &str) -> DocumentDirectory {
        let text: ArgumentPath = document.parse().unwrap();
        ConfigDocument::resolve(&text, &working_dir(), None)
            .unwrap()
            .directory()
    }

    fn document_dir() -> DocumentDirectory {
        document_dir_of(r"C:\config\rollcall.toml")
    }

    fn store_with(
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
        text: &str,
    ) -> Result<StoreDirectory, PathError> {
        text.parse::<ConfiguredPath>()
            .and_then(|text| StoreDirectory::resolve(&text, document_dir, profile_dir))
    }

    fn backup_with(
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
        text: &str,
    ) -> Result<BackupDirectory, PathError> {
        text.parse::<ConfiguredPath>()
            .and_then(|text| BackupDirectory::resolve(&text, document_dir, profile_dir))
    }

    fn store(text: &str) -> Result<StoreDirectory, PathError> {
        store_with(&document_dir(), Some(&profile_dir()), text)
    }

    fn backup(text: &str) -> Result<BackupDirectory, PathError> {
        backup_with(&document_dir(), Some(&profile_dir()), text)
    }

    mod written_path {
        use super::*;

        #[test]
        #[ignore = "scaffold"]
        fn from_str_rejects_dot_segments() {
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
                    text.parse::<WrittenPath>(),
                    Err(PathError::DotSegment(text.to_owned())),
                    "input {text:?}"
                );
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn from_str_accepts_names_that_merely_contain_dots() {
            for text in [".data", "data.v2", "a..b", r"C:\data\.cache", "~/.config"] {
                assert!(text.parse::<WrittenPath>().is_ok(), "input {text:?}");
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn from_str_classifies_a_device_prefix_as_ambiguous_not_a_dot_segment() {
            let text = r"\\.\C:\data";
            assert_eq!(
                text.parse::<WrittenPath>(),
                Err(PathError::AmbiguousForm(text.to_owned()))
            );
        }
    }

    mod base_directories {
        use super::*;

        /// Host paths that cannot serve as a base: empty, relative, and drive-relative.
        const NOT_ABSOLUTE: [&str; 3] = ["", "config", "C:"];

        #[test]
        #[ignore = "scaffold"]
        fn working_directory_new_rejects_a_path_that_is_not_absolute() {
            for path in NOT_ABSOLUTE {
                assert!(
                    WorkingDirectory::new(PathBuf::from(path)).is_err(),
                    "path {path:?}"
                );
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn profile_directory_new_rejects_a_path_that_is_not_absolute() {
            for path in NOT_ABSOLUTE {
                assert!(
                    ProfileDirectory::new(PathBuf::from(path)).is_err(),
                    "path {path:?}"
                );
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn executable_directory_new_rejects_a_path_that_is_not_absolute() {
            for path in NOT_ABSOLUTE {
                assert!(
                    ExecutableDirectory::new(PathBuf::from(path)).is_err(),
                    "path {path:?}"
                );
            }
        }
    }

    mod config_document {
        use super::*;

        fn config_document(text: &str) -> Result<ConfigDocument, PathError> {
            text.parse::<ArgumentPath>().and_then(|text| {
                ConfigDocument::resolve(&text, &working_dir(), Some(&profile_dir()))
            })
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_joins_a_profile_reference_to_the_profile_directory() {
            for text in [r"~\rollcall.toml", "%USERPROFILE%/rollcall.toml"] {
                let document = config_document(text).unwrap();
                assert_eq!(
                    document.as_path(),
                    Path::new(r"C:\Users\me\rollcall.toml"),
                    "input {text:?}"
                );
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_rejects_dot_segments_and_drive_relative_paths() {
            let text = r"..\cfg\rollcall.toml";
            assert_eq!(
                config_document(text),
                Err(PathError::DotSegment(text.to_owned()))
            );
            let text = "C:rollcall.toml";
            assert_eq!(
                config_document(text),
                Err(PathError::AmbiguousForm(text.to_owned()))
            );
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_rejects_a_path_without_a_file_name() {
            for text in [r"C:\", r"\\server\share"] {
                assert_eq!(
                    config_document(text),
                    Err(PathError::NoFileName(text.to_owned())),
                    "input {text:?}"
                );
            }
        }
    }

    mod store_directory {
        use super::*;

        fn assert_resolves(text: &str, expected: &str) {
            let directory = store(text).unwrap();
            assert_eq!(directory.as_path(), Path::new(expected), "input {text:?}");
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_keeps_absolute_forms() {
            for text in [r"C:\data", r"\\?\C:\data"] {
                assert_resolves(text, text);
            }
            assert!(backup(r"\\server\share\data").is_ok());
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_joins_a_relative_setting_to_the_document_directory() {
            assert_resolves("data", r"C:\config\data");
            assert_resolves(r"data\~\x", r"C:\config\data\~\x");
            let directory = backup("data").unwrap();
            assert_eq!(directory.as_path(), Path::new(r"C:\config\data"));
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_joins_a_profile_reference_to_the_profile_directory() {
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
        fn resolve_rejects_ambiguous_forms() {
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
                assert!(store(text).is_err(), "input {text:?}");
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_fails_without_a_profile_directory() {
            assert!(store_with(&document_dir(), None, r"~\data").is_err());
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_rejects_a_unc_path_that_backup_accepts() {
            for text in [
                r"\\server\share\data",
                "//server/share/data",
                r"\\?\UNC\server\share\data",
            ] {
                assert!(store(text).is_err(), "input {text:?}");
                assert!(backup(text).is_ok(), "input {text:?}");
            }
        }

        #[test]
        #[ignore = "scaffold"]
        fn resolve_rejects_a_unc_path_reached_through_its_base() {
            let document_dir = document_dir_of(r"\\server\share\config\rollcall.toml");
            let profile_dir = ProfileDirectory::new(PathBuf::from(r"\\server\share\me")).unwrap();
            for text in ["data", r"~\data"] {
                assert!(
                    store_with(&document_dir, Some(&profile_dir), text).is_err(),
                    "input {text:?}"
                );
                assert!(
                    backup_with(&document_dir, Some(&profile_dir), text).is_ok(),
                    "input {text:?}"
                );
            }
        }
    }

    mod backup_directory {
        use super::*;

        #[test]
        #[ignore = "scaffold"]
        fn resolve_destination_joins_a_relative_path_to_the_working_directory() {
            let text: ArgumentPath = "data".parse().unwrap();
            let directory =
                BackupDirectory::resolve_destination(&text, &working_dir(), Some(&profile_dir()))
                    .unwrap();
            assert_eq!(directory.as_path(), Path::new(r"C:\work\data"));
        }
    }

    mod path_error {
        use super::*;

        #[test]
        #[ignore = "scaffold"]
        fn unknown_token_names_the_recognized_tokens() {
            let error = store(r"%APPDATA%\data").unwrap_err();
            let message = error.to_string();
            assert!(message.contains('~') && message.contains("%USERPROFILE%"));
        }
    }
}
