+++
concept = "Home"
tier = "kernel"
alloy = ["Binding", "Type", "File"]
digest = "sha256:7000f8411de0e4335a03e144d6408d1e9ae05cc8bdd092303f18fcfebcbc8250"
+++

# Home

The binding of a concept to the code in `code.toml`: the types that belong to it, the functions through which other code should act on it, and the files that it claims.

The specification says that a concept has at most one binding (`OneBindingPerConcept`). A type
belongs to a concept by its name alone, and a file is judged by its nearest store and the
stores above it. A binding may also name a declaration of the specification rather than a
concept, and give operations, both of which the kernel leaves out.

`home add` adds a type to a concept's home. In a file that a concept claims, the hook shows an
agent the concept's summary and operations before it adds an item. More in
[the store's reference](../docs/reference/store.md).
