#![expect(dead_code, unused_variables, reason = "scaffold")]

use rollcall_detection::snapshot::Snapshot;

use crate::raw::RawReport;

// The matching rules have a version and this translation has none. A change to the translation
// therefore leaves no mark in the record: the store cannot show which snapshots were translated
// before the change and which after.
pub(crate) fn translate(report: RawReport) -> Snapshot {
    todo!()
}
