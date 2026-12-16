# Your first concept store

In this tutorial you give a small Rust project, a lending library, a concept store: three
concepts written in Alloy, translated into English, authorised by a decision and checked by
Alloy. You then watch four-loops find a concept defined twice, bind the concepts to the
code, and refuse an edit that an agent might make. It takes about fifteen minutes.

You need `four-loops` on your `PATH`, a JDK 17 or later, and the Alloy 6.2 jar named by
`FOUR_LOOPS_ALLOY_JAR`; `nix develop` in the four-loops repository provides the last two.
Work in an empty folder that is a git repository.

## Create the store

```console
$ four-loops init
created .../.concepts
```

The folder `.concepts/` now holds the store's settings, its README, empty folders for the
specification, the English entries, the decisions and the differences, and a lock.

## Write the specification

Write the concepts of the library in Alloy, in `.concepts/spec/library.als`:

```alloy file=.concepts/spec/library.als
module library

-- Book: a copy that members can borrow.
sig Book {}

-- Member: someone who may borrow books.
sig Member {}

-- Loan: one book lent to one member.
sig Loan { book: one Book, member: one Member }

--@ four-loops/decision: L1
fact OneLoanPerBook { all b: Book | lone book.b }

-- on loan: the books that a loan holds.
fun onLoan: set Book { Loan.book }

assert LentOnce { all b: onLoan | one book.b }
check LentOnce for 3
```

Tell the store where its root module is:

```toml file=.concepts/four-loops.toml
[spec]
root = "spec/library.als"
```

## Check it

```console
$ four-loops check
...
error: translations: Book has no English entry: write one under en/, or mark it `--@ four-loops/aux`
...
error: decisions: .../library.als:13 cites L1, which no record holds
error: authorised: the recorded specification cites no accepted ruling: adopt it with `--decision <id>`
alloy: 6 of 6 checks passed in ... ms, ...
runs: asserted 1, consistent 1, independent 2, not vacuous 1; ... clauses
pairs: 0 of the same type, 0 told apart by earlier instances
failed: the store is open
```

Alloy found no defect in the concepts themselves: the specification is consistent, every
concept can exist, both fields of a loan are free of the other concepts, and the assertion
holds. The errors say what the store still lacks: English entries, a decision for the fact
that cites `L1`, and the record of these files in the lock.

## Record the decision

```console
$ four-loops decision new --id L1 --title "A book is lent to one member at a time"
adopted decisions/L1.toml
```

## Translate the concepts

Each concept gets an English entry: what it means, first, in one sentence.

```markdown file=.concepts/en/book.md
+++
concept = "Book"
tier = "kernel"
alloy = ["Book"]
avoid = ["item", "copy: for the book itself"]
+++

# Book

A copy that members can borrow.
```

```markdown file=.concepts/en/member.md
+++
concept = "Member"
tier = "kernel"
alloy = ["Member"]
avoid = ["user", "customer"]
+++

# Member

Someone who may borrow books.
```

```markdown file=.concepts/en/loan.md
+++
concept = "Loan"
tier = "kernel"
alloy = ["Loan"]
+++

# Loan

One book lent to one member. A book is in at most one loan at a time (L1).
```

```markdown file=.concepts/en/on-loan.md
+++
concept = "on loan"
tier = "derived"
alloy = ["onLoan"]
+++

# On loan

The books that a loan holds.
```

## Adopt the store

`adopt` validates every change and records it in the lock. A change to the specification
cites the decision that authorises it:

```console
$ four-loops adopt --decision L1
...
adopted spec/library.als
```

```console
$ four-loops check
alloy: 6 of 6 checks passed in ... ms, ..., cached
...
passed: the store is open
```

The checks ran when `adopt` asked for them, so this time they come from the cache.

The store passes. Commit it, so that four-loops can restore any file to this version:

```console
$ git add -A && git commit -q -m "A concept store for the library"
```

## Watch a concept defined twice

Add a second definition of the books on loan to the specification:

```console
$ printf '\nfun lent: set Book { Book & Loan.book }\n' >> .concepts/spec/library.als
$ four-loops check
...
error: distinct: onLoan and lent: no instance tells them apart, up to scope 5: one concept is defined twice
...
failed: the store is open
```

Alloy searched for a library in which `onLoan` and `lent` differ, and found none: they are
one concept under two names. Return the file to its recorded version:

```console
$ four-loops restore .concepts/spec/library.als
restored spec/library.als
```

## Bind the code

The code renders the concepts. Write a module for books:

```rust file=src/book.rs
/// A copy that members can borrow.
pub struct Book {
    pub title: String,
}
```

Tell the store which code belongs to which concept:

```console
$ four-loops home add Book Book
adopted code.toml
```

## See the hook refuse an edit

Claude Code runs `four-loops hook claude` before every edit, with the edit as JSON on
standard input. Here is the edit an agent would send to add a type that no concept claims:

```json file=edit.json
{"session_id": "tutorial", "cwd": ".", "hook_event_name": "PreToolUse", "tool_name": "Edit",
 "tool_input": {"file_path": "src/book.rs", "old_string": "pub struct Book {", "new_string": "pub struct Shelf;\n\npub struct Book {", "replace_all": false}}
```

```console
$ sed -i "s|\"src/book.rs\"|\"$PWD/src/book.rs\"|" edit.json
$ four-loops hook claude < edit.json
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: src/book.rs:2: `Shelf` is a struct that belongs to no concept. Every type has a home: if it serves an existing concept, run `four-loops home add <Concept> Shelf`; if it is a new concept, the specification changes first, through a decision, which a frozen store defers: meanwhile, record the need as a definition defect, `four-loops difference new --class definition-defect`."}}
```

The agent reads the reason and the repair: either the shelf serves an existing concept, and
`four-loops home add` says so, or it is a new concept, which enters the specification first,
through a decision.

## Freeze the store

While a plan is executed, the meaning of the words must not move. Freeze the store:

```console
$ four-loops freeze
the store is frozen
$ printf '\n-- A note.\n' | cat .concepts/spec/library.als - | four-loops write .concepts/spec/library.als --decision L1
four-loops: the store is frozen: spec/library.als cannot change until the owner opens it
Meanwhile, a need that the code finds is recorded as a difference, `four-loops difference new`, in one of two roles:
- the code cannot or should not follow the concept yet: `--class code-defect`, `aspiration` or `intended-gap`, and the work goes on;
- the concept itself is wrong: `--class definition-defect`, citing under `--ruling` an open question, recorded first with `four-loops decision new --kind open-question`, or a ruling; neither side is fixed silently, and the specification changes through a ruling once the owner opens the store.
```

The refusal says what may be recorded meanwhile: a need that the code finds becomes a
difference, in one of two roles, while the specification waits for the owner to open the store.

## What you have done

You wrote three concepts and a derived term in Alloy, translated them, authorised them by a
decision, and adopted them into a store that Alloy checks. You saw a concept defined twice
found, a file restored, the code bound to a concept, an edit refused, and the store frozen.

Next: [install the hook in Claude Code](../how-to/install-the-hook.md), [adopt four-loops in
an existing project](../how-to/adopt-in-an-existing-project.md), or read [why concepts come
first](../explanation/concepts-first.md).
