+++
concept = "Rule"
tier = "kernel"
alloy = ["Rule", "breaks"]
digest = "sha256:612a672cc2cef562aaaff7a4d71571196532a19b72d6ca1268cbcac4206c46af"
+++

# Rule

A rule that the code's names follow, which the hook applies to each edit and the sweep to the whole tree: no retired name, no word that a concept rejects outright in its own files, no type without a home, and, in the sweep, no type name defined twice.

The specification says which types break each rule (`breaks`): a type that no home of its
file's stores names is homeless; two types of one name are defined twice when their files'
stores lie on one path, or when a home of a store above both names them; a type is retired when
its name holds every word of a retired name, and rejected when its name holds a word that a
concept claiming its file rejects outright.

The kernel judges types alone, takes homes as required, and asks of a retired name only its
words, where the hook and the sweep judge every item, read `[rust] homes`, and ask for
consecutive words, singular or plural; a rejected word's sense, `allow` and `roles` are left to
prose, and so are the sweep's two rules on `code.toml`, a home or an operation that names no
code. `hook claude` applies the rules to each edit, refusing or advising, and `sweep` to the
tree. More in [the hook's reference](../docs/reference/hook.md) and
[words and names](../docs/explanation/words-and-names.md).
