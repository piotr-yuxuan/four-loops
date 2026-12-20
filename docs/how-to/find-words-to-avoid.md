# Find words to avoid

This guide helps the author of a concept, an agent or a person, choose the words that its
English entry lists under `avoid`. It looks the concept's name up in an English wordnet,
which shows each sense of the name with its synonyms, how often the project's names use each,
and what the stores already say of it. The wordnet only inspires: the hook never reads it,
and judges only the words that you record.

You need a store and a wordnet in WN-LMF, the Global Wordnet Association's format.

## Get a wordnet

Open English WordNet's 2026 release is 11.3 MB. Fetch it and check it:

```console
$ curl -LO https://github.com/globalwordnet/english-wordnet/releases/download/2026-edition/english-wordnet-2026.xml.gz
$ sha256sum english-wordnet-2026.xml.gz
4be64823834af267cb311995bcd46fca7a64f1c7d5b5f21c3fd747f78b861c5c  english-wordnet-2026.xml.gz
$ export FOUR_LOOPS_WORDNET="$PWD/english-wordnet-2026.xml.gz"
```

- In a Nix flake, fetch it with `pkgs.fetchurl` and that URL, and the hash
  `sha256-S+ZII4NK8mfLMRmVvNRvynpk8cfVtfIcP9dH94uGHFw=`, then set the variable in the shell.
- four-loops never downloads a wordnet. Any WN-LMF file of one lexicon serves, plain or
  gzipped.
- Open English WordNet is the work of the Open English WordNet team, under the Creative
  Commons Attribution 4.0 licence, and derives from Princeton WordNet, under the WordNet
  License. Credit both if you share its data.

## Look a word up

```console
$ four-loops wordnet relation
relation in Synthetic Wordnet 1: 2 senses
(n) a named set of rows, as a query reads it
  table: 5 names, new
  dataset: 0 names, avoided by Relation
(n) a person connected to another by blood & marriage, or kin's kin
  kinsman: 0 names, new
  relative: 0 names, new
The hook judges only the words that entries list under `avoid`, which `four-loops write` changes.
```

This output comes from the synthetic wordnet of four-loops' tests; Open English WordNet gives
more senses, and longer definitions.

The look-up reads the stores of the current folder. From the project's root, it marks and
counts against the root store, the whole store when the project has no domain; for a
domain's concept, run it from the domain's folder, such as `src/lending`, where it reads the
root's store and the domain's, and counts the names of the files that they meet, a sibling
domain's left out.

- Read the definitions first, and keep only the senses that your concept means. A dictionary
  gives every sense of a word, so most of its synonyms belong to senses the project does not
  mean: they are not words to avoid.
- In a sense you mean, a synonym that the project's names use, such as `table` above, may be
  a second name for your concept. Avoid it, with its sense if it keeps another one elsewhere;
  or keep it, if it names something else.
- A number counts the names that an `avoid` would judge: types, functions, constants,
  modules, macros, fields and variants, outside tests, but not the members that a trait names,
  nor parameters and locals.
- `avoided by` shows a word that an entry lists already, and `concept` a word that names
  another concept: two concepts whose names share a sense deserve a sentence each that tells
  them apart.
- Any other word looks up as well: `four-loops wordnet node` shows what a word that people
  reach for means in English. A phrase with no sense of its own is looked up by its last
  word, as the heading then says.

## Record the words to avoid

Copy the entry out of `.concepts/`, add the words under `avoid`, and write it back. A frozen store
takes more words too, and no other change of an entry, since a word is best recorded on the day when
an agent reaches for it:

```console
$ cp .concepts/relation.en-GB.md relation.en-GB.md
$ four-loops write relation.en-GB.md < relation.en-GB.md
```

Each word is a string, `"word"` or `"word: sense"`, or a table that also says what to use
instead, where the word is free and where it is judged
([the concept store](../reference/store.md)).
