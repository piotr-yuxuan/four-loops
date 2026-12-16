+++
concept = "Difference"
tier = "kernel"
alloy = ["Difference", "Class", "Disposition"]
digest = "sha256:51f85fbdff3474c60dd931338fb0309a151686f7a745b57889ce631ed6a1b119"
+++

# Difference

A record of a known difference between the code and the specification, kept rather than fixed silently on either side, whose class says whether the code is to follow or the concept itself is wrong.

The specification says that a defect of the definition cites a ruling or an open question, and
that only an intended gap is permanent (`Defects`). A difference may also name declarations of
the specification rather than concepts, which the kernel leaves out; the disposition that the
records write `accepted`, which needs a date, is `AcceptedUntil`.

Its class is a code defect, a definition defect, an aspiration or an intended gap, and its
disposition says how long it may stay. `difference new` records one, `difference close`
closes it, and `ack`, the owner's, acknowledges one recorded while the store was frozen. More
in [record a difference](../docs/how-to/record-a-difference.md).
