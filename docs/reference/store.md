# The concept store

The store is the folder `.concepts/` at a project's root. Every file in it but the cache is
plain text, committed to git. The files of the layout below are managed, but the lock and
the cache: the lock records the digest of each, and a change that four-loops did not record
is reported by `four-loops check` as made outside the tool.

```
.concepts/
  README.md          what the folder is and the commands that change it (written by init)
  .gitignore         ignores .cache/ (written by init)
  four-loops.toml    the settings
  code.toml          how the code renders the concepts
  baseline.toml      violations accepted when the tool was adopted (optional)
  concepts.lock      the state and the digest of every other file
  spec/*.als         the formal specification, in Alloy 6
  en/*.md            the English translation, one entry per concept
  decisions/<id>.toml  one record per decision
  differences/<id>.toml  one record per known difference between code and specification
  .cache/            compiled runner, cached results and the hook's bearers, ignored by git
```

Unknown keys are errors in every TOML file. A record's file is named after its identifier:
a letter or a digit, then letters, digits, `.`, `_` or `-`, for a decision and a difference
alike; `decision new`, `difference new` and `adopt` refuse any other, and `check` reports it.
Where two branches may record decisions at once, prefer identifiers that cannot collide, such
as a date and a slug.

## four-loops.toml

The settings of the checks, and the header of the files that four-loops writes;
[checks.md](checks.md) gives every key of `[spec]` and `[alloy]`.

```toml
header = "# SPDX-License-Identifier: EUPL-1.2"

[spec]
root = "spec/library.als"
scope = 3
confirm_scope = 5
shortcuts = true

[alloy]
solver = "minisat"
symbolic_bounds = false
timeout = 60
```

`header`, optional and above every table, holds comment lines, each starting with `#`, such
as a licence's identifier. Every TOML file that four-loops writes opens with them: the records
that `decision new`, `difference new`, `decision settle`, `difference close` and `ack` write,
`code.toml` as `home add` writes it, the baseline that `sweep` writes, and the lock, above its
own first line. A file written by hand keeps what its author wrote.

`adopt` refuses settings that would not serve: a `header` with a line that is not a comment,
a `scope` or a `timeout` below 1, a `confirm_scope` below `scope`, a `solver` other than
`minisat`, `glucose` and `sat4j`, or a `root` that is no module under `spec/`, by a plain path
without `.` or `..`. A header with such a line, written by hand and not adopted,
refuses every command that writes the lock or a record, until the settings are restored or
corrected.

## spec/

Alloy 6 modules; `[spec] root` names the root, which may `open` the others. Annotations are
comment lines right above a declaration, `--@` or `//@`, which Alloy ignores. four-loops reads
those of its namespace, `four-loops/`, so that they never clash with another tool's:

- `--@ four-loops/decision: R12` (or several, separated by commas) cites the decisions that a
  fact or an assertion states; each must exist.
- `--@ four-loops/aux` marks a signature or a parameterless function that needs no English
  entry.

Any other name in the namespace is an error, so that a typo drops no citation. The short
forms of stores written before the namespace, `--@ decision: R12` and `--@ aux`, are still
read, with one warning per file that uses them; annotations of other tools are left alone.

## en/

One Markdown file per concept, opened by TOML front matter between lines `+++`:

```markdown
+++
concept = "Book"
tier = "kernel"
alloy = ["Book"]
avoid = ["item", "copy: for the book itself"]
digest = "sha256:..."
+++

# Book

A copy that members can borrow.
```

| Key | Meaning |
|---|---|
| `concept` | The concept's name, as people say it. |
| `tier` | `kernel`, `part` (of a kernel concept), `derived` (a function of the specification) or `context` (words on which nothing depends). |
| `alloy` | The declarations it translates: a signature, a field as `Sig.field`, a function or a predicate. Empty or absent: a provisional entry, English only, not yet formalised. |
| `avoid` | Words to avoid for this concept: `word`, or `word: sense` for a word that is avoided in one sense only, which then only advises, or a table (below). |
| `digest` | Written by four-loops when the entry is approved: the digest of the fragment it translates. Never written by hand. |

An avoided word written as a table says more than the string forms, each key but `word`
optional:

```toml
avoid = [
  "object",
  { word = "output", allow = ["Write"] },
  { word = "node", use = ["relation"], roles = ["type", "function", "field"] },
  { word = "source", sense = "for a base relation", use = ["base relation"] },
]
```

| Key | Meaning |
|---|---|
| `word` | The word or phrase. |
| `sense` | As in `word: sense`: the word only advises. |
| `use` | The words to use instead, the first suggested by the hook; by default, for a word without a sense, the concept's name. |
| `allow` | Concepts in whose files, as `code.toml`'s `paths` claim them, the word is not judged, since it means something else there. `check` reports a concept that no entry translates. |
| `roles` | Where the word is judged, among `type` (struct, enum, union, trait, type alias), `function`, `constant` (and static), `module`, `macro`, `field`, `variant`, `parameter` and `local`; by default every role but `parameter` and `local`. |

The first line of the body that is not a heading is the entry's summary: the hook shows it to
agents. Every signature but enumeration atoms, and every parameterless function, must be
translated by an entry or marked `--@ four-loops/aux`. The fragment of an entry is the text
of the declarations it names, a signature with its fields, and of every fact and assertion
that names one of them, comments and layout left out: when it changes, the entry is out of
step until it is redrafted and approved again with `four-loops adopt en/<entry>.md`, once
the specification's change is adopted, or in the same call.

## decisions/

```toml
id = "R12"
kind = "ruling"            # ruling or open-question
status = "accepted"        # a ruling: open, accepted, superseded, withdrawn
                           # a question: open, settled, withdrawn
title = "A contribute write leaves its target as it was"
date = 2026-11-23
text = """The ruling, as stated."""
rationale = """Why."""     # optional
cites = ["Q3"]             # other records it cites; each must exist
by = "R30"                 # required when superseded: the record that did it
retires = [{ name = "Holder", replaced_by = "Piece" }]
pending = true             # recorded while frozen, until the owner acknowledges it
```

Only an accepted ruling that is not pending authorises a change to the specification. A
ruling's `retires` makes each name refused for good by the hook and the sweep.

## differences/

```toml
id = "pivot-for-column"
concepts = ["Edge"]        # concept names, or names of the specification
class = "code-defect"      # code-defect, definition-defect, aspiration, intended-gap
summary = """What differs."""
evidence = ["tests/protocol/catalogue.rs"]
disposition = "accepted"   # acknowledged, to-remove, accepted, permanent
until = 2026-12-31         # required when accepted
ruling = "R7"              # required for a definition-defect: a ruling or an open question
opened = 2026-11-23
closed = 2026-11-30        # with closed_by, the change that closed it
pending = true
```

The check fails on a concept or a ruling that does not exist, an acceptance past its date, a
defect of the definition without a ruling, and permanence for anything but an intended gap.

A difference plays one of two roles, which its class gives:

| Role | Classes | What follows |
|---|---|---|
| the code cannot or should not follow the concept yet | `code-defect`, `aspiration`, `intended-gap` | the work goes on |
| the concept itself is wrong | `definition-defect` | it cites an open question or a ruling under `ruling`; neither side is fixed silently; the specification changes later, through a ruling, once the store is open again |

A frozen store's refusals name both roles, but its refusal of a change to a difference; the
hook's refusal of a type without a home names the second; `four-loops difference new --help`
gives each class its role.

## code.toml

How the code renders the concepts: what the hook and the sweep check names against.

```toml
[rust]
roots = ["src"]            # folders whose Rust files the adapter reads
exclude = ["**/tests/**"]  # globs left out
homes = true               # every struct, enum, union, trait and type alias has a home

[words]
paths = []                 # globs of other files whose added text is checked for retired names

[concept.Book]
home = ["Book"]
operations = ["Book::lend: lends the book to a member."]
paths = ["src/book.rs"]
```

`home` names the types that belong to the concept, `operations` the functions through which
other code should act on it (`name` or `Type::name`, then what it does), and `paths` the files
that are its home, as globs relative to the project's root.

## baseline.toml

```toml
[[accepted]]
rule = "homeless"
name = "LegacyRow"
```

The violations accepted when the tool was adopted, by rule and name. It only shrinks:
`four-loops sweep --prune` removes the entries that no longer occur, and only
`four-loops sweep --write-baseline`, on an open store, adds entries. `--prune` starts from
the baseline as recorded, committed or not, and refuses one changed outside four-loops. An
entry removed by hand and adopted is judged against the baseline in HEAD instead: commit the
baseline that `--write-baseline` wrote before removing entries by hand.

## concepts.lock

```toml
version = 1
state = "open"
spec_decision = "L1"

[files]
"spec/library.als" = "sha256:..."
```

`state` is `open` while concepts and outlines are worked on, `frozen` while plans are
executed; `spec_decision` the ruling that authorised the specification as recorded. Digests
read line endings as `\n`, so that a checkout with CRLF is not tampering. Only four-loops
writes the lock, opened by the settings' `header`, and whole: through a temporary file and a
rename, so that an interruption leaves the lock as it was.

## What each state allows

| Artefact | Open | Frozen |
|---|---|---|
| `spec/` | through the tool, citing an accepted ruling, its checks passing | refused |
| `en/` | redrafted, then approved | refused |
| `decisions/` | recorded and settled | a new open question, pending |
| `differences/` | any change | a new difference, pending |
| `code.toml` | any change | any change |
| `baseline.toml` | removals; additions by `sweep --write-baseline` | removals |
| `four-loops.toml`, `README.md`, `.gitignore` | any change | refused |
| acknowledging a pending record | allowed | allowed |
