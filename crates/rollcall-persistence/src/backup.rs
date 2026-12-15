#![expect(
    unused_variables,
    dead_code,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use rollcall_core::backup::BackupSequenceNumber;
use rollcall_core::paths::BackupDirectory;
use rollcall_core::time::RecordedInstant;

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
    pub fn backup(
        self,
        destination: &BackupDirectory,
        at: RecordedInstant,
    ) -> Result<BackupArtifact, BackupError> {
        backup_with(self, &mut SystemSteps, destination, at)
    }
}

pub(crate) fn backup_with<S: BackupSteps>(
    store: Store,
    steps: &mut S,
    destination: &BackupDirectory,
    at: RecordedInstant,
) -> Result<BackupArtifact, BackupError> {
    todo!()
}
