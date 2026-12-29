//! Builders and property-test generators for snapshots and detection profiles.
//!
//! Every value is built through the public constructors, so it is one that production code could
//! build. Other crates reach this module through the `test-util` feature,
//! which only their dev-dependencies enable.

use std::net::Ipv4Addr;

use proptest::prelude::*;
use proptest::sample::Index;

use crate::profile::{
    AdapterExclusion, AdmissionPolicy, AdmittedSources, DetectionProfile, ExclusionText,
    PatternList,
};
use crate::rules::RulesVersion;
use crate::snapshot::{Adapter, OsText, Snapshot, SuffixCandidate, SuffixSource};

/// Returns the proptest configuration that every detection property uses: 4 times the default
/// number of cases, so `PROPTEST_CASES` scales it.
#[must_use]
pub fn config() -> ProptestConfig {
    ProptestConfig::with_cases(4 * ProptestConfig::default().cases)
}

/// Builds an adapter with no IPv4 addresses.
#[must_use]
pub fn adapter(name: &str, description: &str, candidates: Vec<SuffixCandidate>) -> Adapter {
    Adapter::new(name.into(), description.into(), candidates, Vec::new())
}

/// Builds a suffix candidate.
#[must_use]
pub fn candidate(value: &str, source: SuffixSource) -> SuffixCandidate {
    SuffixCandidate::new(value.into(), source)
}

/// Builds an exclusion text.
///
/// # Panics
///
/// Panics if `text` is empty.
#[must_use]
pub fn exclusion_text(text: &str) -> ExclusionText {
    ExclusionText::new(text.to_owned()).expect("exclusion text is not empty")
}

/// Builds a profile under the current matching rules.
///
/// # Panics
///
/// Panics if `patterns` or `sources` is empty, or if a pattern text is not a valid
/// [`OfficePattern`](crate::profile::OfficePattern).
#[must_use]
pub fn profile(
    patterns: &[&str],
    sources: &[SuffixSource],
    exclusions: Vec<AdapterExclusion>,
) -> DetectionProfile {
    let texts = patterns.iter().map(|text| (*text).to_owned());
    DetectionProfile::new(
        PatternList::parse(RulesVersion::CURRENT, texts).expect("patterns are valid"),
        AdmissionPolicy::new(
            AdmittedSources::new(sources.iter().copied()).expect("at least one source"),
            exclusions,
        ),
    )
}

/// Units that matching treats specially: U+0000, surrogates, U+FFFD, U+FFFF, and letters that
/// full Unicode case folding would equate with ASCII letters.
const SPECIAL_UNITS: [u16; 11] = [
    0x0000, 0xD800, 0xDBFF, 0xDC00, 0xDFFF, 0xFFFD, 0xFFFF, 0x212A, 0x017F, 0x0130, 0x0131,
];

/// Generates text of 0 to 8 UTF-16 units: domain-like ASCII, any unit, or a mix of ASCII and
/// units that matching treats specially (U+0000, surrogates, U+FFFD, U+FFFF, U+00DF, and letters
/// that full Unicode case folding would equate with ASCII letters).
pub fn os_text() -> impl Strategy<Value = OsText> {
    let ascii = prop::sample::select(units("abcABC-."));
    let special = prop_oneof![
        prop::sample::select(SPECIAL_UNITS.to_vec()),
        Just(0x00DF),
        prop::sample::select(units("abK.")),
    ];
    prop_oneof![
        prop::collection::vec(ascii, 0..=8),
        prop::collection::vec(any::<u16>(), 0..=8),
        prop::collection::vec(special, 0..=8),
    ]
    .prop_map(OsText::new)
}

/// Generates a valid office pattern: an exact name of 1 to 3 labels, or `*.` followed by one.
pub fn pattern_text() -> impl Strategy<Value = String> {
    (
        prop::collection::vec("[a-zA-Z0-9ß-]{1,4}", 1..=3),
        any::<bool>(),
    )
        .prop_map(|(labels, subdomain)| {
            let name = labels.join(".");
            if subdomain { format!("*.{name}") } else { name }
        })
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// Names and descriptions shared by adapters and exclusions, so that exclusions sometimes apply.
const ADAPTER_TEXTS: [&str; 6] = ["VPN", "vpn", "Ethernet", "Wi-Fi", "ß", "SS"];

fn adapter_text() -> impl Strategy<Value = OsText> {
    prop_oneof![
        3 => prop::sample::select(ADAPTER_TEXTS.to_vec()).prop_map(OsText::from),
        1 => os_text(),
    ]
}

/// Generates the sources of a profile: primary only, search only, or both.
pub fn sources() -> impl Strategy<Value = Vec<SuffixSource>> {
    prop::sample::select(vec![
        vec![SuffixSource::Primary],
        vec![SuffixSource::Search],
        vec![SuffixSource::Primary, SuffixSource::Search],
    ])
}

fn exclusion() -> impl Strategy<Value = AdapterExclusion> {
    (prop::sample::select(ADAPTER_TEXTS.to_vec()), any::<bool>()).prop_map(|(text, by_name)| {
        let text = exclusion_text(text);
        if by_name {
            AdapterExclusion::Name(text)
        } else {
            AdapterExclusion::Description(text)
        }
    })
}

/// Generates a profile of 1 to 4 valid patterns, every source setting, and 0 to 2 exclusions.
///
/// # Panics
///
/// Generating a value panics if [`pattern_text`] produced an invalid pattern.
pub fn detection_profile() -> impl Strategy<Value = DetectionProfile> {
    (
        prop::collection::vec(pattern_text(), 1..=4),
        sources(),
        prop::collection::vec(exclusion(), 0..=2),
    )
        .prop_map(|(patterns, sources, exclusions)| {
            DetectionProfile::new(
                PatternList::parse(RulesVersion::CURRENT, patterns).expect("patterns are valid"),
                AdmissionPolicy::new(
                    AdmittedSources::new(sources).expect("at least one source"),
                    exclusions,
                ),
            )
        })
}

/// How a generated candidate's value is chosen.
#[derive(Debug, Clone)]
enum CandidateValue {
    /// Derived from the pattern that the index picks, by the numbered variant of
    /// [`derive_suffix`].
    Derived(Index, u8),
    Arbitrary(OsText),
}

#[derive(Debug, Clone)]
struct AdapterSpec {
    name: OsText,
    description: OsText,
    candidates: Vec<(CandidateValue, SuffixSource)>,
    ipv4: Vec<Ipv4Addr>,
}

fn source() -> impl Strategy<Value = SuffixSource> {
    prop_oneof![Just(SuffixSource::Primary), Just(SuffixSource::Search)]
}

fn adapter_spec() -> impl Strategy<Value = AdapterSpec> {
    let value = prop_oneof![
        (any::<Index>(), 0..4_u8)
            .prop_map(|(index, variant)| CandidateValue::Derived(index, variant)),
        os_text().prop_map(CandidateValue::Arbitrary),
    ];
    (
        adapter_text(),
        adapter_text(),
        prop::collection::vec((value, source()), 0..=4),
        prop::collection::vec(any::<u32>().prop_map(Ipv4Addr::from), 0..=2),
    )
        .prop_map(|(name, description, candidates, ipv4)| AdapterSpec {
            name,
            description,
            candidates,
            ipv4,
        })
}

/// Returns a suffix made from `pattern`. Variants 0 to 2 match it, variant 3 does not:
///
/// 0. the pattern itself, with `host` in place of a leading `*`;
/// 1. variant 0 in ASCII upper case;
/// 2. variant 0 with one trailing dot;
/// 3. the base name of a subdomain pattern, or `x.` before an exact pattern.
fn derive_suffix(pattern: &str, variant: u8) -> String {
    let named = match pattern.strip_prefix('*') {
        Some(dot_base) => format!("host{dot_base}"),
        None => pattern.to_owned(),
    };
    match variant {
        0 => named,
        1 => named.to_ascii_uppercase(),
        2 => format!("{named}."),
        _ => match pattern.strip_prefix("*.") {
            Some(base) => base.to_owned(),
            None => format!("x.{pattern}"),
        },
    }
}

/// Generates a profile and a snapshot of 0 to 4 adapters, each with 0 to 4 candidates and 0 to 2
/// addresses. About half of the candidates are derived from one of the profile's patterns.
pub fn profile_and_snapshot() -> impl Strategy<Value = (DetectionProfile, Snapshot)> {
    (
        detection_profile(),
        prop::collection::vec(adapter_spec(), 0..=4),
    )
        .prop_map(|(profile, specs)| {
            let patterns = profile.patterns().as_slice();
            let adapters = specs
                .into_iter()
                .map(|spec| {
                    let candidates = spec
                        .candidates
                        .into_iter()
                        .map(|(value, source)| {
                            let value = match value {
                                CandidateValue::Derived(index, variant) => {
                                    let pattern = index.get(patterns).as_str();
                                    OsText::from(derive_suffix(pattern, variant).as_str())
                                }
                                CandidateValue::Arbitrary(text) => text,
                            };
                            SuffixCandidate::new(value, source)
                        })
                        .collect();
                    Adapter::new(spec.name, spec.description, candidates, spec.ipv4)
                })
                .collect();
            (profile, Snapshot::new(adapters))
        })
}
