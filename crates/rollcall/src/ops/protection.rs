#![expect(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use rollcall_config::paths::BackupDirectory;
use rollcall_core::time::OffsetTimestamp;
use rollcall_persistence::Store;

use crate::Report;
use crate::error::InvocationError;

pub(crate) fn backup(
    store: Store,
    destination: &BackupDirectory,
    at: OffsetTimestamp,
) -> Result<Report, InvocationError> {
    todo!()
}
