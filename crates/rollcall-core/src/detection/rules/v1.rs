//! Version 1 of the matching rules. The Diagnose slice adds comparison.

#![expect(unused_variables, reason = "scaffold")]
#![cfg_attr(not(test), expect(dead_code, reason = "scaffold"))]

/// Whether `text` is an exact or subdomain pattern of version 1.
pub(crate) fn is_valid_pattern(text: &str) -> bool {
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
