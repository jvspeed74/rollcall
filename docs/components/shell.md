# Invocation shell

`crates/rollcall` turns a command line into one operation and its result. The proposal states the [order of
work](../technical-proposal.md#102-order-of-work) and the [operations](../technical-proposal.md#5-operations). This
document states the reasons behind the shell's structure. `src/cli.rs` is the command grammar.

## First checks

Before it captures the instant, the shell works in this order:

1. read the working, profile, and executable directories, and whether `TZ` is set;
2. parse the command line, where a usage error, `--help`, and `--version` end the invocation;
3. refuse to continue when `TZ` is set, even to an empty value ([ADR 002](../decisions/002-jiff-chosen-for-time.md));
4. find and read the configuration document;
5. have the decision core validate it and resolve its directories;
6. validate the operation's own inputs.

Host facts are read once, in `main`, and passed on as values, so a test describes a host by constructing one.

## Replaceable sources

Only the clock and the network are traits.

- **Why traits, not values:** most operations must not read them, and those that do must read them in order. A value
  would already have been read.
- **Why the shell owns them:** network inspection cannot depend on the shell, and the core never calls either one.
- **Why nothing else is a trait:** the store is tested as a real store in a temporary directory.

## Command line

- Every date is `YYYY-MM-DD`.
- `--config` may come before or after the command.
- A correction reason may begin with a hyphen.
- `--help` and `--version` are successful results, not usage errors.

No environment variable names the configuration document, because a scheduled session and a terminal can have different
environments.

## Failures

- **A failed sample names its observation.** The failure cannot be constructed without the number of the stored
  observation, so [an inspection failure is stored before it is
  reported](../technical-proposal.md#65-inspection-failure). An inspection failure never converts into an invocation
  failure by itself.
- **Every new failure must be presented.** The shell matches error types exhaustively. For that reason no error type in
  the workspace is `#[non_exhaustive]`, and none is erased before it reaches the shell.
- **A defect is not a failure.** Nothing catches a panic, and no error variant means "internal error".
- **The typed result is available before presentation,** so tests assert on values instead of text.

## The executable's location

The default configuration document is looked up beside the running executable. Started through a hard link, Rollcall
looks beside the link, not beside the original file (measured on 2026-12-11 on Windows 11 Home 10.0.26300 with rustc
1.100.0). Behavior through a symbolic link is unknown.

## Other operating systems

Every crate compiles elsewhere, so the rest of the system can be developed there. The program itself only reports that
the platform is unsupported and fails. No CI job compiles that path.
