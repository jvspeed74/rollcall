#![expect(
    unused_variables,
    dead_code,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::path::Path;

use rollcall_core::attendance::qualification::DayCounts;
use rollcall_core::detection::profile::DetectionProfile;
use rollcall_core::detection::snapshot::Snapshot;
use rollcall_core::observation::{
    NewObservation, ObservationHeader, ObservationNumber, StoredObservation,
};
use rollcall_core::time::CalendarDate;
use rusqlite::Transaction;

use crate::error::StoreError;
use crate::store::Store;

impl Store {
    pub fn append_observation(
        &mut self,
        observation: &NewObservation,
    ) -> Result<(ObservationNumber, DayCounts), StoreError> {
        todo!()
    }

    pub fn stored_observation(
        &mut self,
        number: ObservationNumber,
    ) -> Result<Option<StoredObservation>, StoreError> {
        todo!()
    }
}

fn find_or_insert_profile(
    transaction: &Transaction<'_>,
    file: &Path,
    profile: &DetectionProfile,
) -> Result<i64, StoreError> {
    todo!()
}

fn reuse_or_insert_snapshot(
    transaction: &Transaction<'_>,
    file: &Path,
    snapshot: &Snapshot,
) -> Result<i64, StoreError> {
    todo!()
}

fn insert_observation(
    transaction: &Transaction<'_>,
    file: &Path,
    observation: &NewObservation,
    profile_id: i64,
    snapshot_id: Option<i64>,
) -> Result<ObservationNumber, StoreError> {
    todo!()
}

fn read_day_headers(
    transaction: &Transaction<'_>,
    file: &Path,
    date: CalendarDate,
) -> Result<Vec<ObservationHeader>, StoreError> {
    todo!()
}
