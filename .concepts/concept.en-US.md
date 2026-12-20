+++
concept = "Concept"
tier = "kernel"
alloy = ["Concept", "Tier", "Name", "Word", "formalized"]
digest = "sha256:8ba1b0a6c4f95962b34085eb4f89bcdd65907538776eb70b4edcef87a047800a"
+++

# Concept

A meaning that one of the project's words stands for, stated for people in its entry: its tier, the words that it rejects, and, once formalized, the declarations of the specification that it translates.

The specification says that a name is defined once on any path of stores: a domain cannot
define again a concept of a store above it, while sibling domains may each define one name
(`OneNamePerPath`), so that no two concepts of one store share a name (`OneNamePerStore`).
`check` holds the first half, not yet the second: the difference
`2026-12-16-one-name-per-store` records it. A concept is formalized once its entry translates
declarations; until then it is provisional.

Its parts are the entry, `<concept>.<locale>.md`; the tier, kernel, part, derived or context;
and the words that it rejects, under `avoid`. The kernel keeps only the words rejected
outright: a word with a sense, which only advises, and a word's `use`, `allow` and `roles` are
left to prose. `write` and `adopt` stamp an entry with the digest of the fragment that it
translates; `wordnet` helps find the words to reject. More in
[the store's reference](../docs/reference/store.md) and
[concepts first](../docs/explanation/concepts-first.md).
