//! Version 1 of the matching rules.

#![expect(unused_variables, reason = "scaffold")]
#![expect(dead_code, reason = "scaffold")]

use crate::detection::snapshot::OsText;

/// Whether `text` is an exact or subdomain pattern of version 1.
pub(crate) fn is_valid_pattern(text: &str) -> bool {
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
    fn is_valid_pattern_accepts_exact_and_subdomain_forms() {
        for text in [
            "corp.example",
            "*.corp.example",
            "corp",
            "my-corp.example",
            "host1.example",
            "ß.example",
        ] {
            assert!(is_valid_pattern(text), "input {text:?}");
        }
    }

    #[test]
    #[ignore = "scaffold"]
    fn is_valid_pattern_rejects_invalid_forms() {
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
            ".corp.example",
            "*",
            "*.",
            "*.*.example",
            "",
        ] {
            assert!(!is_valid_pattern(text), "input {text:?}");
        }
    }
}
