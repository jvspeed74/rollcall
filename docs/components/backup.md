# Backup rules

Backup rules (`crates/rollcall-backup`) holds the pure rules for numbering and naming backup artifacts: `BackupSequenceNumber`, `BackupSequenceNumber::next_after`, and `artifact_file_name`. It is pure: it accepts values, returns values, and never touches the system clock, network, or disk. It depends only on Core.

---

## What Stays in Persistence

The backup procedure—reserving the number durably, creating the destination exclusively, copying the store, and verifying the copy—is in persistence, because it can damage files and the store. This crate holds only the rules that need no I/O, so they are testable without a store or a destination directory.

The proposal owns the behavior of these rules: backup sequence numbers in [backup guarantees](../technical-proposal.md#94-backup-guarantees), and the naming of backup artifacts in the [time model](../technical-proposal.md#8-time-model).

---

## Enforcing I/O Purity

`crates/rollcall-backup/clippy.toml` forbids calling functions that read the system clock, environment variables, or filesystem.
