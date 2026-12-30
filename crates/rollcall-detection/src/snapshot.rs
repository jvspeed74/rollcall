use std::fmt;
use std::net::Ipv4Addr;
use std::num::NonZeroU32;
use std::str::FromStr;

/// The role in which the operating system reports a DNS suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuffixSource {
    /// The adapter's single connection-specific domain name.
    Primary,
    /// A domain that the operating system appends to unqualified names during name resolution.
    Search,
}

/// Text held as UTF-16 code units, exactly as given.
///
/// Text is *well formed* if every high surrogate (`0xD800..=0xDBFF`) is immediately followed by a
/// low surrogate (`0xDC00..=0xDFFF`) and every low surrogate immediately follows a high surrogate;
/// otherwise it is *ill formed*. An ill-formed value is retained, not repaired. Only well-formed
/// text converts to a `String`, through [`to_utf8`](Self::to_utf8).
///
/// Equality and hashing compare the units, so two ill-formed values that differ in an unpaired
/// surrogate are distinct.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OsText(Box<[u16]>);

/// The adapters that one inspection read from the host, in the order the operating system reported
/// them.
///
/// Each adapter was *active*, meaning its operational status was up, when read. A snapshot can hold
/// no adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    adapters: Vec<Adapter>,
}

/// One network adapter with the DNS suffixes and IPv4 addresses that the operating system
/// associates with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    name: OsText,
    description: OsText,
    candidates: Vec<SuffixCandidate>,
    ipv4: Vec<Ipv4Addr>,
}

/// One DNS suffix reported for one adapter, with the [`SuffixSource`] in which it was reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuffixCandidate {
    value: OsText,
    source: SuffixSource,
}

/// The index of an adapter in [`Snapshot::adapters`], counted from 0.
///
/// Classification indexes at most 2³² adapters of a snapshot, and stops tracing after that many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AdapterIndex(u32);

/// The index of a suffix candidate in its adapter's [`Adapter::candidates`], counted from 0.
///
/// Classification indexes at most 2³² candidates of an adapter, and stops tracing after that many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CandidateIndex(u32);

/// An inspection that did not complete: the step that failed and, when the operating system
/// supplied one, its error code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionFailure {
    step: InspectionStep,
    os_error: Option<Win32ErrorCode>,
}

/// The name of an inspection step, such as `get_adapters_addresses`.
///
/// A name is 1 to 64 bytes long, and every byte is one of `a-z`, `0-9`, `_`, `.`, or `-`. Build
/// one with [`FromStr`] or [`TryFrom<String>`]; both return [`InvalidInspectionStep`] for a text
/// outside that set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InspectionStep(String);

/// The reason a text is not a valid [`InspectionStep`].
///
/// Conversion checks the length before the bytes, so a text longer than 64 bytes yields
/// [`TooLong`](Self::TooLong) even if it also holds a byte outside the accepted set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidInspectionStep {
    #[error("an inspection step is empty")]
    Empty,
    /// `length` is the text's length in bytes.
    #[error(
        "an inspection step of {length} bytes exceeds {max} bytes",
        max = InspectionStep::MAX_LENGTH
    )]
    TooLong { length: usize },
    /// `index` is the position in bytes, counted from 0, of the first byte outside the accepted
    /// set, and `byte` is the byte at `index`. For a non-ASCII character, `byte` is the first byte
    /// of its UTF-8 encoding.
    #[error("byte {byte:#04x} at index {index} is outside [a-z0-9_.-]")]
    InvalidByte { index: usize, byte: u8 },
}

/// An operating-system error code that identifies a failure.
///
/// Any nonzero `u32` is accepted, without a check against known error codes. Zero is `NO_ERROR`,
/// which is not a failure, so it cannot be represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Win32ErrorCode(NonZeroU32);

/// The error returned for a [`Win32ErrorCode`] built from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("0 is NO_ERROR, which is not an operating-system failure code")]
pub struct ZeroWin32ErrorCode;

/// The outcome of one inspection: a [`Snapshot`], or an [`InspectionFailure`].
///
/// An inspection that did not finish is `Failed`, even if it had already read some adapters;
/// `Completed` holds only the snapshot of a finished inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inspection {
    Completed(Snapshot),
    Failed(InspectionFailure),
}

impl OsText {
    /// Creates text from `units`, which need not be well formed.
    #[must_use]
    pub fn new(units: Vec<u16>) -> Self {
        Self(units.into_boxed_slice())
    }

    /// Returns the UTF-16 code units exactly as given, including unpaired surrogates.
    #[must_use]
    pub fn units(&self) -> &[u16] {
        &self.0
    }

    /// Returns `true` if the text is well formed; empty text is well formed.
    ///
    /// Runs in O(n) time in the number of units and does not allocate.
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        char::decode_utf16(self.0.iter().copied()).all(|c| c.is_ok())
    }

    /// Returns the text as a `String`, or `None` if the text is ill formed.
    ///
    /// Returns `Some` exactly when [`is_well_formed`](Self::is_well_formed) returns `true`. An
    /// unpaired surrogate is never replaced with `U+FFFD`.
    ///
    /// Runs in O(n) time in the number of units and allocates the `String`.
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

/// Encodes the text as UTF-16. The result is always well formed.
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

    /// Returns the adapter at `index`, or `None` if `index` is past the last adapter.
    #[must_use]
    pub fn adapter(&self, index: AdapterIndex) -> Option<&Adapter> {
        self.adapters.get(usize::try_from(index.get()).ok()?)
    }
}

impl Adapter {
    /// Creates an adapter whose `name` is the name the operating system shows the user and whose
    /// `description` is the operating system's text describing the device. Every value is kept as
    /// given.
    #[must_use]
    pub fn new(
        name: OsText,
        description: OsText,
        candidates: Vec<SuffixCandidate>,
        ipv4: Vec<Ipv4Addr>,
    ) -> Self {
        Self {
            name,
            description,
            candidates,
            ipv4,
        }
    }

    /// Returns the name that the operating system shows the user for the adapter.
    ///
    /// The name can be empty, and it need not be unique among the adapters of one snapshot.
    #[must_use]
    pub fn name(&self) -> &OsText {
        &self.name
    }

    /// Returns the operating system's text describing the adapter's device.
    ///
    /// The description can be empty, and it need not be unique among the adapters of one snapshot.
    #[must_use]
    pub fn description(&self) -> &OsText {
        &self.description
    }

    /// Returns the adapter's suffix candidates in the order the operating system reported them.
    ///
    /// Empty and repeated values are retained.
    #[must_use]
    pub fn candidates(&self) -> &[SuffixCandidate] {
        &self.candidates
    }

    /// Returns the suffix candidate at `index`, or `None` if `index` is past the last candidate.
    #[must_use]
    pub fn candidate(&self, index: CandidateIndex) -> Option<&SuffixCandidate> {
        self.candidates.get(usize::try_from(index.get()).ok()?)
    }

    /// Returns the adapter's unicast IPv4 addresses.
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

    /// Returns the suffix as reported, before any normalization.
    ///
    /// The suffix can be empty or ill formed.
    #[must_use]
    pub fn value(&self) -> &OsText {
        &self.value
    }

    #[must_use]
    pub fn source(&self) -> SuffixSource {
        self.source
    }
}

impl AdapterIndex {
    #[must_use]
    pub fn new(index: u32) -> Self {
        Self(index)
    }

    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

impl CandidateIndex {
    #[must_use]
    pub fn new(index: u32) -> Self {
        Self(index)
    }

    #[must_use]
    pub fn get(self) -> u32 {
        self.0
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

    /// Returns the operating system's error code for the failed step, or `None` if the operating
    /// system supplied none.
    #[must_use]
    pub fn os_error(&self) -> Option<Win32ErrorCode> {
        self.os_error
    }
}

impl InspectionStep {
    const MAX_LENGTH: usize = 64;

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
        // Stored step names must pass this check again when read back, so the accepted set may only
        // grow. The store's table constraint fixes the same set, so widening the set also takes a
        // new version of the store's structure.
        if text.is_empty() {
            return Err(InvalidInspectionStep::Empty);
        }

        if text.len() > Self::MAX_LENGTH {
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
    /// Wraps `code` as a [`Win32ErrorCode`].
    ///
    /// # Errors
    ///
    /// Returns [`ZeroWin32ErrorCode`] if `code` is 0.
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
    fn inspection_step_checks_length_before_bytes() {
        let text = format!("A{}", "a".repeat(64));
        assert_eq!(
            text.parse::<InspectionStep>(),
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
