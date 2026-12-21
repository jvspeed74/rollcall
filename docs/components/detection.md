# Detection

Detection (`crates/rollcall-detection`) decides whether a network inspection matches the office. It owns the `Snapshot` that an inspection produces, the `DetectionProfile` that is applied to it, the versioned matching rules, classification, and the `observation` record that stores the result. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk.

---

## Module Architecture

* **`snapshot`**: Defines the `Snapshot` and the inspection failure that an inspection produces.
* **`profile`**: Defines the `DetectionProfile`: the office patterns and the admission policy. `DetectionProfile::classify` compares a `Snapshot` with the profile.
* **`rules`**: Defines `RulesVersion` and holds the matching rules of each version (`rules::v1`).
* **`classify`**: Defines `Classification`, the result of classifying a `Snapshot`, along with `OfficeDetectionVerdict` and `Provenance`.
* **`observation`**: Combines a timestamp, detection profile, and network inspection into a storable sample record.

---

## Inspection Classification & Provenance

`DetectionProfile::classify` evaluates every adapter and DNS suffix in a `Snapshot`, recording excluded adapters, admitted suffixes, and pattern matches. The resulting `Classification` exposes the full audit trail alongside the first matching verdict:

* **Single source of truth:** Both `diagnose` (which displays the full classification) and `sample` (which stores the winning match) call `classify`, guaranteeing identical verdicts.
* **Tamper-proof observations:** `NewObservation::new` invokes `classify` internally—callers cannot construct an observation whose verdict contradicts its underlying inspection evidence.
* **Index-based provenance:** A match is recorded as a `Provenance` storing integer indices for the adapter, suffix, and pattern rather than duplicated strings. Text is resolved by index on demand, ensuring it always reflects the exact recorded data.
* **Lossless encoding (`OsText`):** Adapter names and suffixes are stored as raw UTF-16 code units reported by Windows. Converting to standard UTF-8 `String` would replace unpaired surrogates with `U+FFFD`, risking collisions between distinct suffixes in immutable records.

---

## Matching Rule Versioning

Matching rules are versioned as submodules under `rules` (starting with `v1`). A version module holds only the functions that its version introduces. `Ruleset` names the rules that each version uses, so a later version keeps an earlier rule by naming it rather than by repeating it. The order of classification is one of those rules: the order function examines adapters, candidates, and patterns, and applies the other rules through the profile's methods, so a later version can keep an order and change another rule, or the reverse.

* **Forward validation:** New configuration files are validated against `RulesVersion::CURRENT`.
* **Historical fidelity:** Stored profiles are evaluated using the rule version recorded alongside them so historical observations never change meaning across upgrades.
* **Immutability:** Once a release stores observations under a rule version, that module is frozen. Behavioral changes require a new module with a new version number; old modules remain in the codebase and version numbers are never reused.
* **Dropped settings:** A version that drops a kind of setting, such as adapter exclusions, rejects that setting instead of ignoring it. An ignored exclusion would record the office as detected on a network that the user excluded, and the verdict is permanent.

---

## Inspection Step Names

An inspection failure records the name of the failed step as an `InspectionStep`, which accepts names of 1–64 characters matching `[a-z0-9_.-]`. Network inspection supplies the names, and this crate validates them. The accepted set may only be relaxed, never tightened, so that every stored step name stays valid.

---

## Enforcing I/O Purity

`crates/rollcall-detection/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
