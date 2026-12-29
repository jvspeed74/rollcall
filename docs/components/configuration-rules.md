# Configuration rules

Configuration rules hide how the user writes settings down. The [proposal](../technical-proposal.md#11-configuration) states the settings and the rules for them. The
difficulty lies in one of those rules: every violation is reported, and not only the first.

## Reasons

- **The document is not deserialized into a structure.** A deserializer stops at the first value that does not fit.
  Rollcall examines the document setting by setting and combines the results, so a rejected directory and a rejected
  quota appear in one report.
- **The expected settings exist apart from the document.** An examination of what the user wrote cannot find what the
  user left out. The seven settings are therefore a closed set, and the same set decides which keys are recognized.
  Whether a setting is required, and what its default is, is stated only where that setting is read.
- **Unrecognized keys cannot be overlooked.** The step that opens a table also checks its keys, so no code can hold a
  table whose keys were not checked. This covers the document itself, each of its tables, and each adapter exclusion.
- **A violation travels with the result that it concerns.** Reading a setting gives either a value or its violations. If
  violations were collected in a separate list, a rejected optional setting would look like an absent one and would take
  its default without a report.
- **Patterns need two additional steps.** Detection judges the pattern list as a whole. An entry that is not text is
  therefore removed before the list is judged, and each position that Detection reports is translated back to the
  position in the document. If no text remains, Detection is not asked, because it would also report the list as empty.

## Locating the document

- **No environment variable names the document.** A terminal and a scheduling facility can start Rollcall with different
  environments, and would then read different configurations without a sign of it.
- **A hard link counts as its own location.** When Rollcall is started through a hard link, the default document is the
  one beside the link. This was verified on 2026-12-11 on Windows 11 Home 10.0.26300 with rustc 1.100.0. A symbolic link
  has not been tested.
