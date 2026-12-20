# Add a domain

This guide gives a domain of a project its own concept store, beside its code, so that its
words mean what the domain means, whatever they mean elsewhere. The root store keeps the few
seminal concepts that every domain uses; the domain's store keeps its own, which only its
files hear of.

You need a project with a root store, open, and a ruling, proposed or accepted, that
the change to the specification follows.

## Choose the folder

A domain is a folder of the project whose code serves its concepts, such as `src/lending`.
Its store is `src/lending/.concepts/`, and covers every file below `src/lending`. Domains may
nest: `src/lending/fines/.concepts/` covers `src/lending/fines`, and reads the concepts of
`src/lending` and of the root too.

A domain uses its own concepts and those of the stores above it. It cannot use a sibling's,
such as `src/catalogue`'s, unless a fact of ties joins the two ([tie domains](tie-domains.md)),
and the root never uses a domain's.

## Write its first concept

A domain's store begins with its first file, written from the project's root, as an agent
writes any file of the store:

```console
$ four-loops write src/lending/.concepts/fine.als --decision L7 < fine.als
adopted src/lending/.concepts/fine.als
$ four-loops write src/lending/.concepts/fine.en-GB.md < fine.en-GB.md
adopted src/lending/.concepts/fine.en-GB.md
```

- The file of Alloy names what the root declares, such as `Loan`, without opening it: the
  domain's assembly holds the root's files.
- The entry is in the root's locale; the root's lock records both, by their paths from the
  project's root.
- From `src/lending`, `.concepts/fine.als` names the same file; a bare `fine.als` names the
  root store's.
- A domain's store holds pairs, files of ties and `code.toml` only: settings, records, the
  baseline and the README stay at the root.

## Bind its code

The domain's `code.toml` holds its concepts' homes, operations and paths, the paths read from
its folder:

```console
$ four-loops home add Fine LateFee
adopted src/lending/.concepts/code.toml
```

Write its `paths` with `four-loops write src/lending/.concepts/code.toml`, such as
`paths = ["fine.rs"]` for `src/lending/fine.rs`. When two sibling domains each have a concept
of one name, `home add` asks which: `--domain src/lending`.

## Check

```console
$ four-loops check
...
alloy: the root: 9 of 9 checks passed in 120 ms, minisat with the jar's natives, Alloy 6.2.0..., Java 21..., cached
...
alloy: src/lending: 14 of 14 checks passed in 310 ms, minisat with the jar's natives, Alloy 6.2.0..., Java 21..., ran
...
passed: the store is open
```

Each store's specification is checked in its own assembly, the domain's with the root's
files; each entry in its own store's. A domain cannot redefine a concept of a store above it,
and `check` says so. `four-loops concepts src/lending/fine.rs` prints the words of an agent working
there: the root's, then the domain's.

## Move a concept into the domain

Only a concept that nothing outside the domain uses can move into it: the root never uses a
domain's concepts, and sibling domains do not see each other. Before moving one, find its uses:
a fact, a field or a function of the root's files, or of another domain's, that names it. A
concept that `src/catalogue` uses as well as `src/lending` stays at the root; or the use moves
into a file of ties above both ([tie domains](tie-domains.md)). Moved anyway, `check` cannot
find it where it is used: `The sig "Loan" cannot be found. (in src/catalogue)`.

To move a concept of the root into a domain, write its pair in the domain's store and remove
it from the root's, citing the ruling, in one call of `adopt` so that the specification never
declares it twice:

```console
$ git mv .concepts/fine.als .concepts/fine.en-GB.md src/lending/.concepts/
$ four-loops adopt --decision L7
```

Where a declaration sits does not change any entry's digest, but each entry is checked in its
own store's assembly: one of the root that translated a fact of the domain now goes out of
step, and is redrafted.
