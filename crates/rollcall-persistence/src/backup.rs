#![expect(
    unused_variables,
    dead_code,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use rollcall_backup::BackupSequenceNumber;
use rollcall_config::paths::BackupDirectory;
use rollcall_core::time::OffsetTimestamp;

use crate::error::{BackupError, CopyFailure, UnconfirmedArtifact};
use crate::store::Store;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupArtifact {
    path: PathBuf,
    sequence: BackupSequenceNumber,
}

impl BackupArtifact {
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn sequence(&self) -> BackupSequenceNumber {
        self.sequence
    }
}

pub(crate) trait BackupSteps {
    fn reserve(&mut self, store: &mut Store) -> Result<BackupSequenceNumber, BackupError> {
        todo!()
    }

    fn create(&mut self, path: &Path) -> io::Result<File> {
        todo!()
    }

    fn copy(&mut self, store: &Store, path: &Path) -> Result<(), CopyFailure> {
        todo!()
    }

    fn confirm_identity(&mut self, handle: &File) -> Result<(), UnconfirmedArtifact> {
        todo!()
    }

    fn check_integrity(&mut self, path: &Path) -> Result<(), CopyFailure> {
        todo!()
    }

    fn remove(&mut self, path: &Path) -> io::Result<()> {
        todo!()
    }
}

struct SystemSteps;

impl BackupSteps for SystemSteps {}

impl Store {
    /// Copies the store into a new backup artifact in `destination`, and closes the store.
    ///
    /// The next backup sequence number is reserved durably before the file is created. The store
    /// never issues that number again, even if the backup fails, unless the user restores an
    /// earlier artifact over it. [`artifact_file_name`](rollcall_backup::artifact_file_name) names
    /// the file from the number and `at`, and an existing file is never overwritten. A completed
    /// artifact opens without the store's companion files and has passed the database engine's full
    /// integrity check.
    ///
    /// # Errors
    ///
    /// Each [`BackupError`] variant tells what is left at the destination:
    ///
    /// - [`ReservationNotConfirmed`](BackupError::ReservationNotConfirmed) and
    ///   [`SequenceExhausted`](BackupError::SequenceExhausted): no file was created.
    /// - [`DestinationExists`](BackupError::DestinationExists): the existing file is untouched.
    /// - [`CreateFailed`](BackupError::CreateFailed): no file was created, for example because
    ///   `destination` does not exist.
    /// - [`CopyFailed`](BackupError::CopyFailed): the copy or its integrity check failed, and the
    ///   file was removed.
    /// - [`CopyAndRemovalFailed`](BackupError::CopyAndRemovalFailed): the copy and then the removal
    ///   failed, so the file remains.
    /// - [`ArtifactUnconfirmed`](BackupError::ArtifactUnconfirmed): the file was not confirmed to
    ///   be the one this call created, so it is left in place.
    /// - [`StoreNotClosed`](BackupError::StoreNotClosed): the copy is complete and left in place,
    ///   but the store did not close.
    pub fn backup(
        self,
        destination: &BackupDirectory,
        at: OffsetTimestamp,
    ) -> Result<BackupArtifact, BackupError> {
        backup_with(self, &mut SystemSteps, destination, at)
    }
}

/// Runs [`Store::backup`] with its individual steps supplied by `steps`, so that a test can make
/// any one of them fail.
pub(crate) fn backup_with<S: BackupSteps>(
    store: Store,
    steps: &mut S,
    destination: &BackupDirectory,
    at: OffsetTimestamp,
) -> Result<BackupArtifact, BackupError> {
    todo!()
}
