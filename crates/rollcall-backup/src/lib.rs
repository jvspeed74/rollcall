#![expect(unused_variables, clippy::missing_errors_doc, reason = "scaffold")]

use std::num::NonZeroU64;

use rollcall_core::time::OffsetTimestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BackupSequenceNumber(NonZeroU64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidBackupSequenceNumber {
    #[error("a backup sequence number is at least 1, got 0")]
    Zero,
    #[error("a backup sequence number is at most 9223372036854775807, got {0}")]
    AboveMaximum(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the backup sequence is exhausted after 9223372036854775807")]
pub struct BackupSequenceExhausted;

impl BackupSequenceNumber {
    pub fn new(value: u64) -> Result<Self, InvalidBackupSequenceNumber> {
        todo!()
    }

    #[must_use]
    pub fn get(self) -> u64 {
        self.0.get()
    }

    pub fn next_after(last: Option<Self>) -> Result<Self, BackupSequenceExhausted> {
        todo!()
    }
}

/// Returns the file name of a backup artifact, such as `rollcall-20251215T143005Z-42.sqlite3`.
///
/// The name holds `at` in UTC to the whole second, then `sequence`. The offset of `at` does not
/// change the name. Fractions of a second are truncated, not rounded.
#[must_use]
pub fn artifact_file_name(sequence: BackupSequenceNumber, at: OffsetTimestamp) -> String {
    todo!()
}
