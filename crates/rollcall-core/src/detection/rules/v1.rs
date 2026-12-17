#![expect(unused_variables, reason = "scaffold")]
#![expect(dead_code, reason = "scaffold")]

use super::PatternDefect;
use crate::detection::profile::{AdapterExclusion, AdmissionPolicy, ProfileError};
use crate::detection::snapshot::{Adapter, OsText, SuffixSource};

pub(crate) fn check_pattern(text: &str) -> Result<(), PatternDefect> {
    todo!()
}

pub(crate) fn check_exclusion(exclusion: &AdapterExclusion) -> Result<(), ProfileError> {
    todo!()
}

pub(crate) fn admits(policy: &AdmissionPolicy, source: SuffixSource) -> bool {
    todo!()
}

pub(crate) fn exclusion_for(policy: &AdmissionPolicy, adapter: &Adapter) -> Option<u32> {
    todo!()
}

pub(crate) fn normalize_suffix(suffix: &OsText) -> Option<String> {
    todo!()
}

pub(crate) fn pattern_matches(pattern: &str, normalized_suffix: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "scaffold"]
    fn check_pattern_accepts_exact_and_subdomain_forms() {
        for text in [
            "corp.example",
            "*.corp.example",
            "corp",
            "my-corp.example",
            "host1.example",
            "ß.example",
        ] {
            assert_eq!(check_pattern(text), Ok(()), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn check_pattern_rejects_invalid_forms() {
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
            assert!(check_pattern(text).is_err(), "input {text:?}");
        }
        for (text, defect) in [
            ("", PatternDefect::Empty),
            ("corp..example", PatternDefect::EmptyLabel),
            ("corp.example.", PatternDefect::TrailingDot),
            (" corp.example", PatternDefect::Whitespace),
            ("corp\u{3000}.example", PatternDefect::Whitespace),
            ("*corp.example", PatternDefect::MisplacedStar),
        ] {
            assert_eq!(check_pattern(text), Err(defect), "input {text:?}");
        }
    }
}
