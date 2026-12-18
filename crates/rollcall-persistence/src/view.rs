#![expect(
    unused_variables,
    dead_code,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rollcall_attendance::view::RecordView;
use rollcall_core::calendar::DateRange;
use rollcall_core::time::CalendarDate;
use rollcall_declarations::{ManualOverride, OverrideBounds};
use rollcall_detection::observation::ObservationHeader;
use rusqlite::{Row, Transaction};

use crate::error::StoreError;
use crate::store::Store;

impl Store {
    pub fn record_view(&mut self, range: DateRange) -> Result<RecordView, StoreError> {
        todo!()
    }
}

fn read_range_headers(
    transaction: &Transaction<'_>,
    file: &Path,
    range: DateRange,
) -> Result<Vec<ObservationHeader>, StoreError> {
    todo!()
}

fn read_range_declarations(
    transaction: &Transaction<'_>,
    file: &Path,
    bounds: OverrideBounds,
) -> Result<
    (
        BTreeMap<CalendarDate, ManualOverride>,
        BTreeSet<CalendarDate>,
    ),
    StoreError,
> {
    todo!()
}

fn decode_header_row(file: &Path, row: &Row<'_>) -> Result<ObservationHeader, StoreError> {
    todo!()
}
