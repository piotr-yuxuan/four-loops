+++
concept = "Baseline"
tier = "kernel"
alloy = ["Baseline", "violations"]
digest = "sha256:7f78288a9a06c98ef5297a6e84b013b886df99ace8651c857a8fa962a7d8dba7"
+++

# Baseline

The violations of the rules that were accepted when four-loops was adopted, by rule and name, a list that only shrinks.

The specification says what the sweep fails on (`violations`): each rule and name that a type
breaks and that the baseline does not accept. That the baseline only shrinks is a change over
time, which the kernel leaves to prose.

`sweep --write-baseline`, the owner's, accepts the violations that remain, on an open store;
`sweep --prune` removes those that no longer occur. More in
[the store's reference](../docs/reference/store.md).
