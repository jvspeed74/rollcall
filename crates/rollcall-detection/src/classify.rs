#![expect(unused_variables, reason = "scaffold")]

use super::profile::{ExclusionIndex, PatternIndex};
use super::snapshot::{AdapterIndex, CandidateIndex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    traces: Vec<AdapterTrace>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterTrace {
    excluded_by: Option<ExclusionIndex>,
    candidate_traces: Vec<CandidateTrace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateTrace {
    admitted: bool,
    pattern_match: Option<PatternIndex>,
}

/// The positions of the adapter, suffix candidate, and office pattern that form a match.
///
/// The adapter position refers to [`Snapshot::adapters`](super::snapshot::Snapshot::adapters),
/// the candidate position to that adapter's
/// [`candidates`](super::snapshot::Adapter::candidates), and the pattern position to
/// [`PatternList::as_slice`](super::profile::PatternList::as_slice) on the profile's pattern list.
/// Excluded adapters and unadmitted candidates keep their places in these lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Provenance {
    adapter: AdapterIndex,
    candidate: CandidateIndex,
    pattern: PatternIndex,
}

/// The outcome of one inspection: whether it matched an office pattern.
///
/// A verdict describes one observation, not a date. An
/// [`NotDetected`](Self::NotDetected) verdict does not by itself make its date
/// `Remote`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeDetectionVerdict {
    /// An [`OfficePattern`](super::profile::OfficePattern) matched an admitted DNS suffix of an
    /// adapter that is not excluded.
    Detected,
    /// No pattern matched, or the inspection failed.
    NotDetected,
}

impl Classification {
    #[must_use]
    pub fn traces(&self) -> &[AdapterTrace] {
        &self.traces
    }

    /// Returns the first match, or `None` if nothing matched.
    #[must_use]
    pub fn provenance(&self) -> Option<Provenance> {
        todo!()
    }

    /// Returns [`OfficeDetectionVerdict::Detected`] exactly when
    /// [`provenance`](Self::provenance) returns `Some`.
    #[must_use]
    pub fn verdict(&self) -> OfficeDetectionVerdict {
        todo!()
    }
}

impl AdapterTrace {
    #[must_use]
    pub fn excluded_by(&self) -> Option<ExclusionIndex> {
        self.excluded_by
    }

    #[must_use]
    pub fn is_excluded(&self) -> bool {
        self.excluded_by.is_some()
    }

    #[must_use]
    pub fn candidate_traces(&self) -> &[CandidateTrace] {
        &self.candidate_traces
    }
}

impl CandidateTrace {
    #[must_use]
    pub fn is_admitted(self) -> bool {
        self.admitted
    }

    #[must_use]
    pub fn pattern_match(self) -> Option<PatternIndex> {
        self.pattern_match
    }
}

impl Provenance {
    #[must_use]
    pub fn new(adapter: AdapterIndex, candidate: CandidateIndex, pattern: PatternIndex) -> Self {
        todo!()
    }

    #[must_use]
    pub fn adapter(self) -> AdapterIndex {
        self.adapter
    }

    #[must_use]
    pub fn candidate(self) -> CandidateIndex {
        self.candidate
    }

    #[must_use]
    pub fn pattern(self) -> PatternIndex {
        self.pattern
    }
}
