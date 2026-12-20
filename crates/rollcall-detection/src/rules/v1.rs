#![expect(unused_variables, reason = "scaffold")]
#![expect(dead_code, reason = "scaffold")]

//! The functions that version 1 of the matching rules introduces.
//!
//! Once a release stores observations under version 1, the behavior of these functions must not
//! change, because a stored verdict is explained by them. Put a changed rule in a new version.

use crate::profile::{AdmissionPolicy, OfficePattern, PatternDefect, PatternList};
use crate::snapshot::{Adapter, OsText, SuffixSource};

/// A DNS suffix in the form that [`matches()`] compares: a domain name, left after removing one
/// trailing dot if the suffix has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedSuffix(String);

impl NormalizedSuffix {
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Returns why `text` is not a valid office pattern, or `None` if it is one.
///
/// Reports one defect for a text that has several; which one is unspecified.
pub(crate) fn pattern_defect(text: &str) -> Option<PatternDefect> {
    if text.is_empty() {
        Some(PatternDefect::Empty)
    } else if text.chars().any(char::is_whitespace) {
        Some(PatternDefect::Whitespace)
    } else if text.ends_with('.') {
        Some(PatternDefect::TrailingDot)
    } else if text.split('.').any(str::is_empty) {
        Some(PatternDefect::EmptyLabel)
    } else if text.strip_prefix("*.").unwrap_or(text).contains('*') {
        Some(PatternDefect::MisplacedStar)
    } else {
        None
    }
}

pub(crate) fn admits(policy: &AdmissionPolicy, source: SuffixSource) -> bool {
    todo!()
}

pub(crate) fn exclusion_for(policy: &AdmissionPolicy, adapter: &Adapter) -> Option<u32> {
    todo!()
}

/// Returns the position of the first pattern in `patterns` that matches `suffix`.
pub(crate) fn pattern_match(patterns: &PatternList, suffix: &OsText) -> Option<u32> {
    todo!()
}

/// Returns `suffix` as a [`NormalizedSuffix`], or `None` if it can match no pattern.
///
/// Such a suffix is empty, is not valid UTF-16, or is not a domain name once one trailing dot is
/// removed.
pub(crate) fn normalize_suffix(suffix: &OsText) -> Option<NormalizedSuffix> {
    todo!()
}

pub(crate) fn matches(pattern: &OfficePattern, suffix: &NormalizedSuffix) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_defect_accepts_exact_and_subdomain_forms() {
        for text in [
            "corp.example",
            "*.corp.example",
            "corp",
            "my-corp.example",
            "host1.example",
            "ß.example",
        ] {
            assert_eq!(pattern_defect(text), None, "input {text:?}");
        }
    }

    #[test]
    fn pattern_defect_rejects_invalid_forms() {
        for text in [
            "*corp.example",
            "a.*.example",
            "**.example",
            "corp..example",
            "corp.example.",
            " corp.example",
            "corp. example",
            "corp\t.example",
            "corp.example\n",
            "corp\u{c}.example",
            "corp\r.example",
            "corp\u{b}.example",
            "corp\u{85}.example",
            "corp\u{a0}.example",
            "corp\u{2003}.example",
            "corp\u{2028}.example",
            "corp\u{3000}.example",
            ".corp.example",
            "*",
            "*.",
            "*.*.example",
            "",
        ] {
            assert!(pattern_defect(text).is_some(), "input {text:?}");
        }
        for (text, defect) in [
            ("", PatternDefect::Empty),
            ("corp..example", PatternDefect::EmptyLabel),
            ("corp.example.", PatternDefect::TrailingDot),
            (" corp.example", PatternDefect::Whitespace),
            ("corp\u{3000}.example", PatternDefect::Whitespace),
            ("*corp.example", PatternDefect::MisplacedStar),
        ] {
            assert_eq!(pattern_defect(text), Some(defect), "input {text:?}");
        }
    }
}
