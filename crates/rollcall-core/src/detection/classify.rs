//! The classification of a snapshot under a detection profile.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Provenance {
    adapter: u32,
    candidate: u32,
    pattern: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Office,
    NonOffice,
}

#[must_use]
pub fn classify(snapshot: &Snapshot, profile: &DetectionProfile) -> Classification {
    todo!()
}

impl Classification {
    #[must_use]
    pub fn adapters(&self) -> &[AdapterTrace] {
        &self.adapters
    }

    #[must_use]
    pub fn matched(&self) -> Option<Provenance> {
        todo!()
    }

    #[must_use]
    pub fn verdict(&self) -> Verdict {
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
