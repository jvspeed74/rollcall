# Detection

Detection hides what counts as evidence of the office. The [proposal](../technical-proposal.md#6-detection-model) states the rules. A verdict is fixed when it is
stored, so a mistake in this component cannot be corrected by a later release.

## Reasons

- **An observation reaches its own verdict.** It must be built from an inspection and a detection profile, and classify
  the one with the other as it is built. No caller supplies the verdict, so none can store a verdict that contradicts
  its evidence.
- **A match is recorded by position.** The provenance holds the positions of the adapter, the suffix candidate, and the
  office pattern, and the text is read from the recorded evidence when it is needed. A copy of the text could disagree
  with that evidence.
- **Text from Windows is kept as Windows reports it.** Adapter names and DNS suffixes remain sequences of UTF-16 code
  units. Conversion to UTF-8 would replace every unpaired surrogate with `U+FFFD`, so two different suffixes could
  become equal in a record that is never changed.
- **The pattern list carries its version.** A list records the version of the matching rules under which its patterns
  were checked, and a detection profile takes its version from the list. Patterns therefore cannot be applied under a
  version that never checked them.

## Versions of the matching rules

A version names the rule that it uses in each area: the order of classification, the patterns, the suffix sources, and
the adapter exclusions. A later version that changes one area names the earlier rules for the others and repeats none of
them.

New patterns are checked under the current version. A stored profile is applied under the version recorded with it.

## Rules that nothing enforces

- **A released version is frozen.** Once a release has stored observations under a version, neither its rules nor its
  number may change. A change of behavior requires a new version, and a number is never used again.
- **A version that drops a kind of setting must reject that setting.** If a version ignored adapter exclusions, for
  example, it would record the office as detected on a network that the user had excluded, and the verdict would be
  permanent.
- **The accepted names of inspection steps may only grow.** A stored inspection failure names its step in 1 to 64
  characters, each a lowercase ASCII letter, a digit, `_`, `.`, or `-`. A narrower rule would make stored failures
  invalid. The structure of the store fixes the same rule, so even a wider one requires a new structure version.
