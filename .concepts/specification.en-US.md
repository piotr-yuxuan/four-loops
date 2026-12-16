+++
concept = "Specification"
tier = "kernel"
alloy = ["Declaration", "Fact", "Tie"]
digest = "sha256:2f13d8fb7ef84b07df787a7af98d959e4d0430e1555ef9099e41ca2965384296"
+++

# Specification

The project's meaning stated in Alloy 6, in the `.als` files of its stores, each store checked by Alloy in an assembly with the stores above it and its ties, for contradictions, empty concepts, concepts defined twice and concepts that others fix.

The specification says that a fact names the declarations of its own store and of the stores
above it, never a sibling's, and that only a tie names those of several domains
(`OwnStoresOnly`). A `Fact` stands for a fact or an assertion, in the store whose file holds
it, with the decisions that it cites.

Its parts are the annotations, `--@ four-loops/...`, which cite the decisions that a fact
states, and the ties, the facts of a file of ties, which hold domains together. `check` runs
its formal checks: consistent, not vacuous, distinct, independent and asserted. More in
[the checks](../docs/reference/checks.md) and
[the formal checks](../docs/explanation/formal-checks.md).
