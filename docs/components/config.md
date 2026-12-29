# Configuration rules

Configuration rules (`crates/rollcall-config`) turns the text of a configuration document into a validated `Configuration`, resolves its directories, and resolves the paths given on the command line. It is pure: it accepts text and values, returns values, and never reads the document, the environment, or the disk itself. It is the only crate that depends on `toml`.

---

## Module Architecture

* **`Configuration::parse`** (`lib.rs`): Parses TOML text and validates every setting, including those that the requested operation does not use. It builds the `ReportingPolicy` from the policy values that Attendance defines, and the `DetectionProfile` from Detection's types. It receives only the directories a setting can resolve against, the document's directory and the profile directory, and never the working directory.
* **`document`**: The steps that every level of the document shares: parsing a table and checking its keys, parsing one setting, and combining results without losing a violation.
* **`settings`**: Parses each setting into the type that owns its rule, and supplies the defaults.
* **`violation`**: Names the tables, the settings, and the nodes of the configuration tree where a document can be wrong.
* **`paths`**: Classifies the paths a user writes, the host directories they resolve against, and the directories they resolve to.

---

## Configuration Parsing

* **Exhaustive error reporting:** `Configuration::parse` walks the parsed TOML table setting by setting rather than deserializing directly into a struct. This ensures Rollcall [reports every invalid setting at once](../technical-proposal.md#112-rules) instead of halting on the first error. Directories resolve inside the same walk, so a bad directory and a bad quota land in one list of violations.
* **The expected settings are data:** Walking only what the user wrote cannot find what is absent, so the seven settings are a closed set that exists apart from the document. The same set names the keys that are recognized. Whether a setting is required, and its default, stay where the setting is parsed, because each is used once.
* **Unrecognized keys cannot be dropped:** The code that reads a table runs inside the step that checks its keys, so no caller holds a table without that check. This covers the root, each table, and each adapter exclusion.
* **Violations travel with the result:** Each setting returns a value or its violations. A shared list would let a rejected optional setting look absent and silently take its default.
* **Patterns need two extra steps:** Detection judges the whole pattern list, so entries that are not text are removed first. Their positions are then translated back, and a list with no text left is not passed on, because Detection would call it empty.

---

## Path Resolution

* **Platform-independent Windows paths:** `paths` implements custom Windows path classification instead of relying on `std::path`, whose behavior varies by host OS during cross-platform development.
* **Classified once:** Parsing a written path records whether it is absolute, relative, or anchored to the profile directory, together with its checked segments. Joining checked segments to an absolute base cannot fail, so nothing is validated a second time. A store directory that reaches a network share through its base is caught by the root it inherits.
* **The origin is a type:** Where a path was written decides its base. A command-line path parses as an `ArgumentPath` and joins the working directory; a directory setting parses as a crate-private `ConfiguredPath` and joins the document's directory. Each `resolve` function accepts one kind of text and the one base it allows, so the compiler rejects a command-line path passed to a function for settings, and a base passed to the wrong function.
* **One type per directory:** The working, profile, executable, document, store, and backup directories each have their own type over one private absolute-path representation. The rule "absolute, with no `.` or `..` segment" is enforced once, and one directory cannot be passed where another is expected. A host directory is checked where it is built, so an unusable one is reported as itself rather than through the setting that used it. The working directory is built only when a relative command-line path asks for it, because one that cannot serve as a base must not reject an invocation that never uses it. The document's directory comes only from a resolved configuration document, so it is always that document's parent.
* **Dot segments are rejected, not folded:** Win32 folds `.` and `..` lexically, except in a path that begins with `\\?\`, which it passes to the file system without normalizing. The same text could therefore name different directories depending on its prefix. Rejecting dot segments means that no accepted path depends on that folding. A name that ends in a dot or a space is still accepted, although Win32 strips the ending outside `\\?\` paths, so `data.` and `data` can name one directory: the store or backup then lands in the directory that Windows opens for that text, and nothing is lost.

---

## Enforcing I/O Purity

`crates/rollcall-config/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
