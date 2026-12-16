#![expect(
    unused_variables,
    dead_code,
    clippy::needless_pass_by_value,
    reason = "scaffold"
)]

use rollcall_core::detection::profile::{AdapterExclusion, DetectionProfile};
use rollcall_core::detection::snapshot::{Snapshot, SuffixSource};
use rollcall_core::time::RecordedInstant;

use crate::error::{ProfileAttribute, ValueDefect};

pub(crate) const SNAPSHOT_FORMAT: u8 = 0x01;
pub(crate) const PROFILE_KEY_FORMAT: u8 = 0x01;
pub(crate) const MAX_VARINT_BYTES: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredExclusion {
    pub(crate) target: String,
    pub(crate) text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredProfile {
    pub(crate) rules_version: i64,
    pub(crate) admitted_sources: String,
    pub(crate) patterns: Vec<String>,
    pub(crate) exclusions: Vec<StoredExclusion>,
    pub(crate) content_key: Vec<u8>,
}

pub(crate) fn encode_snapshot(snapshot: &Snapshot) -> Vec<u8> {
    todo!()
}

pub(crate) fn decode_snapshot(bytes: &[u8]) -> Result<Snapshot, ValueDefect> {
    todo!()
}

pub(crate) fn content_key(profile: &DetectionProfile) -> Vec<u8> {
    todo!()
}

pub(crate) fn decode_profile(
    stored: StoredProfile,
) -> Result<DetectionProfile, (ProfileAttribute, ValueDefect)> {
    todo!()
}

fn decode_admitted_sources(text: &str) -> Result<Vec<SuffixSource>, ValueDefect> {
    todo!()
}

fn decode_exclusion(target: &str, text: String) -> Result<AdapterExclusion, ValueDefect> {
    todo!()
}

pub(crate) fn encode_instant(instant: RecordedInstant) -> (i64, i32, i32) {
    todo!()
}

pub(crate) fn decode_instant(
    second: i64,
    nanosecond: i64,
    offset_seconds: i64,
) -> Result<RecordedInstant, ValueDefect> {
    todo!()
}
