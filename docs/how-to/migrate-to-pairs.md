# Migrate a store to pairs

This guide moves a concept store written before pairs, a root module under `.concepts/spec/`
and English entries under `.concepts/en/`, to the layout of pairs: each concept's Alloy,
`<concept>.als`, beside its entry, `<concept>.<locale>.md`. Until it moves, every command but
`four-loops migrate` refuses the store, and the hook lets edits of code through unchecked.

You need the JDK and the Alloy jar that `check` needs: the migration has Alloy describe the
specification before and after.

## Choose the locale

The locale names the language of the entries, as BCP 47 writes it: `en-GB` for British
English, `en-US` for American English. Every entry's name carries it, even when all of them
are English: it marks the prose as a translation in one locale, and the Alloy as the source of
truth.

## Migrate

Commit the store first, and make sure that its files are those that the lock records: the
migration moves recorded text only, and refuses a store that differs from its lock.

```console
$ four-loops migrate --locale en-GB
wrote edge.als
wrote kind.als
...
wrote edge.en-GB.md, restamped
...
wrote four-loops.toml: `locale = "en-GB"`, and no `[spec] root`
wrote README.md, as `init` writes it now
recorded the lock, version 2, and removed spec/ and en/: review the change with git and commit it
advice: edge.en-GB.md does not name EdgeEnds, of edge.als: cite each where the entry restates it
```

The migration works in either state, and keeps it: it changes no meaning, which it verifies.
It:

- cuts the root module into paragraphs, each with the comments and blank lines above it, and
  writes each beside the entry that names it: a signature or a function in the file of the
  entry that translates it; an enumeration atom with its parent; a `check` or a `run` of an
  assertion or a predicate with it; any other paragraph with the nearest above it that it
  references, else with the nearest above it;
- puts the module's library opens, such as `open util/ordering[Step] as order`, at the head of
  the file of its first paragraph, and drops its `module` line;
- rewrites the short annotations, `--@ decision:` and `--@ aux`, in four-loops' namespace,
  leaving prose alone;
- moves each entry from `en/<stem>.md` to `<stem>.<locale>.md`, and restamps those that were in
  step; one that was out of step stays so, one never approved stays unapproved;
- removes `root` from the settings and adds `locale`; replaces the README that `init` wrote,
  and keeps one written by hand.

Before it writes anything, it has Alloy describe the new files, assembled as `check` assembles
them, and compares each signature, function, fact, assertion and command, by its text and its
annotations, with the module's. If any reads otherwise, it stops and changes nothing.

It refuses a store of several modules, or a root module that takes parameters: merge them into
one module first, with the version of four-loops that wrote the store.

## Review and commit

```console
$ git status --short .concepts
$ four-loops check
...
passed: the store is open
$ git add -A .concepts && git commit -m "Move the concepts to pairs"
```

`check` gives the same verdicts as before. `four-loops diff` cannot compare across the
migration, since the revision before it has the old layout: the migration's own verification
stands in for it.

The split follows the entries' names, not their meaning. Where a paragraph would read better
in another concept's file, move it by hand afterwards and adopt the change with a ruling, on an
open store: where a declaration sits does not change any entry's digest, so no entry goes out
of step. Then follow the advice: cite in each entry, by name, the facts and assertions of its
file that it restates.
