# Invocation shell

The invocation shell (`crates/rollcall`) is the user-facing CLI executable. It gathers host context, parses arguments, orchestrates I/O and persistence, delegates domain logic to the other crates, and formats terminal output and exit codes.

---

## Execution Lifecycle

`main` captures four host facts into a `HostEnvironment`—the current working directory, user profile directory, executable directory, and whether `TZ` is set—and passes them to `run` alongside the real clock and network reader. `run` returns an `Outcome`, which `present` turns into stdout/stderr and a process exit code.

Every invocation executes five sequential stages inside `run`:

1. **CLI parsing (`Cli`):** Parses flags and subcommands. Usage errors, `--help`, and `--version` end the invocation here; `--help` and `--version` count as successful results.
2. **Timezone guard:** Aborts immediately if the `TZ` environment variable is set—even if empty—per [ADR 002](../decisions/002-jiff-chosen-for-time.md).
3. **Configuration loading:** Reads `rollcall.toml` and passes its raw text to Configuration rules for validation and directory resolution.
4. **Request validation (`Command::into_request`):** Validates operation-specific arguments (such as date ranges) and produces an `OperationRequest`.
5. **Operation execution (`ops`):** Dispatches the request to the appropriate handler module:
   * `ops::evidence` — `sample` and `diagnose`
   * `ops::reports` — quarter summaries and daily history
   * `ops::declarations` — manual overrides and holidays
   * `ops::protection` — database backups

> **Fail-Fast Guarantee:** Stages 1–4 never touch the system clock, network, or database. Invalid CLI arguments or broken configurations always fail cleanly without side effects.

---

## End-to-End Flow: `sample`

The `sample` command illustrates how side effects are ordered:

1. `HostReading::take` reads the clock and then queries Windows network adapters. The shell builds a `NewObservation` from the two (which immediately runs `classify`).
2. The shell opens the SQLite `Store` *after* the network inspection finishes so database locks are never held while waiting on Windows APIs.
3. `evidence::sample` appends the observation and returns the updated daily attendance counts.

If the Windows network inspection fails, the failure itself is recorded as evidence: the shell persists the failed observation first so it can include the newly assigned observation sequence number in the resulting `SampleInspectionFailed` error.

### One reading, shared with `diagnose`

`diagnose` is `sample` without its last effect, so both start from `HostReading::take`. Two rules live there because nothing else holds them:

* **Clock before network:** An inspection needs nothing from the captured instant, so the compiler accepts the two reads in either order. Keeping them in one function means that no operation repeats the order.
* **A failed inspection is a value:** Only a clock failure is an error of the reading. `diagnose` ends on a failed inspection and `sample` must continue past it, so each operation decides for itself.

`diagnose` takes the clock, the network source, and the detection profile. It is never given a store or a store directory, so it cannot open one.

---

## Testability & Dependency Injection

* **Clock & network traits:** The shell abstracts system time and network queries behind `Clock` and `NetworkSource` (implemented in production by `SystemClock` and `SystemNetwork`). Tests inject `FixedClock` and `FakeNetwork` to supply deterministic readings and assert which reads were made and in what order—proving operations never read the clock or network unnecessarily.
* **One read per source:** Reading a source consumes it, so the compiler rejects an operation that captures a second instant or inspects twice. The sources are therefore generic parameters, not trait objects.
* **Real store in tests:** Both traits live in `crates/rollcall` because no other crate calls them. Persistence is not abstracted behind a trait; integration tests run against a real SQLite `Store` in a temporary directory.

---

## Error Handling & Panics

* **Structured error propagation:** `InvocationError` wraps every recoverable failure mode alongside the underlying error values from the other crates, allowing tests to assert exact error variants rather than parsing output strings.
* **Input errors:** `InputError` is defined in the shell. It wraps the errors that Core and Declarations return for a malformed date, an invalid quarter, an inverted range, or inverted override bounds.
* **Exhaustive presentation matching:** `present` exhaustively matches every variant of `InvocationError` and all inner crate errors. None of the workspace error enums are marked `#[non_exhaustive]`, ensuring the compiler forces a presentation decision whenever a new error variant is introduced.
* **Uncaught panics:** Internal Rollcall bugs trigger panics that are intentionally left uncaught so the process terminates immediately rather than disguising a bug as a normal operational error.

---

## Configuration Discovery

* **Default lookup path:** When `--config` is omitted, the shell loads `rollcall.toml` from the directory containing the running executable. When launched via a Windows hard link, this resolves to the hard link's directory (verified on 2026-12-11 on Windows 11 Home `10.0.26300` with `rustc 1.100.0`; symbolic links have not been tested).
* **No environment override:** Rollcall intentionally ignores environment variables for config file paths so interactive terminal sessions and scheduled tasks cannot silently load different configurations.

---

## Non-Windows Platforms

The entire workspace compiles on non-Windows operating systems to support cross-platform development and testing of the pure crates. Tests that open a `Store` pass only on Windows, because `paths` accepts only Windows paths. On non-Windows targets, the compiled CLI binary prints a message stating that Rollcall runs only on Windows and exits with a failure code (this fallback message is not verified by CI, which builds exclusively for Windows).