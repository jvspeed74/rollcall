# Testing

The policy for what Rollcall tests and how. Tests that do not exist yet are listed in [`test-plan.md`](test-plan.md).

## What earns a test

A test is worth keeping when the compiler, the types, and the lints do not already prevent the defect, the program can
actually receive the input that triggers it, and the defect would do one of these:

- change what the user sees;
- write wrong data to the append-only records, or fail to write a record;
- destroy a file that Rollcall did not create, or change the host's settings.

When two tests catch the same defect, keep the cheaper one. Rollcall has one developer and one user, so a check that
only coordinates many authors is left to review. The exception is `crates/rollcall/tests/architecture.rs`, which fixes
the workspace members and the dependencies between them, and costs 0.04 s per run.

## What is never faked

- **SQLite and the file system.** Store tests use a real store in their own temporary directory.
- **Only the clock and the network have doubles,** in the invocation harness. They write each read to one journal, which
  is how a test proves that an operation did not read them, or read them in order. Separate counts would not show the
  order. A store that was not opened is proved by its directory not existing.

## Rules

- **Test the code that ships.** A seam for tests is crate-private and on the production path, where production passes
  its normal argument. Nothing is compiled differently for tests except test helpers.
- **Do not widen visibility for a test.** A test lives in the module whose items it needs.
- **Shared builders use the public constructors,** so a test cannot hold a value that production cannot build. They
  belong behind a `test-util` feature of the crate that defines the type, which only dev-dependencies enable. A separate
  support crate does not work: that crate's own unit tests would receive values of a second compilation of it, whose
  types do not match (error E0308).
- **A property needs an independent oracle.** It must not call the function under test to decide the expected result.
  When the inputs can all be listed, list them instead.
- **A property's case count is a multiple of the proptest default,** so `PROPTEST_CASES` scales the whole suite.
  Regression files are committed.
- **Never change the test process's own environment.** Set a variable on a child process instead.
- **Close the store before its temporary directory is dropped.** Windows cannot delete an open file, so a leaked handle
  then fails the test.
- **Gate a test that calls Windows code with `#[cfg(windows)]`.** Its body does not compile elsewhere. A test that
  resolves a real directory, such as a temporary one, compiles everywhere but passes only on Windows, so it is ignored
  elsewhere: `#[cfg_attr(not(windows), ignore = "…")]`. A test that resolves only literal Windows paths runs everywhere.

## Continuous integration

Every job runs on Windows: Rollcall ships only for Windows 11, so a test that passes elsewhere proves nothing about the
shipped program. x64 on Windows 11 runs under emulation, and native x64 runs on Windows Server 2025. No job runs native
x64 on Windows 11. No job checks the program that other platforms build, which only prints that Rollcall runs on Windows
and then fails.

The runner is `cargo test`, the same command as the pre-commit hook, so a green job means the same as a green local run.
Required jobs have no path filter on pull requests, because a skipped required check blocks the pull request.

## Checks run by hand

| When                                        | Check                                                                                      |
|---------------------------------------------|--------------------------------------------------------------------------------------------|
| The network reader works                    | Run it on the developer's own computer, native x64. Compare adapter names, primary suffixes, and search lists with `Get-NetAdapter` and `Get-DnsClient`, then repeat with `rollcall diagnose` |
| A module that decides or encodes is finished | `cargo mutants --file <module>` once, for classification, matching rules, attendance, time, backup numbering, and the codec. Each missed mutant becomes a test, or the pull request records it as equivalent |
| Every operation works                       | `cargo llvm-cov` once, to find error variants that no test reaches. There is no percentage target |
| Before a release, on Windows                | `cargo test --workspace --locked -- --list --ignored` lists nothing, and `cargo clippy --workspace --tests -- -W clippy::todo` reports nothing |

Not testable here: survival of a power loss, office and VPN networks, and scheduled sessions.
