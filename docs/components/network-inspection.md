# Network inspection

Network inspection hides how Windows reports its network configuration. The [proposal](../technical-proposal.md#131-network-sources-and-their-translation) states which value of the report
becomes which element of a snapshot.

## Windows calls

A reading needs three calls. The first does not report the search list configured for an adapter, and the call that does
requires an identifier that the second supplies:

| Call                         | Supplies                                                                                            |
|------------------------------|-----------------------------------------------------------------------------------------------------|
| `GetAdaptersAddresses`       | The adapters, with their status, names, descriptions, primary suffixes, suffix lists, and addresses |
| `ConvertInterfaceLuidToGuid` | The identifier that the next call requires, from the one that the first call reports                |
| `GetInterfaceDnsSettings`    | The search list of one adapter                                                                      |

## Reasons

- **Reading and translation are separate.** The reader must only copy what Windows reports into plain data, and judge
  nothing. The translation needs only that data, so a test can construct a report by hand and check every rule of the
  translation without calling Windows. The rule that drops an inactive adapter belongs to the translation for this
  reason.
- **Only the reader bypasses the memory-safety checks.** The translation holds all the logic, and it stays within the
  checks.

## Rules that nothing enforces

- **The name of an inspection step is permanent.** A failed inspection stores Rollcall's own name for the call that
  failed, such as `get_adapters_addresses`. The name must be one that Detection accepts for an inspection step. Once a
  release has stored a name, it must never be changed or used for a different call.
- **A change to the translation leaves no mark in the record.** The matching rules have a version and the translation
  has none. After a change, the store cannot show which snapshots were translated before it and which after.
