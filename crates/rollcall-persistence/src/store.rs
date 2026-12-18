#![expect(
    unused_variables,
    dead_code,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rollcall_config::paths::StoreDirectory;

use crate::error::StoreError;

pub(crate) const INVOCATION_DEADLINE: Duration = Duration::from_millis(10_000);

#[derive(Debug)]
pub struct Store {
    pub(crate) connection: rusqlite::Connection,
    pub(crate) file: PathBuf,
    pub(crate) deadline: Instant,
}

impl Store {
    pub fn open(directory: &StoreDirectory) -> Result<Store, StoreError> {
        Store::open_with_deadline(directory, INVOCATION_DEADLINE)
    }

    pub(crate) fn open_with_deadline(
        directory: &StoreDirectory,
        deadline: Duration,
    ) -> Result<Store, StoreError> {
        todo!()
    }

    pub fn close(self) -> Result<(), StoreError> {
        todo!()
    }
}
