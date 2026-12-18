# Network inspection

Network inspection (`crates/rollcall-inspection`) queries Windows for active network adapters and translates the results into a `Snapshot` for Detection. Its sole public entry point is `inspect`.

---

## Inspection Pipeline

```mermaid
flowchart LR
    windows["Windows APIs"] -->|" adapters, addresses, DNS search lists "| reader["reader"]
    reader -->|" RawReport "| translate["translate"]
    translate -->|" Snapshot "| detection["Detection"]
```

1. **`reader` (OS boundary):** Calls three Windows APIs and copies the raw results into a `RawReport`:
   * `GetAdaptersAddresses` — enumerates adapters along with their names, primary suffixes, and IP addresses.
   * `ConvertInterfaceLuidToGuid` — resolves each adapter's LUID into the GUID required for DNS queries.
   * `GetInterfaceDnsSettings` — retrieves each adapter's DNS search list.
2. **`translate` (Normalization):** Converts the `RawReport` into a `Snapshot`. It filters out inactive (non-up) adapters, splits DNS search lists into individual suffixes, and tags each suffix as `primary` or `search`. All remaining values—including empty or duplicate entries—are preserved verbatim for Detection to evaluate. (See [network sources and translation](../technical-proposal.md#131-network-sources-and-their-translation) for exact field mappings.)

If any Windows API call fails, `reader` returns a `ReadError` identifying the failed call, and `inspect` returns an `InspectionFailure`. Partial readings are never converted into a `Snapshot`.

---

## Separation of Reading and Translation

Keeping `reader` and `translate` decoupled makes OS-dependent logic testable without live network state:

* **Deterministic unit tests:** Because `RawReport` is plain data, tests construct reports by hand to verify translation rules without invoking Windows APIs.
* **Cross-platform builds:** `reader` compiles exclusively on Windows. `raw` and `translate` compile on Windows and in non-Windows test builds, but are excluded from standard non-Windows builds so unused code does not trigger lint failures.

---

## Unsafe Code & Lint Policy

Interfacing with Windows APIs requires `unsafe` code, which is strictly isolated to `reader`. Every other workspace crate inherits a workspace-level lint forbidding `unsafe`.

Because Cargo does not permit a crate to inherit workspace lints while overriding specific rules, `crates/rollcall-inspection/Cargo.toml` maintains its own lint table. Any new lint added to the workspace must also be mirrored here.

---

## Storage Compatibility Constraints

* **Failed API names:** When an inspection fails, the name of the failed Windows call is persisted in the observation record. Never rename or repurpose an existing call identifier once released. Every name must be accepted by `InspectionStep` in Detection.
* **Unversioned translation:** `translate` carries no schema or rule version number. Changing how raw Windows data is translated alters future snapshots without any marker in the database distinguishing old behavior from new.