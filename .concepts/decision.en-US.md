+++
concept = "Decision"
tier = "kernel"
alloy = ["Decision", "Ruling", "OpenQuestion", "Accepted", "Superseded", "Settled", "Withdrawn", "Pending", "authorizing", "retiredNames"]
digest = "sha256:2ea89b31375ff8c477519d13e6872dfea268e9b20f2fa52535b97488af3e67a2"
+++

# Decision

A record of what was decided, a ruling, or of what is still to decide, an open question: only an accepted ruling that is not pending authorizes a change to the specification, and a ruling may retire names for good.

The specification says that a decision has one status, open being none of the others, and that
a superseded ruling names what superseded it (`OneStatus`). Only an accepted ruling that is not
pending authorizes (`authorizing`), while every accepted ruling retires its names, pending or
not (`retiredNames`).

Its kinds are the ruling and the open question; its `retires` names the names that it retires,
with their replacements, which the kernel leaves out. `decision new` records one,
`decision settle` settles a question, and `ack`, the owner's, acknowledges one recorded while
the store was frozen. More in [the store's reference](../docs/reference/store.md) and
[retire a name](../docs/how-to/retire-a-name.md).
