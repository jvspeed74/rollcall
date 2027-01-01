//! Resolves the paths that a user supplies to absolute Windows paths.
//!
//! A user supplies a path on the command line or in the configuration document, and its text may
//! not be enough to identify a location. `data` is relative to a directory that the text does not
//! state, `~` depends on the current user, and `C:data` depends on the current directory of drive
//! `C`. This module defines which forms are accepted and which directory each one is resolved
//! against. It rejects every other form.
//!
//! # Path syntax
//!
//! Paths follow Windows syntax on every platform. This module parses and joins the text itself, so
//! tests that use literal paths run anywhere. `std::path` would instead follow the rules of the
//! platform it is compiled for.
//!
//! An *absolute path* starts at a drive (`C:\`) or a share (`\\server\share`), written plainly or
//! with the `\\?\` prefix (`\\?\C:\` or `\\?\UNC\server\share`). `\` and `/` both separate the
//! *segments* of a path, except that a path with the `\\?\` prefix cannot contain `/`.
//!
//! # Path resolution
//!
//! A path is handled in two steps. *Parsing* judges the text alone. *Resolving* joins it to a
//! *base directory*, which depends on how the text begins and where it came from:
//!
//! | The text is | Base on the command line | Base in the document |
//! |---|---|---|
//! | An absolute path | None | None |
//! | A *profile reference* (`~` or `%USERPROFILE%`) and a path | User's profile | User's profile |
//! | Any other relative path | Working directory | Directory of the document |
//!
//! With the working directory `C:\work`, the document in `C:\config`, and the profile
//! `C:\Users\me`, the results look like this:
//!
//! | Written | On the command line | In the document |
//! |---|---|---|
//! | `data` | `C:\work\data` | `C:\config\data` |
//! | `~/data` | `C:\Users\me\data` | `C:\Users\me\data` |
//! | `D:/data//x` | `D:\data\x` | `D:\data\x` |
//!
//! A relative setting uses the document's directory, so one document names the same directories
//! from any working directory, which a scheduler may set differently from a terminal. The default
//! document is found beside the executable, so it does not depend on the working directory either.
//! A document named on the command line is resolved like any other path given there, and it has to
//! name a file.
//!
//! The host reports the working, profile, and executable directories, and each is checked before it
//! serves as a base. An unusable one matters only to a path that needs it, so an absolute path
//! still resolves when the working directory is unusable.
//!
//! # Rejected paths
//!
//! - Windows would complete `\data` from the current drive and `C:data` from the current directory
//!   of drive `C`, and neither text says what those are.
//! - With a `.` or `..` segment, one text could name two directories. Windows resolves such a
//!   segment in an ordinary path and takes it literally after `\\?\`.
//! - Only a leading profile reference is expanded. A segment with two or more `%`, such as
//!   `%APPDATA%`, is rejected so that it is never used as a directory name.
//! - A network path is accepted for a backup directory and rejected for the store directory, even
//!   when only the base makes it a network path.
//!
//! # Resolved path guarantees
//!
//! A resolved path is absolute, uses `\`, and has no `.` or `..` segment. Repeated separators after
//! the drive or share collapse to one, and trailing ones are dropped.
//!
//! The path is computed from the text and the base alone, so the location may not exist, and
//! Windows may still refuse one of its names when the path is opened. Two different results can
//! also name one directory, because Windows can drop a dot or a space at the end of a name.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// A path given on the command line, checked but not yet resolved.
///
/// The text takes one of three forms:
///
/// - An absolute path.
/// - A *profile reference*, `~` or `%USERPROFILE%` in any letter case, followed by a separator and
///   a relative path.
/// - A relative path, which does not begin with a separator, a drive letter and `:`, `~`, or
///   `%USERPROFILE%`.
///
/// [`Display`](fmt::Display) writes back the text exactly as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentPath(WrittenPath);

/// A directory setting from the configuration document, checked but not yet resolved.
///
/// Parsing follows the same rules as [`ArgumentPath`]. [`Display`](fmt::Display) writes back the
/// text exactly as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfiguredPath(WrittenPath);

/// A path as the user wrote it, from either source: the text that [`ArgumentPath`] and
/// [`ConfiguredPath`] share, parsed by the rules of [`ArgumentPath`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct WrittenPath {
    /// The text as written, kept for messages and for its trailing separator, which `form`
    /// drops.
    text: String,
    /// The form of the text, classified once while parsing.
    form: Form,
}

/// The form of a [`WrittenPath`], with the path it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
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

/// The drive or share an absolute path starts at, and how it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Root {
    /// `C:\`
    Drive(char),
    /// `\\?\C:\`
    VerbatimDrive(char),
    /// `\\server\share`
    Unc { server: Segment, share: Segment },
    /// `\\?\UNC\server\share`
    VerbatimUnc { server: Segment, share: Segment },
}

/// One or more [`Segment`]s.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativePath(Vec<Segment>);

/// One path component: nonempty, never `.` or `..`, with no separator.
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
/// Code outside this module gets one only from [`ConfigDocument::directory`], so it is always the
/// parent of a document's path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentDirectory(AbsolutePath);

/// The location of the configuration document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDocument {
    path: AbsolutePath,
    /// The parent of `path`, found at construction so that reading it cannot fail.
    directory: DocumentDirectory,
}

/// The directory that holds the store. Never a UNC path.
///
/// A drive letter is accepted without checking whether it is mapped to a network share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreDirectory(AbsolutePath);

/// The directory that backups are written to. May be a network path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupDirectory(AbsolutePath);

/// Why a path was rejected.
///
/// Parsing a written path reports [`Empty`](Self::Empty),
/// [`AmbiguousForm`](Self::AmbiguousForm), [`DotSegment`](Self::DotSegment),
/// [`IncompleteProfileReference`](Self::IncompleteProfileReference), or
/// [`RepeatedPercent`](Self::RepeatedPercent). Resolving one reports
/// [`NoProfileDirectory`](Self::NoProfileDirectory),
/// [`NoWorkingDirectory`](Self::NoWorkingDirectory) (command-line path only),
/// [`UncStore`](Self::UncStore) (store directory only), or [`NoFileName`](Self::NoFileName)
/// (configuration document only).
///
/// A `String` in a variant is the text as written, except in [`UncStore`](Self::UncStore).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    #[error("path is empty")]
    Empty,
    /// The text begins with a separator, or with a drive letter and `:`, but is not an absolute
    /// path, such as `\dir`, `C:dir`, `\\.\pipe`, or `\\server`.
    #[error("`{0}` is neither a relative path nor an absolute path on a drive or share")]
    AmbiguousForm(String),
    /// A segment is exactly `.` or `..`.
    #[error("`{0}` has a `.` or `..` segment")]
    DotSegment(String),
    /// No separator and path follow `~` or `%USERPROFILE%`, as in `~`, `~\`, or `~user`.
    #[error("`{0}` has a profile reference without a separator and a path after it")]
    IncompleteProfileReference(String),
    /// A segment holds two or more `%`, adjacent or not. A leading profile reference does not
    /// count, and a single `%`, as in `100%`, is an ordinary character.
    #[error(
        "`{0}` has two or more `%` in one segment; only `~` and `%USERPROFILE%` are recognized, and only at the start"
    )]
    RepeatedPercent(String),
    #[error("`{0}` refers to the profile directory, and no absolute profile directory is known")]
    NoProfileDirectory(String),
    #[error("`{text}` is relative, and the working directory cannot be its base")]
    NoWorkingDirectory {
        text: String,
        source: UnusableBaseError,
    },
    /// Holds the resolved path, with `\` separators, not the text as written. Its UNC root may
    /// come from the base directory.
    #[error("`{0}` is a UNC path, which the store directory does not accept")]
    UncStore(String),
    /// The text for a configuration document names only a drive or share root, or ends in a
    /// separator.
    #[error("`{0}` names a directory, not a file")]
    NoFileName(String),
}

/// A directory the host reported that is not valid Unicode, or is not an absolute path free of `.`
/// and `..` segments.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{}` cannot serve as a base directory", .0.display())]
pub struct UnusableBaseError(pub PathBuf);

impl FromStr for ArgumentPath {
    type Err = PathError;

    /// Parses `text` as one of the forms listed on [`ArgumentPath`], without resolving it.
    ///
    /// # Errors
    ///
    /// Returns one of these variants of [`PathError`]:
    ///
    /// - [`Empty`](PathError::Empty) if `text` is empty.
    /// - [`AmbiguousForm`](PathError::AmbiguousForm) if `text` begins with a separator, or with a
    ///   drive letter and `:`, but is not an absolute path.
    /// - [`IncompleteProfileReference`](PathError::IncompleteProfileReference) if no separator and
    ///   path follow a leading `~` or `%USERPROFILE%`.
    /// - [`DotSegment`](PathError::DotSegment) if a segment is `.` or `..`.
    /// - [`RepeatedPercent`](PathError::RepeatedPercent) if a segment after any leading profile
    ///   reference holds two or more `%`.
    ///
    /// A text that breaks several rules is reported for its form first, then for a `.` or `..`
    /// segment, then for repeated `%`.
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
        // Separate a leading profile reference from the path after it.
        if text.is_empty() {
            return Err(PathError::Empty);
        }
        let after_reference = strip_profile_reference(text);

        // Parse the path by its form.
        let parse_relative = |path: &str| {
            segments_in(path)
                .map(RelativePath)
                .ok_or_else(|| PathError::DotSegment(text.to_owned()))
        };
        let form = if let Some(rest) = after_reference {
            // `~user` has no separator, and `~\` has no path.
            if !rest.starts_with(is_separator) || rest.chars().all(is_separator) {
                return Err(PathError::IncompleteProfileReference(text.to_owned()));
            }
            Form::Profile(parse_relative(rest)?)
        } else if text.starts_with(is_separator) || starts_with_drive(text) {
            // Not always absolute: `parse` rejects forms such as `\dir` and `C:dir`.
            Form::Absolute(AbsolutePath::parse(text)?)
        } else {
            Form::Relative(parse_relative(text)?)
        };

        // Reject two or more `%` in a segment. This comes last so that a text with several faults
        // is reported for its form or a dot segment first.
        let has_repeated_percent = after_reference
            .unwrap_or(text)
            .split(is_separator)
            .any(|segment| segment.matches('%').count() >= 2);
        if has_repeated_percent {
            return Err(PathError::RepeatedPercent(text.to_owned()));
        }

        Ok(Self {
            text: text.to_owned(),
            form,
        })
    }
}

impl fmt::Display for WrittenPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl WrittenPath {
    /// Returns the absolute path this text names: its own, `relative_base` joined with it, or
    /// `profile_dir` joined with it, as its form decides.
    ///
    /// # Errors
    ///
    /// Returns [`PathError::NoProfileDirectory`] if the text begins with a profile reference and
    /// `profile_dir` is `None`, and [`PathError::NoWorkingDirectory`] if the text is relative and
    /// `relative_base` is `Err`.
    fn resolve_against(
        &self,
        relative_base: Result<&AbsolutePath, &UnusableBaseError>,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<AbsolutePath, PathError> {
        match &self.form {
            Form::Absolute(path) => Ok(path.clone()),
            Form::Profile(relative) => profile_dir
                .map(|profile_dir| profile_dir.0.join(relative))
                .ok_or_else(|| PathError::NoProfileDirectory(self.text.clone())),
            Form::Relative(relative) => {
                relative_base
                    .map(|base| base.join(relative))
                    .map_err(|unusable| PathError::NoWorkingDirectory {
                        text: self.text.clone(),
                        source: unusable.clone(),
                    })
            }
        }
    }

    fn ends_in_separator(&self) -> bool {
        self.text.ends_with(is_separator)
    }
}

impl AbsolutePath {
    fn new(root: Root, segments: Vec<Segment>) -> Self {
        let mut path = root.to_string();
        for Segment(name) in &segments {
            // A drive root already ends in `\`, and a share root does not.
            if !path.ends_with('\\') {
                path.push('\\');
            }
            path.push_str(name);
        }
        Self {
            root,
            segments,
            path: PathBuf::from(path),
        }
    }

    /// Parses `text` as an absolute path. It does not count `%`, which is an ordinary character
    /// in a directory the host reports.
    fn parse(text: &str) -> Result<Self, PathError> {
        let (root, rest) = Root::split(text)?;
        let segments = segments_in(rest).ok_or_else(|| PathError::DotSegment(text.to_owned()))?;
        Ok(Self::new(root, segments))
    }

    /// Classifies a directory the host reported.
    fn from_host(path: PathBuf) -> Result<Self, UnusableBaseError> {
        let parsed = path.to_str().and_then(|text| Self::parse(text).ok());
        parsed.ok_or(UnusableBaseError(path))
    }

    fn join(&self, relative: &RelativePath) -> Self {
        let segments = self.segments.iter().chain(&relative.0).cloned().collect();
        Self::new(self.root.clone(), segments)
    }

    fn parent(&self) -> Option<Self> {
        let (_, parent) = self.segments.split_last()?;
        Some(Self::new(self.root.clone(), parent.to_vec()))
    }

    fn is_unc(&self) -> bool {
        matches!(self.root, Root::Unc { .. } | Root::VerbatimUnc { .. })
    }
}

impl Root {
    fn split(text: &str) -> Result<(Self, &str), PathError> {
        let ambiguous = || PathError::AmbiguousForm(text.to_owned());
        let segment =
            |name| Segment::new(name).ok_or_else(|| PathError::DotSegment(text.to_owned()));

        if let Some(rest) = text.strip_prefix(r"\\?\") {
            if rest.contains('/') {
                return Err(ambiguous());
            }
            if let Some((drive, rest)) = Self::split_drive(rest) {
                return Ok((Self::VerbatimDrive(drive), rest));
            }
            let (server, share, rest) = strip_prefix_ignoring_case(rest, r"UNC\")
                .and_then(Self::split_share)
                .ok_or_else(ambiguous)?;
            let (server, share) = (segment(server)?, segment(share)?);
            return Ok((Self::VerbatimUnc { server, share }, rest));
        }

        if let Some(rest) = text
            .strip_prefix(is_separator)
            .and_then(|rest| rest.strip_prefix(is_separator))
        {
            // Neither is a server: `\\.\` begins a device path, and `?` here begins a `\\?\`
            // prefix written with `/`.
            let (server, share, rest) = Self::split_share(rest)
                .filter(|(server, ..)| !matches!(*server, "." | "?"))
                .ok_or_else(ambiguous)?;
            let (server, share) = (segment(server)?, segment(share)?);
            return Ok((Self::Unc { server, share }, rest));
        }

        let (drive, rest) = Self::split_drive(text).ok_or_else(ambiguous)?;
        Ok((Self::Drive(drive), rest))
    }

    /// Splits `C:\dir` into `C` and `\dir`. Returns `None` unless a separator follows the `:`.
    fn split_drive(text: &str) -> Option<(char, &str)> {
        let drive = text.chars().next().filter(|_| starts_with_drive(text))?;
        let rest = &text[2..];
        rest.starts_with(is_separator).then_some((drive, rest))
    }

    /// Splits `server\share\rest` into its three parts. `rest` may be empty; an empty server or
    /// share gives `None`.
    fn split_share(text: &str) -> Option<(&str, &str, &str)> {
        let (server, rest) = text.split_once(is_separator)?;
        let (share, rest) = rest.split_once(is_separator).unwrap_or((rest, ""));
        (!server.is_empty() && !share.is_empty()).then_some((server, share, rest))
    }
}

impl fmt::Display for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Drive(drive) => write!(f, r"{drive}:\"),
            Self::VerbatimDrive(drive) => write!(f, r"\\?\{drive}:\"),
            Self::Unc { server, share } => write!(f, r"\\{}\{}", server.0, share.0),
            Self::VerbatimUnc { server, share } => {
                write!(f, r"\\?\UNC\{}\{}", server.0, share.0)
            }
        }
    }
}

impl Segment {
    fn new(name: &str) -> Option<Self> {
        let is_valid = !matches!(name, "" | "." | "..") && !name.contains(is_separator);
        is_valid.then(|| Self(name.to_owned()))
    }
}

fn is_separator(c: char) -> bool {
    matches!(c, '\\' | '/')
}

/// Reports whether `text` begins with a drive letter and `:`, whatever follows. So `C:dir` is
/// parsed, and rejected, as an absolute path instead of being joined to a base as a name.
fn starts_with_drive(text: &str) -> bool {
    matches!(text.as_bytes(), [drive, b':', ..] if drive.is_ascii_alphabetic())
}

/// Returns the text after a leading `~` or `%USERPROFILE%`, without checking what follows.
fn strip_profile_reference(text: &str) -> Option<&str> {
    text.strip_prefix('~')
        .or_else(|| strip_prefix_ignoring_case(text, "%USERPROFILE%"))
}

/// Like [`str::strip_prefix`], but ignores ASCII case.
fn strip_prefix_ignoring_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let (head, rest) = text.split_at_checked(prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then_some(rest)
}

/// Splits `text` at separators, skipping empty pieces. Returns `None` if a piece is `.` or `..`.
fn segments_in(text: &str) -> Option<Vec<Segment>> {
    text.split(is_separator)
        .filter(|name| !name.is_empty())
        .map(Segment::new)
        .collect()
}

impl WorkingDirectory {
    /// Checks the working directory the host reports, for use as a base.
    ///
    /// A `%` in `path` is an ordinary character.
    ///
    /// # Errors
    ///
    /// Returns [`UnusableBaseError`] if `path` is not valid Unicode, or is not an absolute
    /// path free of `.` and `..` segments.
    pub fn new(path: PathBuf) -> Result<Self, UnusableBaseError> {
        AbsolutePath::from_host(path).map(Self)
    }
}

impl ProfileDirectory {
    /// Checks the profile directory the host reports, for use as a base.
    ///
    /// A `%` in `path` is an ordinary character.
    ///
    /// After an error, treat the profile directory as unknown and pass `None` where one is taken.
    /// Only a text with a profile reference needs it, and resolving one then reports
    /// [`PathError::NoProfileDirectory`].
    ///
    /// # Errors
    ///
    /// Returns [`UnusableBaseError`] if `path` is not valid Unicode, or is not an absolute
    /// path free of `.` and `..` segments.
    pub fn new(path: PathBuf) -> Result<Self, UnusableBaseError> {
        AbsolutePath::from_host(path).map(Self)
    }
}

impl ExecutableDirectory {
    /// Checks the executable's directory the host reports, for use as a base.
    ///
    /// A `%` in `path` is an ordinary character.
    ///
    /// # Errors
    ///
    /// Returns [`UnusableBaseError`] if `path` is not valid Unicode, or is not an absolute
    /// path free of `.` and `..` segments.
    pub fn new(path: PathBuf) -> Result<Self, UnusableBaseError> {
        AbsolutePath::from_host(path).map(Self)
    }
}

impl ConfigDocument {
    /// Resolves a document path given on the command line; a relative `text` joins
    /// `working_dir`.
    ///
    /// A `text` that begins with a profile reference joins `profile_dir` instead, and an absolute
    /// one uses neither directory. Pass the result of [`WorkingDirectory::new`] as `working_dir`
    /// without unwrapping it: its error matters only for a relative `text`.
    ///
    /// # Errors
    ///
    /// Returns [`PathError::NoProfileDirectory`] if `text` begins with a profile reference and
    /// `profile_dir` is `None`, [`PathError::NoWorkingDirectory`] if `text` is relative and
    /// `working_dir` is `Err`, and [`PathError::NoFileName`] if `text` names only a drive or share
    /// root or ends in a separator.
    pub fn resolve(
        text: &ArgumentPath,
        working_dir: Result<&WorkingDirectory, &UnusableBaseError>,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        let path = text
            .0
            .resolve_against(working_dir.map(|directory| &directory.0), profile_dir)?;
        match path.parent() {
            Some(directory) if !text.0.ends_in_separator() => Ok(Self {
                path,
                directory: DocumentDirectory(directory),
            }),
            _ => Err(PathError::NoFileName(text.to_string())),
        }
    }

    /// The default document, `rollcall.toml` in `executable_dir`.
    #[must_use]
    pub fn beside_executable(executable_dir: &ExecutableDirectory) -> Self {
        let file_name = RelativePath(vec![Segment("rollcall.toml".to_owned())]);
        Self {
            path: executable_dir.0.join(&file_name),
            directory: DocumentDirectory(executable_dir.0.clone()),
        }
    }

    /// The directory that holds the document.
    #[must_use]
    pub fn directory(&self) -> DocumentDirectory {
        self.directory.clone()
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.path.path
    }
}

impl StoreDirectory {
    /// Resolves the store directory setting; a relative `text` joins `document_dir`.
    ///
    /// A `text` that begins with a profile reference joins `profile_dir` instead.
    ///
    /// # Errors
    ///
    /// Returns [`PathError::NoProfileDirectory`] if `text` begins with a profile reference and
    /// `profile_dir` is `None`, and [`PathError::UncStore`] if the result is a UNC path, including
    /// one reached through a UNC base.
    pub(crate) fn resolve(
        text: &ConfiguredPath,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        text.0
            .resolve_against(Ok(&document_dir.0), profile_dir)
            .and_then(Self::new)
    }

    fn new(path: AbsolutePath) -> Result<Self, PathError> {
        if path.is_unc() {
            return Err(PathError::UncStore(path.path.display().to_string()));
        }
        Ok(Self(path))
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0.path
    }
}

impl BackupDirectory {
    /// Resolves the backup directory setting; a relative `text` joins `document_dir`.
    ///
    /// A `text` that begins with a profile reference joins `profile_dir` instead. Unlike
    /// [`StoreDirectory::resolve`], accepts a UNC result.
    ///
    /// # Errors
    ///
    /// Returns [`PathError::NoProfileDirectory`] if `text` begins with a profile reference and
    /// `profile_dir` is `None`.
    pub(crate) fn resolve(
        text: &ConfiguredPath,
        document_dir: &DocumentDirectory,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        text.0
            .resolve_against(Ok(&document_dir.0), profile_dir)
            .map(Self)
    }

    /// Resolves a backup destination given on the command line; a relative `text` joins
    /// `working_dir`.
    ///
    /// A `text` that begins with a profile reference joins `profile_dir` instead, and an absolute
    /// one uses neither directory. Pass the result of [`WorkingDirectory::new`] as `working_dir`
    /// without unwrapping it: its error matters only for a relative `text`.
    ///
    /// Unlike the store directory, a backup destination may be a UNC path.
    ///
    /// # Errors
    ///
    /// Returns [`PathError::NoProfileDirectory`] if `text` begins with a profile reference and
    /// `profile_dir` is `None`, and [`PathError::NoWorkingDirectory`] if `text` is relative and
    /// `working_dir` is `Err`.
    pub fn resolve_destination(
        text: &ArgumentPath,
        working_dir: Result<&WorkingDirectory, &UnusableBaseError>,
        profile_dir: Option<&ProfileDirectory>,
    ) -> Result<Self, PathError> {
        text.0
            .resolve_against(working_dir.map(|directory| &directory.0), profile_dir)
            .map(Self)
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
        ConfigDocument::resolve(&text, Ok(&working_dir()), None)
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

    fn assert_rejects(texts: &[&str], error: fn(String) -> PathError) {
        for &text in texts {
            assert_eq!(
                text.parse::<WrittenPath>(),
                Err(error(text.to_owned())),
                "input {text:?}"
            );
        }
    }

    mod written_path {
        use super::*;

        #[test]
        fn from_str_rejects_an_empty_text() {
            assert_eq!("".parse::<WrittenPath>(), Err(PathError::Empty));
        }

        #[test]
        fn from_str_rejects_ambiguous_forms() {
            assert_rejects(
                &[
                    r"\data",
                    "/data",
                    "C:",
                    "C:data",
                    r"\\server",
                    r"\\server\",
                    r"\\server\\share",
                    r"\\\server\share",
                    r"\\?\C:",
                    r"\\?\C:data",
                    r"\\?\C:/data",
                    r"\\?\C:\data/x",
                    r"\\?\UNC\server",
                    r"\\?\Volume{0}\data",
                    "//?/C:/data",
                ],
                PathError::AmbiguousForm,
            );
        }

        #[test]
        fn from_str_classifies_a_device_prefix_as_ambiguous_not_a_dot_segment() {
            assert_rejects(
                &[r"\\.\C:\data", "//./C:/data", r"\\.\pipe\x"],
                PathError::AmbiguousForm,
            );
        }

        #[test]
        fn from_str_rejects_incomplete_profile_references() {
            assert_rejects(
                &[
                    "~",
                    r"~\",
                    "~//",
                    r"~user\data",
                    "~data",
                    "%USERPROFILE%",
                    "%userprofile%/",
                    "%USERPROFILE%data",
                ],
                PathError::IncompleteProfileReference,
            );
        }

        #[test]
        fn from_str_rejects_dot_segments() {
            assert_rejects(
                &[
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
                    r"\\server\..\x",
                    r"\\..\share",
                ],
                PathError::DotSegment,
            );
        }

        #[test]
        fn from_str_rejects_repeated_percents() {
            assert_rejects(
                &[
                    r"%APPDATA%\data",
                    r"data\%APPDATA%",
                    r"data\%USERPROFILE%",
                    r"C:\%APPDATA%",
                    r"~\%APPDATA%",
                    r"%USERPROFILE%\%APPDATA%",
                    r"\\%SERVER%\share",
                    r"\\?\UNC\server\%SHARE%",
                    "x%y%z",
                    "%%",
                ],
                PathError::RepeatedPercent,
            );
        }

        #[test]
        fn from_str_reports_the_form_then_dot_segments_then_repeated_percents() {
            assert_rejects(&[r"C:..\%X%", r"\..\%X%"], PathError::AmbiguousForm);
            assert_rejects(&[r"~x\..\%X%"], PathError::IncompleteProfileReference);
            assert_rejects(&[r"%X%\..", r"C:\%X%\.."], PathError::DotSegment);
        }

        #[test]
        fn from_str_accepts_names_that_merely_contain_dots() {
            for text in [
                ".data",
                "data.v2",
                "a..b",
                r"C:\data\.cache",
                "~/.config",
                "...",
                "data.",
            ] {
                assert!(text.parse::<WrittenPath>().is_ok(), "input {text:?}");
            }
        }

        #[test]
        fn from_str_accepts_unusual_names() {
            for text in [
                "100%",
                r"a%b\c%d",
                "%USERPROFILE",
                "data ",
                "é:data",
                "ééééééé",
                r"\\?\UNC\é\é",
            ] {
                assert!(text.parse::<WrittenPath>().is_ok(), "input {text:?}");
            }
        }

        #[test]
        fn display_writes_back_the_text() {
            for text in ["data//x/", "%userprofile%/data", "//server/share"] {
                let argument: ArgumentPath = text.parse().unwrap();
                let configured: ConfiguredPath = text.parse().unwrap();
                assert_eq!(argument.to_string(), text);
                assert_eq!(configured.to_string(), text);
            }
        }
    }

    mod base_directories {
        use super::*;

        /// Host paths that cannot serve as a base.
        const UNUSABLE: [&str; 7] = [
            "",
            "config",
            "C:",
            r"\config",
            r"C:\config\..\x",
            r"C:\config\.",
            r"\\?\Volume{0}\config",
        ];

        fn assert_rejects_unusable<T: fmt::Debug + PartialEq>(
            new: fn(PathBuf) -> Result<T, UnusableBaseError>,
        ) {
            for path in UNUSABLE {
                assert_eq!(
                    new(PathBuf::from(path)),
                    Err(UnusableBaseError(PathBuf::from(path))),
                    "path {path:?}"
                );
            }
        }

        #[test]
        fn working_directory_new_rejects_an_unusable_path() {
            assert_rejects_unusable(WorkingDirectory::new);
        }

        #[test]
        fn profile_directory_new_rejects_an_unusable_path() {
            assert_rejects_unusable(ProfileDirectory::new);
        }

        #[test]
        fn executable_directory_new_rejects_an_unusable_path() {
            assert_rejects_unusable(ExecutableDirectory::new);
        }

        #[test]
        fn working_directory_new_accepts_repeated_percents() {
            let working_dir = WorkingDirectory::new(PathBuf::from(r"C:\%x%\work")).unwrap();
            let text: ArgumentPath = "data".parse().unwrap();
            let directory =
                BackupDirectory::resolve_destination(&text, Ok(&working_dir), None).unwrap();
            assert_eq!(directory.as_path(), Path::new(r"C:\%x%\work\data"));
        }
    }

    mod config_document {
        use super::*;

        fn config_document(text: &str) -> Result<ConfigDocument, PathError> {
            text.parse::<ArgumentPath>().and_then(|text| {
                ConfigDocument::resolve(&text, Ok(&working_dir()), Some(&profile_dir()))
            })
        }

        #[test]
        fn resolve_needs_a_usable_working_directory_only_for_a_relative_path() {
            let resolve = |text: &str| {
                let text: ArgumentPath = text.parse().unwrap();
                let unusable = WorkingDirectory::new(PathBuf::from("work"));
                ConfigDocument::resolve(&text, unusable.as_ref(), Some(&profile_dir()))
            };
            for text in [r"C:\config\rollcall.toml", r"~\rollcall.toml"] {
                assert!(resolve(text).is_ok(), "{text}");
            }
            assert_eq!(
                resolve("rollcall.toml"),
                Err(PathError::NoWorkingDirectory {
                    text: "rollcall.toml".to_owned(),
                    source: UnusableBaseError(PathBuf::from("work")),
                })
            );
        }

        #[test]
        fn resolve_joins_a_relative_path_to_the_working_directory() {
            let document = config_document("cfg/rollcall.toml").unwrap();
            assert_eq!(document.as_path(), Path::new(r"C:\work\cfg\rollcall.toml"));
        }

        #[test]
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
        fn resolve_rejects_a_path_without_a_file_name() {
            for text in [r"C:\", r"\\server\share", r"C:\cfg\", "cfg/", r"~\cfg\"] {
                assert_eq!(
                    config_document(text),
                    Err(PathError::NoFileName(text.to_owned())),
                    "input {text:?}"
                );
            }
        }

        #[test]
        fn beside_executable_names_rollcall_toml() {
            let executable_dir = ExecutableDirectory::new(PathBuf::from(r"C:\bin")).unwrap();
            let document = ConfigDocument::beside_executable(&executable_dir);
            assert_eq!(document.as_path(), Path::new(r"C:\bin\rollcall.toml"));
            let store = store_with(&document.directory(), None, "data").unwrap();
            assert_eq!(store.as_path(), Path::new(r"C:\bin\data"));
        }
    }

    mod store_directory {
        use super::*;

        fn assert_resolves(text: &str, expected: &str) {
            let directory = store(text).unwrap();
            assert_eq!(
                directory.as_path().to_str(),
                Some(expected),
                "input {text:?}"
            );
        }

        #[test]
        fn resolve_keeps_absolute_forms() {
            for text in [r"C:\", r"C:\data", r"\\?\C:\data"] {
                assert_resolves(text, text);
            }
        }

        #[test]
        fn resolve_normalizes_separators() {
            assert_resolves("C:/data//x/", r"C:\data\x");
            assert_resolves(r"data\\x\", r"C:\config\data\x");
            assert_resolves(r"~\\data", r"C:\Users\me\data");
        }

        #[test]
        fn resolve_joins_a_relative_setting_to_the_document_directory() {
            assert_resolves("data", r"C:\config\data");
            assert_resolves(r"data\~\x", r"C:\config\data\~\x");
            let directory = backup("data").unwrap();
            assert_eq!(directory.as_path(), Path::new(r"C:\config\data"));
        }

        #[test]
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
        fn resolve_fails_without_a_profile_directory() {
            let text = r"~\data";
            assert_eq!(
                store_with(&document_dir(), None, text),
                Err(PathError::NoProfileDirectory(text.to_owned()))
            );
        }

        #[test]
        fn resolve_rejects_a_unc_path_that_backup_accepts() {
            for (text, resolved) in [
                (r"\\server\share\data", r"\\server\share\data"),
                ("//server/share/data", r"\\server\share\data"),
                (r"\\server\share", r"\\server\share"),
                (r"\\?\UNC\server\share\data", r"\\?\UNC\server\share\data"),
                (r"\\?\unc\server\share\data", r"\\?\UNC\server\share\data"),
            ] {
                assert_eq!(
                    store(text),
                    Err(PathError::UncStore(resolved.to_owned())),
                    "input {text:?}"
                );
                assert_eq!(
                    backup(text).unwrap().as_path().to_str(),
                    Some(resolved),
                    "input {text:?}"
                );
            }
        }

        #[test]
        fn resolve_rejects_a_unc_path_reached_through_its_base() {
            let document_dir = document_dir_of(r"\\server\share\config\rollcall.toml");
            let profile_dir = ProfileDirectory::new(PathBuf::from(r"\\server\share\me")).unwrap();
            for (text, resolved) in [
                ("data", r"\\server\share\config\data"),
                (r"~\data", r"\\server\share\me\data"),
            ] {
                assert_eq!(
                    store_with(&document_dir, Some(&profile_dir), text),
                    Err(PathError::UncStore(resolved.to_owned())),
                    "input {text:?}"
                );
                assert_eq!(
                    backup_with(&document_dir, Some(&profile_dir), text)
                        .unwrap()
                        .as_path(),
                    Path::new(resolved),
                    "input {text:?}"
                );
            }
        }
    }

    mod backup_directory {
        use super::*;

        #[test]
        fn resolve_destination_joins_a_relative_path_to_the_working_directory() {
            let text: ArgumentPath = "data".parse().unwrap();
            let directory = BackupDirectory::resolve_destination(
                &text,
                Ok(&working_dir()),
                Some(&profile_dir()),
            )
            .unwrap();
            assert_eq!(directory.as_path(), Path::new(r"C:\work\data"));
        }
    }

    mod path_error {
        use super::*;

        #[test]
        fn repeated_percent_names_the_recognized_references() {
            let text = r"%APPDATA%\data";
            let error = store(text).unwrap_err();
            assert_eq!(error, PathError::RepeatedPercent(text.to_owned()));
            let message = error.to_string();
            for part in [text, "`~`", "`%USERPROFILE%`", "at the start"] {
                assert!(message.contains(part), "{message}");
            }
        }
    }
}
