# Configuration rules

Configuration rules (`crates/rollcall-config`) turns the text of a configuration document into a validated `Configuration`, and resolves its directories. It is pure: it accepts text and values, returns values, and never reads the document, the environment, or the disk itself. It is the only crate that depends on `toml`.

---

## Module Architecture

* **`parse_and_validate`** (`lib.rs`): Parses TOML text and validates every setting, including those that the requested operation does not use. It builds the `ReportingPolicy` from the policy values that Attendance defines, and the `DetectionProfile` from Detection's types.
* **`document`**: Parses the text into a TOML table, takes tables out of it, and reports the keys that no setting claims.
* **`paths`**: Classifies and resolves directory settings and command-line directories.

---

## Configuration Parsing

* **Exhaustive error reporting:** `parse_and_validate` walks the parsed TOML table setting by setting rather than deserializing directly into a struct. This ensures Rollcall [reports every invalid setting at once](../technical-proposal.md#112-rules) instead of halting on the first error.

---

## Path Resolution

* **Platform-independent Windows paths:** `paths` implements custom Windows path classification instead of relying on `std::path`, whose behavior varies by host OS during cross-platform development. Validation runs a second time after joining relative paths to their base directory—ensuring a store directory resolving to a network share is rejected even if the raw setting appeared local.
* **Dot segments are rejected, not folded:** a `.` or `..` segment is an error because folding `..` away is only correct when no earlier segment is a symlink or junction, and `paths` cannot ask the filesystem. A lexical fold could silently name a different directory than the operating system would.

---

## Enforcing I/O Purity

`crates/rollcall-config/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
