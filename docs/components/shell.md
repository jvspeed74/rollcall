# Invocation shell

The invocation shell is the program you run. It reads the command line, collects what the requested operation needs,
runs the operation, and presents the result. The rules for attendance and detection live in the decision core, and the
shell calls them. The shell's code is in `crates/rollcall`.

## How an invocation runs

`main` starts by reading four facts about the host into a `HostEnvironment`: the working directory, the user's profile
directory, the directory of the executable, and whether the `TZ` variable is set. It passes them to `run`, together with
the real clock and the real network reader. `run` returns an `Outcome`, and `present` turns that into output and an exit
code.

Every invocation goes through the same steps inside `run`:

1. `Cli` parses the command line. A usage error ends the invocation here, and so do `--help` and `--version`, which
   count as successful results.
2. The shell stops if `TZ` is set, even to an empty value. [ADR 002](../decisions/002-jiff-chosen-for-time.md) explains
   why.
3. The shell reads the configuration document and passes its text to the decision core, which validates every setting
   and resolves the directories.
4. `Command::into_request` validates the operation's own inputs, such as its dates, and returns an `OperationRequest`.
5. A function in `ops` performs the operation.

The first four steps do not read the clock or the network, and they do not open the store. An invalid command or
configuration therefore fails without leaving anything behind.

`ops` has one module for each group of operations: `evidence` for sample and diagnose, `reports` for the quarter summary
and the daily history, `calendar` for corrections and holidays, and `protection` for backup.

## What a sample does

A sample uses all four components, so it shows how they fit together.

`evidence::observe` reads the clock, inspects the network, and builds a `NewObservation`, which classifies the
inspection. The shell then opens the store, and `evidence::sample` appends the observation and reports the day's counts.
The store opens after the inspection so that a sample never holds it open while it waits for Windows.

When the inspection fails, the failure is still evidence. The shell stores it as an observation and then reports
`SampleInspectionFailed`. That error requires the number of the stored observation, so the code cannot report the
failure before storing it.

## The clock and the network

The shell reads the clock through the `Clock` trait and the network through the `NetworkSource` trait. `SystemClock` and
`SystemNetwork` are the real versions. The test harness replaces them with `FixedClock` and `FakeNetwork`, which return
prepared readings and count how often they are called. The tests use those counts to prove that an operation did not
read something it does not need.

Both traits belong to the shell because it is the only crate that calls them. The store has no trait, because the tests
use a real store in a temporary directory.

## Failures

`InvocationError` holds every way an invocation can fail. It keeps the original error from the decision core or from
persistence, so a test can check exactly what went wrong without reading the output text.

`present` matches every variant by name, including the variants of the errors that come from the other crates. When you
add a variant, the build fails until you decide how to present it. Marking an error type in another crate
`#[non_exhaustive]` would turn that check off, so none of them is.

A bug in Rollcall causes a panic, and the shell does not catch it. The panic ends the process instead of appearing as an
ordinary failure.

## Finding the configuration document

Without `--config`, the shell reads `rollcall.toml` from the directory of the running executable. If you start Rollcall
through a hard link, that is the directory of the link (measured on 2026-12-11 on Windows 11 Home 10.0.26300 with rustc
1.100.0). Symbolic links have not been tested.

No environment variable sets the path. A scheduled task and a terminal can have different environments, and the same
command would then read different configurations.

## Other operating systems

The workspace compiles on other operating systems, so you can work on the rest of the code there. The program itself
prints that it runs only on Windows and exits with a failure. CI builds only for Windows, so nothing checks that
message.
