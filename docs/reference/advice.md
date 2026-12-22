# Advice on names

four-loops tells an agent what a word means in the project: when the agent asks, and when an edit adds a
name that holds a word of some concept. It gives the meaning, never a name to write, and it refuses nothing.
What it says comes from [the entries](entry.md) of the concepts.

The examples below are those of a project with the concept *Run*, whose entry is
[the example of the entry's page](entry.md), in `src/run/`.

## Which names are read

The names are those at the top level of the project's sources in Rust (`.rs`) and in Python (`.py`): at the
root of a file or, in Rust, of a module written inside it with its body. As for [the
walls](walls.md#the-counts), the sources are those that git sees below the folders of the settings,
`concepts`, `syncs` and `shared`: a script beside them is not read. [The hook](hook.md) alone does not ask git: an edit
of a file below these folders that git ignores, such as generated code, is told of its names all the same.

| Language | Types | Others |
|---|---|---|
| Rust | `struct`, `enum`, `union`, `trait`, `type` | `fn`, `mod` with a body |
| Python | `class`, `type X = ...`, `X: TypeAlias = ...`, and `X = ...` from `NewType`, `TypedDict`, `NamedTuple`, `namedtuple` or `Enum` | `def` |

- In Python, a name under a decorator, an `if` or a `try` at the root of the file counts too.
- A file has a name as well: its own, without the extension; for `mod.rs` and `__init__.py`, that of
  their folder; for `main.rs` and `lib.rs`, none. A `mod` without a body is left to the file that it
  names.
- Names inside items are not read: the members of an `impl`, a trait or a class, and what a function
  declares. Nor are constants, statics, macros and Python's other assignments.
- Tests are left out: in Rust, an item under `#[cfg(test)]`, `#[test]` or an attribute of the same kind;
  in either language, a file named `tests.rs`, `test_*.py`, `*_test.py` or `conftest.py`, and every file
  in a folder `tests/`.

## When a name holds a word

A name is split into words where its case changes, at its underscores and around its digits:
`ImportResult`, `import_result` and `IMPORT_RESULT` hold *import* and *result*. A name holds a word when
that word is one of its own, in the singular or in the plural, whatever the case; it holds a phrase when the words of
the phrase follow one another in it. So `run_results` holds *result*, and `resulting` does not. An acronym is one word, in
the plural too: `JobIDs` holds *ID*.

A concept **avoids** the words that its entry lists under *Words to avoid*. It **owns** its own name and
the words that its entry lists under *Words to use*.

## Asking

`four-loops ask <word or phrase>` says what the word means and which names hold it already. Ask before
naming a new type or a new function.

First comes one line for each concept that avoids or owns the word:

```text
*Run* (src/run/) avoids *result*, says *outcome*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done
*Run* (src/run/) owns *outcome*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done
```

Then come the names of the code that hold it, each with its file, its line, what it is, and the concept in
whose folder it lies, if it lies in one. Twenty are shown at most, and then how many more there are:

```text
names that hold it:
src/run/mod.rs:12: Outcome (struct, in Run)
src/report.py:3: outcome_of (function)
and 14 more
```

When no concept and no name holds the word, the entries that are nearest to it follow, three at most:

```text
no concept and no name holds *schedule of work*; the concepts nearest to it:
*Run* (src/run/): carry out a piece of work and say how it ended, so that nobody has to guess whether it was done
```

Where none is near, the line ends after the word.

The words of a phrase may be given with or without quotes. The exit status is 0 whatever is found, nothing included, and
2 in a folder that is in no project or whose settings do not read. The names of [tests](#which-names-are-read) are not
shown.

### Without a word

`four-loops ask` alone prints every [name](#which-names-are-read) of the code, for whoever looks for one idea under two names or
for two ideas under one ([look for ideas that drifted](../how-to/look-for-ideas-that-drifted.md)):

```text
src/importing/session.py:1 file session Importing
src/importing/session.py:1 function bring Importing
src/report.py:1 file report -
src/report.py:3 function outcome_of -
```

Each line gives the file and the line of the name, what it is, the name, then the concept in whose folder it lies, or `-` where
it lies in none. The files come in the order of their paths, and the names of a file in that of its lines, the file's own
first. All of them are shown, however many there are. A project without sources gets nothing.

## The meaning that is given

What follows the colon is, in this order:

1. what the entry's bullet says of the word, for a word that the concept owns; for one that it avoids, what
   the bullet of its replacement says, when the replacement is a word to use with a meaning of its own;
2. else the first sentence of the purpose.

What the entry says of a word to avoid comes with it:

| Bullet | In a remark | In an answer |
|---|---|---|
| `- result: say outcome` | *Run* avoids *result* and says *outcome*: | avoids *result*, says *outcome*: |
| `- status: say outcome, once the run has ended` | *Run* avoids *status* and says *outcome*, once the run has ended: | avoids *status*, says *outcome*, once the run has ended: |
| `- rule: a claim is to be broken, not obeyed` | *Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: | avoids *rule*: a claim is to be broken, not obeyed; *Claim*: |
| `- layer` | *Wall* avoids *layer*; *Wall*: | avoids *layer*; *Wall*: |

## A remark on a name

An edit adds a name when the file holds it after the edit and did not hold it before. A name that the edit
moves within the file, or that it leaves, is not added. The file's own name is added when the file is new. A remark is
made on the name of a type, of a module or of a file.

[The hook](hook.md#what-an-editing-tool-is-told) gives the remarks, before the edit is made; the agent reads them beside
the edit's result. They never refuse it.

A name that holds a word that a concept avoids gets a remark, in whatever folder its file lies:

```text
`ImportResult` (src/importing/session.py): *Run* avoids *result* and says *outcome*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done (src/run/). Keep the name only if it means something else here.
```

A name that holds a word that a concept owns gets one when its file lies in another concept's folder, or in none of
the declared folders, which are those of the concepts, of the synchronizations and of the shared values:

```text
`ImportOutcome` (src/importing/session.py): *outcome* is a word of *Run*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done (src/run/). If it means that, it belongs in src/run/ or, for a reaction, in src/syncs/; if it means something else, choose another word.
```

When the word is the concept's own name, the remark begins otherwise, and goes on in the same way:

```text
`RunReport` (src/importing/session.py) holds the name of the concept *Run*: ...
```

There is no remark on:

- the name of a function, which [asking](#asking) finds all the same;
- a word that no entry holds;
- a word that a concept owns, in that concept's own folder, in the file beside it (`src/run.rs` for
  `src/run/`), in the synchronizations, whose names are made of the concepts' words, or in the folder of the shared
  values, where an identity such as `RunId` belongs;
- the name of a file that stands for a declared folder: that of a concept, of the synchronizations or of the
  shared values.

A name gets one remark for each concept at most, on the word to avoid if it holds one. Names of the same words, such as
`session.rs` and the `Session` that it declares, are one name, and so are `sessions.rs` and `Session`. An edit
gets three remarks at most, those on words to avoid first.

### How often a remark is right

The remarks were tried on every name that two real histories added, this repository's and that of static-sql-lineage,
as if each had been added alone. In the first trial, the 12 remarks on functions were all wrong, and are no longer made.
On types, modules and files there are four, and one is right:

| Name | Remark | Judgement |
|---|---|---|
| `SpecSettings`, in this repository | *Concept* avoids *spec* | right: the type has since been renamed |
| `Response`, in static-sql-lineage | *Answer* avoids *response* | wrong: it is what the program sends to an editor, and no answer about lineage |
| `Engine`, in static-sql-lineage | *Dialect* avoids *engine* | wrong: it is the program that parses, which the entry itself tells from a dialect |
| `Outputs`, in static-sql-lineage | *Answer* avoids *output* | wrong: they are the columns that a write gives to its target |

The nearest entries, below, were right for 3 types of the 18 for which some were shown. Neither meets the bound that the
project sets itself, one wrong in ten. So a remark is a meaning to weigh, not an order.

## The nearest entries of a new type

A new type is also shown the entries that share the most words with it, each with the first sentence of its purpose,
whether a remark was made or not:

```text
`Attempt` is a new type; the concepts nearest to it: *Run* (src/run/): carry out a piece of work and say how it ended, so that nobody has to guess whether it was done. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

An answer gives that sentence once. After the remark on `ImportResult` above, which quotes it, the concept is only named:

```text
`ImportResult` is a new type; the concepts nearest to it: *Run* (src/run/). Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

The words of the type are those of its name and of its fields, or its variants. Those of an entry are in its name,
its words to use and to avoid, its state and its actions. A word that three entries or more hold counts for
nothing. An entry is shown when it shares two words or more, three entries at most, the nearest first. The
concept in whose folder the file lies is not shown. An edit that adds many types gets this line for the
first three that have one.
