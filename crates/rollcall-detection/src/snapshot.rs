#![expect(clippy::missing_errors_doc, reason = "scaffold")]

use std::fmt;
use std::net::Ipv4Addr;
use std::num::NonZeroU32;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuffixSource {
    Primary,
    Search,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OsText(Box<[u16]>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    adapters: Vec<Adapter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    name: OsText,
    kind: OsText,
    candidates: Vec<SuffixCandidate>,
    ipv4: Vec<Ipv4Addr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuffixCandidate {
    value: OsText,
    source: SuffixSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionFailure {
    step: InspectionStep,
    os_error: Option<Win32ErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InspectionStep(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidInspectionStep {
    #[error("an inspection step is empty")]
    Empty,
    #[error("an inspection step of {length} bytes exceeds 64 bytes")]
    TooLong { length: usize },
    #[error("byte {byte:#04x} at index {index} is outside [a-z0-9_.-]")]
    InvalidByte { index: usize, byte: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Win32ErrorCode(NonZeroU32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("0 is NO_ERROR, which is not an operating-system failure code")]
pub struct ZeroWin32ErrorCode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inspection {
    Completed(Snapshot),
    Failed(InspectionFailure),
}

impl OsText {
    #[must_use]
    pub fn new(units: Vec<u16>) -> Self {
        Self(units.into_boxed_slice())
    }

    #[must_use]
    pub fn units(&self) -> &[u16] {
        &self.0
    }

    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        char::decode_utf16(self.0.iter().copied()).all(|c| c.is_ok())
    }

    #[must_use]
    pub fn to_utf8(&self) -> Option<String> {
        String::from_utf16(&self.0).ok()
    }
}

impl From<Vec<u16>> for OsText {
    fn from(units: Vec<u16>) -> Self {
        Self::new(units)
    }
}

impl From<&str> for OsText {
    fn from(text: &str) -> Self {
        Self::new(text.encode_utf16().collect())
    }
}

impl Snapshot {
    #[must_use]
    pub fn new(adapters: Vec<Adapter>) -> Self {
        Self { adapters }
    }

    #[must_use]
    pub fn adapters(&self) -> &[Adapter] {
        &self.adapters
    }
}

impl Adapter {
    #[must_use]
    pub fn new(
        name: OsText,
        kind: OsText,
        candidates: Vec<SuffixCandidate>,
        ipv4: Vec<Ipv4Addr>,
    ) -> Self {
        Self {
            name,
            kind,
            candidates,
            ipv4,
        }
    }

    #[must_use]
    pub fn name(&self) -> &OsText {
        &self.name
    }

    #[must_use]
    pub fn kind(&self) -> &OsText {
        &self.kind
    }

    #[must_use]
    pub fn candidates(&self) -> &[SuffixCandidate] {
        &self.candidates
    }

    #[must_use]
    pub fn ipv4(&self) -> &[Ipv4Addr] {
        &self.ipv4
    }
}

impl SuffixCandidate {
    #[must_use]
    pub fn new(value: OsText, source: SuffixSource) -> Self {
        Self { value, source }
    }

    #[must_use]
    pub fn value(&self) -> &OsText {
        &self.value
    }

    #[must_use]
    pub fn source(&self) -> SuffixSource {
        self.source
    }
}

impl InspectionFailure {
    #[must_use]
    pub fn new(step: InspectionStep, os_error: Option<Win32ErrorCode>) -> Self {
        Self { step, os_error }
    }

    #[must_use]
    pub fn step(&self) -> &InspectionStep {
        &self.step
    }

    #[must_use]
    pub fn os_error(&self) -> Option<Win32ErrorCode> {
        self.os_error
    }
}

impl InspectionStep {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for InspectionStep {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for InspectionStep {
    type Err = InvalidInspectionStep;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text.to_owned())
    }
}

impl TryFrom<String> for InspectionStep {
    type Error = InvalidInspectionStep;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.is_empty() {
            return Err(InvalidInspectionStep::Empty);
        }

        if text.len() > 64 {
            return Err(InvalidInspectionStep::TooLong { length: text.len() });
        }

        for (index, byte) in text.bytes().enumerate() {
            if !(byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || byte == b'-'
                || byte == b'_'
                || byte == b'.')
            {
                return Err(InvalidInspectionStep::InvalidByte { index, byte });
            }
        }

        Ok(InspectionStep(text))
    }
}

impl Win32ErrorCode {
    pub fn new(code: u32) -> Result<Self, ZeroWin32ErrorCode> {
        NonZeroU32::new(code).ok_or(ZeroWin32ErrorCode).map(Self)
    }

    #[must_use]
    pub fn get(self) -> u32 {
        self.0.get()
    }
}

impl TryFrom<u32> for Win32ErrorCode {
    type Error = ZeroWin32ErrorCode;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        Self::new(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_text_with_paired_surrogates_is_well_formed_and_converts() {
        for (units, expected) in [
            (vec![0x0063, 0x006F], "co"),
            (vec![0xD83D, 0xDE00], "😀"),
            (vec![], ""),
        ] {
            let text = OsText::new(units);
            assert!(text.is_well_formed(), "{expected:?}");
            assert_eq!(text.to_utf8().as_deref(), Some(expected));
        }
    }

    #[test]
    fn os_text_with_lone_surrogate_is_ill_formed_and_has_no_utf8() {
        for units in [vec![0xDE00, 0xD83D], vec![0xD83D, 0x0063]] {
            let text = OsText::new(units.clone());
            assert!(!text.is_well_formed(), "{units:04X?}");
            assert_eq!(text.to_utf8(), None, "{units:04X?}");
        }
    }

    #[test]
    fn os_text_from_str_encodes_utf16_units() {
        assert_eq!(OsText::from("co").units(), [0x0063, 0x006F]);
        assert_eq!(OsText::from("😀").units(), [0xD83D, 0xDE00]);
    }

    #[test]
    fn inspection_step_accepts_lengths_1_through_64_of_allowed_bytes() {
        for text in ["a", &"a".repeat(64), "get_adapters_addresses", "a0_.-"] {
            let step: InspectionStep = text.parse().unwrap();
            assert_eq!(step.as_str(), text);
            assert_eq!(step.to_string(), text);
        }
    }

    #[test]
    fn inspection_step_rejects_empty_text() {
        assert_eq!(
            "".parse::<InspectionStep>(),
            Err(InvalidInspectionStep::Empty)
        );
    }

    #[test]
    fn inspection_step_rejects_more_than_64_bytes() {
        assert_eq!(
            "a".repeat(65).parse::<InspectionStep>(),
            Err(InvalidInspectionStep::TooLong { length: 65 })
        );
    }

    #[test]
    fn inspection_step_rejects_first_byte_outside_allowed_set() {
        for (text, index, byte) in [
            ("A", 0, b'A'),
            ("get/adapters", 3, b'/'),
            ("dns.é", 4, 0xC3),
        ] {
            assert_eq!(
                text.parse::<InspectionStep>(),
                Err(InvalidInspectionStep::InvalidByte { index, byte }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn win32_error_code_rejects_zero() {
        assert_eq!(Win32ErrorCode::new(0), Err(ZeroWin32ErrorCode));
        assert_eq!(Win32ErrorCode::try_from(0), Err(ZeroWin32ErrorCode));
    }

    #[test]
    fn win32_error_code_keeps_nonzero_code() {
        for code in [1, 5, u32::MAX] {
            assert_eq!(Win32ErrorCode::new(code).map(Win32ErrorCode::get), Ok(code));
            assert_eq!(
                Win32ErrorCode::try_from(code).map(Win32ErrorCode::get),
                Ok(code)
            );
        }
    }
}
