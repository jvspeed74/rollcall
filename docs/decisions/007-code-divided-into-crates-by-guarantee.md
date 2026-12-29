---
status: accepted
date: 2026-12-18
decision-makers: Jalen Vaughn
consulted: not recorded
---

# Divide the code into crates by the guarantee that each boundary enforces

## Context and Problem Statement

The [proposal](../technical-proposal.md#121-components) divides Rollcall into components, which are divisions of responsibility. It does not divide the code. Cargo
can forbid one crate to depend on another. Nothing forbids one module of a crate to use what another module of that
crate offers it.

Into which crates is the code divided?

This decision covers why a crate exists and where a type is placed. The crates that realize each component are listed in
the [system diagram](../system-diagram.md#crates-and-components).

## Considered Options

* One crate for every pure rule, beside crates for the store, the network, and the program
* One crate for each component
* A crate wherever a guarantee needs an enforced boundary

## Decision Outcome

Chosen option: "A crate wherever a guarantee needs an enforced boundary". A crate does not show that a component exists,
and a component does not need a crate of its own.

One crate for every pure rule is rejected, because a declaration inside it could refer to an observation. One crate for
each component is rejected, because it would add boundaries that guarantee nothing, such as one between Orchestration
and the Command interface, and would leave out the one that protects declarations.

| Guarantee                                                             | Boundary                                                                                       | Enforced by                                                                                                                         |
|-----------------------------------------------------------------------|------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------|
| Pure rules cannot reach the store, the network reader, or the program | The seven crates of pure rules do not depend on the three crates that perform input and output | The architecture test                                                                                                               |
| Pure rules do not read the clock or the environment                   | The same seven crates                                                                          | In part: the `clippy.toml` of each bans the usual functions and `std::fs::File`. Review covers every other form of input and output |
| Code that bypasses the memory-safety checks stays in one place        | `rollcall-inspection`, on which only the program depends                                       | The workspace lint that forbids `unsafe` code, and the architecture test                                                            |
| The database engine stays in one place                                | `rollcall-persistence`, on which only the program depends                                      | The architecture test, and review of the dependency on `rusqlite`                                                                   |
| A declaration cannot refer to an observation or a verdict             | `rollcall-declarations` does not depend on `rollcall-detection`                                | The architecture test                                                                                                               |

The architecture test is `workspace_dependency_graph_matches_spec` in `crates/rollcall/tests/architecture.rs`. It lists
every normal dependency that is allowed between the crates of the workspace. It does not examine development
dependencies or dependencies on other crates. Review must therefore check that, among the crates of pure rules, only
`rollcall-core` has a normal dependency on `jiff` and only `rollcall-config` on `toml`.

The boundaries of `rollcall-config`, `rollcall-backup`, and `rollcall-report` enforce none of these guarantees. Each of
the three can be merged with another crate of pure rules if its separation has a cost.

These placements are rejected:

| Placement                                                     | Reason                                                                                                            |
|---------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------|
| The snapshot types in `rollcall-inspection`, which fills them | Every crate that reads a snapshot would depend on the crate that holds `unsafe` code                              |
| Declarations in `rollcall-attendance`                         | That crate depends on `rollcall-detection`, so a declaration could name an observation                            |
| The results of operations in the program                      | They apply the rules of attendance and detection, which the program must not hold                                 |
| Raw detection settings in the configuration, checked later    | Validation would be split in two, and its two lists of violations would have to be merged to report them together |
| The `Clock` and `NetworkSource` traits outside the program    | No other crate uses them                                                                                          |

### Consequences

* Good, because a forbidden dependency between crates of the workspace fails a test.
* Bad, because the rest relies on review: a call that writes a file passes every check in a crate of pure rules.
* Bad, because `rollcall-persistence` depends on `rollcall-config`, and so on `toml`, only for `StoreDirectory` and
  `BackupDirectory`.
* Bad, because the seven lists of banned functions are separate files and can drift apart.
* Bad, because the values office and remote are written twice, as are the two values of `BackupArtifact` and
  `BackupReport`.

### Confirmation

The architecture test and the lints run in the pre-commit hook and in continuous integration.

Revisit this decision if:

* the dependency of the store on `toml` has a cost: a crate for Path resolution, below `rollcall-config`, removes it;
* the lists of banned functions differ where they should agree: a test can compare them;
* `rollcall-report` changes whenever another crate does: each result can move to the crate whose rules it applies.
