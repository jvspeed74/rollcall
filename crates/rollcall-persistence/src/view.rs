#![expect(
    unused_variables,
    dead_code,
    clippy::missing_errors_doc,
    reason = "scaffold"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rollcall_core::attendance::view::RecordView;
use rollcall_core::calendar::{CorrectionBounds, DateRange, ManualCorrection};
use rollcall_core::observation::ObservationHeader;
use rollcall_core::time::CalendarDate;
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

fn read_range_calendar(
    transaction: &Transaction<'_>,
    file: &Path,
    bounds: CorrectionBounds,
) -> Result<
    (
        BTreeMap<CalendarDate, ManualCorrection>,
        BTreeSet<CalendarDate>,
    ),
    StoreError,
> {
    todo!()
}

fn decode_header_row(file: &Path, row: &Row<'_>) -> Result<ObservationHeader, StoreError> {
    todo!()
}
