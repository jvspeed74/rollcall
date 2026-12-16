---
status: accepted
date: 2026-12-11
decision-makers: Jalen Vaughn
consulted: not recorded
---

# Distribute Rollcall as one flat zip per target

## Context and Problem Statement

Rollcall looks for `rollcall.toml` beside its executable when the caller names no configuration document
([§11.1](../technical-proposal.md#111-contents)). The way it is installed therefore decides where its configuration
lives and whether an upgrade can destroy it. Installation must need no elevated privileges
([§3.1](../technical-proposal.md#31-goals)).

In what form is Rollcall distributed? This decision covers the archive's layout and the installation steps. It does not
cover checksums or signing.

## Considered Options

* One zip per target triple, with every file at its root
* `cargo install`
* An installer, or a winget package

## Decision Outcome

Chosen option: "One zip per target triple, with every file at its root", because the user picks the folder, no elevation
is needed, and an upgrade can replace the program without touching the configuration.

`cargo install` is rejected: the default configuration would have to sit in `~\.cargo\bin`. An installer and winget are
not ruled out; they are left to a later decision.

The choice fixes the following:

* The zip holds `rollcall.exe`, `rollcall.example.toml`, `README.txt`, and the license files, with no top-level folder.
* The zip never holds a `rollcall.toml`, so extracting it cannot overwrite the user's configuration.
* The user extracts it into a per-user folder, such as `%LOCALAPPDATA%\Programs\rollcall`.
* The user upgrades by extracting over that folder, never by deleting it first.
* The store directory lies outside that folder.

### Consequences

* Good, because installing and upgrading are the same step.
* Bad, because a user who deletes the folder before upgrading loses the configuration.
* Bad, because a file that a later release drops stays in the folder after an upgrade.
