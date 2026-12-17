#![expect(unused_variables, reason = "scaffold")]

use super::profile::DetectionProfile;
use super::snapshot::Snapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    adapters: Vec<AdapterTrace>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterTrace {
    excluded_by: Option<u32>,
    candidates: Vec<CandidateTrace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateTrace {
    admitted: bool,
    pattern_match: Option<u32>,
}

/// The positions of the adapter, suffix candidate, and office pattern that form a match.
///
/// The adapter position refers to [`Snapshot::adapters`], the candidate position to that
/// adapter's [`candidates`](super::snapshot::Adapter::candidates), and the pattern position to
/// the profile's [`patterns`](super::profile::PatternList::patterns). Excluded adapters and
/// unadmitted candidates keep their places in these lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Provenance {
    adapter: u32,
    candidate: u32,
    pattern: u32,
}

/// The outcome of one inspection: whether it matched an office pattern.
///
/// A verdict describes one observation, not a date. An
/// [`NotDetected`](Self::NotDetected) verdict does not by itself make its date
/// [`Remote`](crate::attendance::effective::AttendanceStatus::Remote).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeDetectionVerdict {
    /// An [`OfficePattern`](super::profile::OfficePattern) matched an admitted DNS suffix of an
    /// adapter that is not excluded.
    Detected,
    /// No pattern matched, or the inspection failed.
    NotDetected,
}

/// Matches the DNS suffixes in `snapshot` against the office patterns of `profile`.
///
/// Adapters are examined in snapshot order, skipping excluded ones. Within an adapter, admitted
/// suffix candidates are examined in order, each against the patterns in list order. The first
/// adapter, candidate, and pattern that match form the *match*.
///
/// The result lists every adapter and candidate, including excluded and unadmitted ones.
#[must_use]
pub fn classify(snapshot: &Snapshot, profile: &DetectionProfile) -> Classification {
    todo!()
}

impl Classification {
    #[must_use]
    pub fn adapters(&self) -> &[AdapterTrace] {
        &self.adapters
    }

    /// Returns the first match, or `None` if nothing matched.
    #[must_use]
    pub fn matched(&self) -> Option<Provenance> {
        todo!()
    }

    /// Returns [`OfficeDetectionVerdict::Detected`] exactly when [`matched`](Self::matched) returns
    /// `Some`.
    #[must_use]
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        todo!()
    }
}

impl AdapterTrace {
    #[must_use]
    pub fn excluded_by(&self) -> Option<u32> {
        self.excluded_by
    }

    #[must_use]
    pub fn is_excluded(&self) -> bool {
        self.excluded_by.is_some()
    }

    #[must_use]
    pub fn candidates(&self) -> &[CandidateTrace] {
        &self.candidates
    }
}

impl CandidateTrace {
    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    #[must_use]
    pub fn pattern_match(self) -> Option<u32> {
        self.pattern_match
    }
}

impl Provenance {
    #[must_use]
    pub fn new(adapter: u32, candidate: u32, pattern: u32) -> Self {
        todo!()
    }

    #[must_use]
    pub fn adapter(self) -> u32 {
        self.adapter
    }

    #[must_use]
    pub fn candidate(self) -> u32 {
        self.candidate
    }

    #[must_use]
    pub fn pattern(self) -> u32 {
        self.pattern
    }
}
