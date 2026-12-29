# Path resolution

Path resolution hides what a written path means. The [proposal](../technical-proposal.md#112-rules) states in rule 4 which forms are accepted and what each
one resolves against.

## Reasons

- **Rollcall classifies paths itself.** The path functions of the Rust standard library follow the rules of the platform
  for which the program is built. Rollcall applies the rules of Windows on every platform, so every rule can be tested
  on any computer.
- **A path is checked once.** Parsing records whether a path is absolute, relative, or relative to the profile
  directory, together with its checked segments. Joining checked segments to an absolute base cannot fail, so the result
  is not checked again. A store directory that reaches a network share through its base is recognized by the root that
  it inherits from that base.
- **The origin of a path is part of its type.** Where a path was written decides its base: a path from the command line
  resolves against the working directory, and a setting against the directory of the configuration document. The two
  have different types, and each kind of directory accepts only the type and the base that belong to it. A path from the
  command line that is used as a setting therefore does not compile, and neither does the wrong base.
- **Each directory has its own type.** The working, profile, executable, document, store, and backup directories share
  one checked representation, so the rule for an absolute path exists once, and one directory cannot take the place of
  another. The directory of the document is always obtained from the document, so it is always its parent.
- **A directory of the host is checked as itself.** An unusable one is reported by its own name, and not through the
  path that relied on it. The profile directory is the exception: an unusable one counts as unknown, and the path that
  refers to it is reported. A directory that the invocation does not need must not cause a failure.
- **Dot segments are rejected and not resolved.** Windows resolves `.` and `..` in the text of a path, except in a path
  that begins with `\\?\`, which it passes to the file system unchanged. One text could therefore name two directories,
  depending on its prefix. Because Rollcall rejects both segments, no accepted path depends on this behavior.

## Accepted limitation

A name that ends in a dot or a space is accepted, although Windows removes that ending outside paths that begin with
`\\?\`. The names `data.` and `data` can therefore mean one directory. The store or the backup is then placed in the
directory that Windows opens for the text, and nothing is lost.
