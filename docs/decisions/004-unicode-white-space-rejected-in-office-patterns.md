---
status: accepted
date: 2026-12-16
decision-makers: Jalen Vaughn
consulted: an advisor model (the rejected-character lists)
---

# Reject Unicode `White_Space` in office patterns and no other character class

## Context and Problem Statement

An [office pattern](../technical-proposal.md) is text the user writes in the configuration. A pattern that contains a
character the user cannot see matches no DNS suffix, and nothing reports it: every office day is recorded as a remote
day. A text copied from a web page or a document can carry such a character. A rule that rejects "whitespace" must say
which characters count, and the matching rules treat every character other than the ASCII letters as equal only to
itself, so non-ASCII labels such as `ß.example` are valid.

Which characters, beyond the four structural defects (`*` misplaced, trailing dot, empty label, empty text), may the
pattern check reject?

The decision covers the characters that the pattern check rejects, and how a DNS suffix that contains such a character
matches. It does not cover how patterns or DNS suffixes are
shown on a terminal, or whether a persisted pattern may begin with U+0000.

## Considered Options

* ASCII whitespace: U+0009–U+000D and U+0020
* Unicode `White_Space`: 25 code points
* Unicode `White_Space`, plus every control character (`Cc`, 65 code points; 6 of them are also `White_Space`)
* Unicode `White_Space`, plus `Cc`, plus an explicit list of invisible characters, or the Unicode
  `Default_Ignorable_Code_Point` property without U+200C and U+200D
* A whitelist of ASCII letters, digits, and `-`

Counts were measured on 2026-12-16 with `char::is_whitespace` and `char::is_control` over every code point, using rustc
1.100.0: 25 and 65, with 6 in both.

| Option                                      | Rejects a pasted U+00A0 or U+3000 | Rejects U+200B, U+FEFF, or a bidirectional control | Keeps `ß.example` valid | Needs a table or list      |
|---------------------------------------------|-----------------------------------|----------------------------------------------------|-------------------------|----------------------------|
| ASCII whitespace                            | No                                | No                                                 | Yes                     | No                         |
| Unicode `White_Space`                       | Yes                               | No                                                 | Yes                     | No (`char::is_whitespace`) |
| `White_Space` plus `Cc`                     | Yes                               | No                                                 | Yes                     | No (`char::is_control`)    |
| `White_Space` plus `Cc` plus invisible list | Yes                               | Yes                                                | Yes                     | Yes                        |
| Whitelist                                   | Yes                               | Yes                                                | **No**                  | No                         |

U+200B, U+FEFF, and U+202E are not `White_Space` (measured with `char::is_whitespace`).

## Decision Outcome

Chosen option: "Unicode `White_Space`". It rejects the characters that render as spaces (U+00A0, U+2003, U+3000), it is
the standard library's own definition, and it adds no table, list, or defect variant. The larger options each add a
maintained list of code points to a command-line tool whose patterns come from the person running it. The whitelist is
rejected because it contradicts the rule that non-ASCII labels are valid.

A DNS suffix that contains a `White_Space` character is malformed and matches no pattern, because a label of a domain
name contains no such character.

A matching failure from an invisible character that this rule accepts is a fail-closed failure: the pattern matches only
a suffix that contains the same character, so the day is recorded as remote. It cannot make a network match that the
user did not write.

### Consequences

* Good, because the rule has one definition, `char::is_whitespace`, and no list to keep current.
* Good, because the check needs no dependency.
* Bad, because a pattern containing a zero-width, joiner, or bidirectional character is valid, matches only a suffix
  that contains the same character, and is not reported.
* Bad, because a pattern that contains a control character other than the 6 in `White_Space` is valid. That includes
  U+0000 and U+001B.
* Neutral, because a stricter rule can be added later as a new defect without changing the existing ones.

### Confirmation

* The test `pattern_defect_rejects_invalid_forms` includes U+000B, U+0085, U+00A0, U+2003, U+2028, and U+3000.

Revisit this decision if a user reports a pattern that never matched because of an invisible character, or if patterns
are shown on a terminal without escaping.
