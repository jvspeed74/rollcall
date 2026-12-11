#![forbid(unsafe_code)]
use std::num::{NonZeroU32, NonZeroU64};
use jiff::{Timestamp, civil::Date, tz::Offset};

// ---- OS text: lossless UTF-16, possibly empty, possibly ill-formed ----
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OsText(Box<[u16]>);
impl OsText {
    pub fn from_wide(units: &[u16]) -> Self { OsText(units.into()) }
    pub fn as_wide(&self) -> &[u16] { &self.0 }
    pub fn to_str(&self) -> Option<String> { String::from_utf16(&self.0).ok() }
    pub fn is_well_formed(&self) -> bool { char::decode_utf16(self.0.iter().copied()).all(|r| r.is_ok()) }
}

// ---- time ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedInstant { timestamp: Timestamp, offset: Offset }
impl RecordedInstant {
    pub fn new(timestamp: Timestamp, offset: Offset) -> Self { Self { timestamp, offset } }
    pub fn timestamp(&self) -> Timestamp { self.timestamp }
    pub fn offset(&self) -> Offset { self.offset }
    /// The single local-date rule.
    pub fn local_date(&self) -> Date { self.offset.to_datetime(self.timestamp).date() }
}

// ---- detection ----
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SuffixSource { Primary, Search }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SuffixCandidate { pub value: OsText, pub source: SuffixSource }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Adapter { pub name: OsText, pub kind: OsText, pub candidates: Vec<SuffixCandidate>, pub ipv4: Vec<std::net::Ipv4Addr> }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Snapshot { pub adapters: Vec<Adapter> }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InspectionStep(Box<str>); // grammar: 1..=64 bytes of [a-z0-9_.-]
impl InspectionStep {
    pub fn new(s: &str) -> Result<Self, &'static str> {
        if s.is_empty() || s.len() > 64 || !s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b)) { return Err("step"); }
        Ok(Self(s.into()))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Win32ErrorCode(NonZeroU32);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InspectionFailure { pub step: InspectionStep, pub os_error: Option<Win32ErrorCode> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MatchingRulesVersion { V1 }
impl TryFrom<u32> for MatchingRulesVersion { type Error = u32; fn try_from(v: u32) -> Result<Self, u32> { match v { 1 => Ok(Self::V1), o => Err(o) } } }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OfficePattern { supplied: Box<str> } // valid under the profile's version; normalized form derived
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AdmittedSources { PrimaryOnly, SearchOnly, Both }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AdapterExclusion { Name(Box<str>), Kind(Box<str>) }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DetectionProfile { rules: MatchingRulesVersion, patterns: Box<[OfficePattern]>, admitted: AdmittedSources, exclusions: Box<[AdapterExclusion]> }
impl DetectionProfile {
    pub fn patterns(&self) -> &[OfficePattern] { &self.patterns }
}

/// Positions only; value, source and pattern text are looked up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Provenance { adapter: u32, candidate: u32, pattern: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    Completed { snapshot: Snapshot, matched: Option<Provenance> },
    Failed(InspectionFailure),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { Office, NonOffice }

#[derive(Debug)]
pub enum ObservationError { AdapterOutOfRange, CandidateOutOfRange, PatternOutOfRange, LocalDateMismatch }

#[derive(Clone, Debug)]
pub struct NewObservation { at: RecordedInstant, profile: DetectionProfile, evidence: Evidence }
impl NewObservation {
    pub fn new(at: RecordedInstant, profile: DetectionProfile, evidence: Evidence) -> Result<Self, ObservationError> {
        if let Evidence::Completed { snapshot, matched: Some(p) } = &evidence {
            let a = snapshot.adapters.get(p.adapter as usize).ok_or(ObservationError::AdapterOutOfRange)?;
            a.candidates.get(p.candidate as usize).ok_or(ObservationError::CandidateOutOfRange)?;
            profile.patterns().get(p.pattern as usize).ok_or(ObservationError::PatternOutOfRange)?;
        }
        Ok(Self { at, profile, evidence })
    }
    pub fn verdict(&self) -> Verdict {
        match &self.evidence { Evidence::Completed { matched: Some(_), .. } => Verdict::Office, _ => Verdict::NonOffice }
    }
    pub fn matched_candidate(&self) -> Option<&SuffixCandidate> {
        match &self.evidence {
            Evidence::Completed { snapshot, matched: Some(p) } => Some(&snapshot.adapters[p.adapter as usize].candidates[p.candidate as usize]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservationNumber(NonZeroU64);

/// What reports read: no snapshot.
#[derive(Clone, Copy, Debug)]
pub struct ObservationHeader { number: ObservationNumber, at: RecordedInstant, local_date: Date, verdict: Verdict }
impl ObservationHeader {
    pub fn from_stored(number: ObservationNumber, at: RecordedInstant, local_date: Date, verdict: Verdict) -> Result<Self, ObservationError> {
        if at.local_date() != local_date { return Err(ObservationError::LocalDateMismatch); }
        Ok(Self { number, at, local_date, verdict })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayCounts { office: u32, total: u32 }
impl DayCounts { pub fn new(office: u32, total: u32) -> Option<Self> { (office <= total).then_some(Self { office, total }) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttendanceStatus { InPerson, Remote }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionReason(Box<str>); // nonempty
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualCorrection { pub date: Date, pub status: AttendanceStatus, pub reason: Option<CorrectionReason> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BackupSequenceNumber(NonZeroU64);
impl BackupSequenceNumber {
    pub fn first() -> Self { Self(NonZeroU64::MIN) }
    pub fn next_after(last: Option<Self>) -> Option<Self> { match last { None => Some(Self::first()), Some(Self(n)) => n.checked_add(1).filter(|v| v.get() <= i64::MAX as u64).map(Self) } }
}

#[test]
fn local_date_uses_offset() {
    let ts: Timestamp = "2026-03-01T03:30:00Z".parse().unwrap();
    let at = RecordedInstant::new(ts, Offset::from_hours(-5).unwrap());
    assert_eq!(at.local_date(), jiff::civil::date(2026, 2, 28));
}
#[test]
fn probe_formats() {
    let a = jiff::civil::date(-2, 1, 1); let b = jiff::civil::date(-1, 1, 1);
    println!("{a} {b} cmp_text={:?}", a.to_string().cmp(&b.to_string()));
    let t = Timestamp::from_nanosecond(-1_500_000_000).unwrap();
    println!("sec={} sub={}", t.as_second(), t.subsec_nanosecond());
}
