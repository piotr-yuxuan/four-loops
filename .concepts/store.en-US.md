+++
concept = "Store"
tier = "kernel"
alloy = ["Store", "State", "Lock", "root"]
digest = "sha256:c431549dccb01bcf6f7ebe1bda3faf74fa7e240555572c0df588b4832dfe0395"
+++

# Store

The project's `.concepts/` folders, whose files only four-loops writes: its lock records the digest of each file and the state, open or frozen, that decides which changes are accepted, so that a change made otherwise is found and undone.

The specification says that there is one root store, at the top, and that a domain's store
lies below it, never below itself (`OneRoot`), so that the root lies above every other store
(`RootAboveEveryStore`); and that once there is a specification, the lock records a ruling
that authorizes it (`Authorized`). The root store holds the lock, the settings and the
records.

Its parts are the lock, `concepts.lock`; the state, open while concepts are worked on and
frozen while plans are built; the settings, `four-loops.toml`; and the domain stores below the
root. `init`, `write`, `adopt`, `restore`, `open`, `freeze` and `migrate` change it; `check`
and `diff` read it. The kernel leaves to prose what changes over time: opening and freezing,
and the digests that find a change made outside four-loops. More in
[the store's reference](../docs/reference/store.md) and
[integrity](../docs/explanation/integrity.md).
