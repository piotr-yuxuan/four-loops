# Adopt four-loops in an existing project

This guide gives an existing Rust project a concept store one rung at a time: its vocabulary as
English entries first, then a small formal kernel, homes for the types it already has, the edit
hook, and a baseline that accepts what does not conform yet and then only shrinks. Each rung is
useful alone, so you may stop at any of them.

You need `four-loops` on your `PATH` and a project that is a git repository. The first rung
needs nothing else; from the formal kernel on, `check` and `adopt` also need a JDK 17 or later
and the Alloy 6.2 jar named by `FOUR_LOOPS_ALLOY_JAR`
([environment](../reference/environment.md)).

| Rung | What it gives on its own |
|---|---|
| Provisional entries | a reviewed vocabulary, and advice on the words it rejects |
| A formal kernel | Alloy's checks of the concepts, and entries kept in step with them |
| Homes | a concept behind every type, and agents shown a concept's operations |
| The hook | every edit of an agent checked as it is made |
| A baseline | the sweep passing from the first day, then shrinking as the code is cleaned |
| Decisions | every change of meaning accepted by the owner, and old names told for good |

## Create the store

```console
$ four-loops init --locale en-GB
created .../.concepts
```

By default, every type under `src/` needs a home: a concept that claims it. Until the types have
one, turn that rule off, so that the sweep and the hook judge words only. Write
`.concepts/code.toml`:

```toml
[rust]
roots = ["src"]
homes = false
```

Record it, then commit `.concepts/`:

```console
$ four-loops adopt .concepts/code.toml
adopted code.toml
$ git add .concepts && git commit -m "An empty concept store"
```

## Write the vocabulary as provisional entries

Write one entry, `.concepts/<concept>.en-GB.md` in the store's locale, for each concept that the
project's people already use. Leave out the `alloy` key: an entry that translates no declaration
is provisional, prose only. List under `avoid` the words that the concept rejects, as `word`, or `word: sense` for a
word that is avoided in one sense only.

```markdown
+++
concept = "Book"
tier = "kernel"
avoid = ["item", "copy: for the book itself"]
+++

# Book

A copy that members can borrow.
```

The first paragraph of the body is the summary that the page and the hook show to agents: state the meaning there, in one sentence. Record the entries and check the store; no Alloy runs
while there is no specification:

```console
$ four-loops adopt
adopted book.en-GB.md
adopted loan.en-GB.md
adopted member.en-GB.md
$ four-loops check
passed: the store is open
$ four-loops sweep
advice: src/book.rs:7: `CatalogueItem` uses `item`, which Book rejects: keep it only if it means something else here.
advice: src/loan.rs:12: `LoanHolder` uses `holder`, which Loan rejects: keep it only if it means something else here.
passed: 0 violations, 0 in the baseline
```

## Formalise a small kernel

Formalise only the few concepts that the next piece of work touches. The entries left
provisional are the specification's own baseline: formalise them later, one ruling at a time.

1. Write each concept in Alloy 6 beside its entry, `.concepts/book.als` beside
   `.concepts/book.en-GB.md`: four-loops assembles the store's files into one specification,
   so no file opens another, and none has a `module` line.

2. Propose the ruling that authorises the kernel:

   ```console
   $ four-loops decision new --id L1 --title "A book is lent to one member at a time"
   adopted decisions/L1.toml
   ```

3. Cite the ruling on the line above each fact that states it, `--@ four-loops/decision: L1`,
   and give each formalised entry the declarations it translates, such as `alloy = ["Book"]`.

4. Adopt every change, citing the ruling; the owner accepts both
   ([Have a meaning accepted](have-a-meaning-accepted.md)); then check:

   ```console
   $ four-loops adopt --decision L1
   adopted book.als
   ...
   adopted member.en-GB.md
   $ four-loops decision accept L1
   ...
   $ four-loops check
   alloy: ...
   ...
   passed: the store is open
   ```

Rulings that the owner took before four-loops was adopted need no second answer: write each under
`.concepts/decisions/` as `accepted`, commit them, then run `four-loops adopt`, which takes what HEAD
holds as said. The one that the specification follows is worth one: until the owner runs
`four-loops decision accept` on it, they have accepted no specification that a later change could be
compared with, and `check` warns of it.

Commit the store. [Your first concept store](../tutorials/getting-started.md) writes such a
kernel from scratch.

## Give the existing types a home

Add each type that renders a concept to that concept's home. A concept is any entry, provisional
or formalised:

```console
$ four-loops home add Book Book
adopted code.toml
$ four-loops home add Loan Loan
adopted code.toml
```

To bind many types at once, or to give operations and paths, edit `.concepts/code.toml` and
adopt it. Turn `homes` on in the same edit:

```toml
[rust]
roots = ["src"]
homes = true

[concept.Book]
home = ["Book"]
paths = ["src/book.rs"]

[concept.Loan]
home = ["Loan"]
operations = ["lend: lends a book to a member."]
paths = ["src/loan.rs"]

[concept.Member]
home = ["Member"]
```

```console
$ four-loops adopt .concepts/code.toml
adopted code.toml
```

- `paths` claims files for a concept: an agent that adds an item there is shown the concept's
  summary and operations, and a word that the concept rejects without a sense breaks a rule there,
  where it is only a doubt elsewhere.
- Leave a type that serves no concept yet without a home: the baseline accepts it until a
  concept claims it or the type goes.

## Install the hook

Follow [Install the hook in Claude Code](install-the-hook.md). The hook judges only what an edit
adds, so agents can keep working in files full of old names.

## Accept what does not conform yet

The sweep applies the hook's rules to the whole tree:

```console
$ four-loops sweep
advice: src/book.rs:7: `CatalogueItem` uses `item`, a word that Book rejects (its English entry lists it under `avoid`), in a file of Book: use the concept's own words.
...
advice: src/loan.rs:12: `LoanHolder` is a struct that belongs to no concept. ...
passed: 0 violations, 0 in the baseline
```

The rules advise at first, so the sweep passes; what it lists is what it would fail on once a rule is
raised. Fix what you can first: the baseline accepts all that remains. Then, as the owner and
on an open store, write it and commit `.concepts/baseline.toml`:

```console
$ four-loops sweep --write-baseline
adopted baseline.toml
passed: 0 violations, 4 in the baseline
```

The hook refuses `sweep --write-baseline` to agents: only the owner adds to the baseline. From
now on the sweep tells of new violations only, and of one thing more: a word to avoid outside its
concept's files, or inside an item, is advice that no baseline holds, and prints each time. Where the
word is right there, say so in the entry, with `allow` or a narrower `roles`
([entries](../reference/store.md#entries-conceptlocalemd)). When the advice of a rule has proved right for a while,
raise it in `.concepts/four-loops.toml`, and adopt the file: the hook refuses a new violation, and the
sweep fails on it, which makes it fit for CI ([Run four-loops in CI](run-in-ci.md)).

```toml
[rules]
refuse = ["retired", "homeless"]
```

## Shrink the baseline

As the residue is cleaned, the sweep reports each entry that no longer occurs as stale. Remove
those entries, in either state of the store, and commit the baseline:

```console
$ four-loops sweep
stale: rejected `LoanHolder` no longer occurs: `four-loops sweep --prune` removes it
stale: homeless `LoanHolder` no longer occurs: `four-loops sweep --prune` removes it
passed: 0 violations, 4 in the baseline
$ four-loops sweep --prune
adopted baseline.toml
removed from the baseline: rejected `LoanHolder`, which no longer occurs
removed from the baseline: homeless `LoanHolder`, which no longer occurs
passed: 0 violations, 2 in the baseline
```

## Go on with decisions

The last rung is the decision records themselves. Each change of meaning cites a ruling
([Change the specification](change-the-specification.md)), an old name is retired for good
([Retire a name](retire-a-name.md)), and a known gap between code and specification is recorded
rather than left implicit ([Record a difference](record-a-difference.md)).

See [the store's reference](../reference/store.md) for every file, and
[words and names](../explanation/words-and-names.md) for why the rungs are separate and why the
baseline only shrinks.
