# Your first concept store

In this tutorial you give a small Rust project, a lending library, a concept store: three
concepts and a derived term, each written in Alloy beside its entry in English, authorised by
a decision and checked by Alloy. You then watch four-loops find a concept defined twice,
bind the concepts to the code, and advise an agent on an edit that it might make. It takes about
fifteen minutes.

You need `four-loops` on your `PATH`, a JDK 17 or later, and the Alloy 6.2 jar named by
`FOUR_LOOPS_ALLOY_JAR` ([install four-loops](../how-to/install-four-loops.md)); `nix develop` in
the four-loops repository provides the last two.
Work in an empty folder that is a git repository.

## Create the store

```console
$ four-loops init --locale en-GB
created .../.concepts
```

The folder `.concepts/` now holds the store's settings, which name the locale of its entries,
British English, its README, empty folders for the decisions and the differences, and a lock.

## Write the specification

Each concept is a pair: its part of the specification in Alloy, `<concept>.als`, beside its
entry, `<concept>.en-GB.md`. Write the concepts of the library in Alloy first, one file each:

```alloy file=.concepts/book.als
-- Book: a copy that members can borrow.
sig Book {}
```

```alloy file=.concepts/member.als
-- Member: someone who may borrow books.
sig Member {}
```

```alloy file=.concepts/loan.als
-- Loan: one book lent to one member.
sig Loan { book: one Book, member: one Member }

--@ four-loops/decision: L1
fact OneLoanPerBook { all b: Book | lone book.b }

assert LentOnce { all b: onLoan | one book.b }
check LentOnce for 3
```

```alloy file=.concepts/on-loan.als
-- on loan: the books that a loan holds.
fun onLoan: set Book { Loan.book }
```

No file opens another, and none has a `module` line: four-loops assembles every `.als` of the
store into one module before Alloy reads it, and names each place by the file you wrote.

## Check it

```console
$ four-loops check
...
error: translations: Book has no entry: write `book.en-GB.md` beside `book.als`, or mark it `--@ four-loops/aux`
...
error: decisions: .../loan.als:5 cites L1, which no record holds
alloy: 6 of 6 checks passed in ... ms, ...
runs: asserted 1, consistent 1, independent 2, not vacuous 1; ... clauses
pairs: 0 of the same type, 0 told apart by earlier instances
failed: the store is open
```

Alloy found no defect in the concepts themselves: the specification is consistent, every
concept can exist, both fields of a loan are free of the other concepts, and the assertion
holds. The errors say what the store still lacks: entries, a ruling for the fact that cites
`L1`, and the record of these files in the lock.

## Propose the ruling

A change of meaning is authorised by a *ruling*, which anyone may propose, an agent included, and
which the owner of the project alone accepts:

```console
$ four-loops decision new --id L1 --title "A book is lent to one member at a time"
adopted decisions/L1.toml
```

## Translate the concepts

Each concept gets its entry: what it means, first, in one sentence. An entry that restates a
rule cites the fact or the assertion that states it, by name, so that a reader finds the
Alloy that settles a doubt.

```markdown file=.concepts/book.en-GB.md
+++
concept = "Book"
tier = "kernel"
alloy = ["Book"]
avoid = ["item", "copy: for the book itself"]
+++

# Book

A copy that members can borrow.
```

```markdown file=.concepts/member.en-GB.md
+++
concept = "Member"
tier = "kernel"
alloy = ["Member"]
avoid = ["user", "customer"]
+++

# Member

Someone who may borrow books.
```

```markdown file=.concepts/loan.en-GB.md
+++
concept = "Loan"
tier = "kernel"
alloy = ["Loan"]
+++

# Loan

One book lent to one member. A book is in at most one loan at a time (L1,
`OneLoanPerBook`), so every book on loan is lent once (`LentOnce`).
```

```markdown file=.concepts/on-loan.en-GB.md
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
cites the ruling that it follows:

```console
$ four-loops adopt --decision L1
...
adopted on-loan.en-GB.md
```

```console
$ four-loops check
awaiting the owner: authorised: the specification follows L1, and the owner has not accepted it as it is: ask them to run `four-loops decision accept L1` at a terminal
warning: records: L1 is proposed, and awaits the owner's acceptance
alloy: 6 of 6 checks passed in ... ms, ..., cached
...
awaiting the owner: the store is open
```

The checks ran when `adopt` asked for them, so this time they come from the cache. Nothing is
wrong with the draft, and nothing is settled either.

## Accept the ruling

In this library, you are the owner. The command shows what you are about to accept, then waits for
your own words, which the record keeps. It answers at a terminal alone, and the hook refuses it to
an agent:

```console
$ four-loops decision accept L1
L1: A book is lent to one member at a time

The specification follows it, and no commit holds one that you accepted: your word is for all of it, not for its last change alone. Read it whole in the store: `book.als`, `loan.als`, `member.als`, `on-loan.als`.

Your words accept it, and the record keeps them. An empty line changes nothing.
> Yes. Two members never share one copy.
adopted decisions/L1.toml
$ four-loops check
alloy: 6 of 6 checks passed in ... ms, ..., cached
...
passed: the store is open
```

The store passes. Commit it, so that four-loops can restore any file to this version:

```console
$ git add -A && git commit -q -m "A concept store for the library"
```

## Watch a concept defined twice

Add a second definition of the books on loan to the specification:

```console
$ printf '\nfun lent: set Book { Book & Loan.book }\n' >> .concepts/on-loan.als
$ four-loops check
...
error: distinct: onLoan and lent: no instance tells them apart, up to scope 5: one concept is defined twice
...
failed: the store is open
```

Alloy searched for a library in which `onLoan` and `lent` differ, and found none: they are
one concept under two names. Return the file to its recorded version:

```console
$ four-loops restore .concepts/on-loan.als
restored on-loan.als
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

## Read the page that a session begins with

An agent should meet these words before it writes anything. This is the page that four-loops
gives it:

```console
$ four-loops concepts
# The words of this project
...
- **Book**: A copy that members can borrow. Avoid: item, copy (for the book itself). [book.en-GB.md]
- **Loan**: One book lent to one member. A book is in at most one loan at a time ...
- **Member**: Someone who may borrow books. Avoid: user, customer. [member.en-GB.md]
- **on loan**: The books that a loan holds. [on-loan.en-GB.md]
```

Each line is a concept, the first paragraph of its entry, the words to avoid and the file to open.
Once the hook is installed, every session of Claude Code begins with this page.

## See the hook advise on an edit

The same hook, `four-loops hook claude`, also runs before every edit, with the edit as JSON on
standard input. Here is the edit an agent would send to add a type that no concept claims:

```json file=edit.json
{"session_id": "tutorial", "cwd": ".", "hook_event_name": "PreToolUse", "tool_name": "Edit",
 "tool_input": {"file_path": "src/book.rs", "old_string": "pub struct Book {", "new_string": "pub struct Shelf;\n\npub struct Book {", "replace_all": false}}
```

```console
$ sed -i "s|\"src/book.rs\"|\"$PWD/src/book.rs\"|" edit.json
$ four-loops hook claude < edit.json
{"hookSpecificOutput":{"additionalContext":"four-loops: src/book.rs:2: `Shelf` is a struct that belongs to no concept. Every type has a home: if it serves an existing concept, run `four-loops home add <Concept> Shelf`; if it is a new concept, propose it, `four-loops decision new --id <id> --title \"<what it means>\"`, and tell the owner, who accepts it before it has a home.","hookEventName":"PreToolUse"}}
```

The agent reads the reason and the repair: either the shelf serves an existing concept, and
`four-loops home add` says so, or it is a new concept, which it proposes to you before the type
has a home. The edit goes ahead: a rule advises until you trust it. When you do, have it
refuse, in the store's settings:

```console
$ printf '\n[rules]\nrefuse = ["homeless"]\n' >> .concepts/four-loops.toml
$ four-loops adopt .concepts/four-loops.toml
adopted four-loops.toml
$ four-loops hook claude < edit.json
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: src/book.rs:2: `Shelf` is a struct that belongs to no concept. Every type has a home: if it serves an existing concept, run `four-loops home add <Concept> Shelf`; if it is a new concept, propose it, `four-loops decision new --id <id> --title \"<what it means>\"`, and tell the owner, who accepts it before it has a home."}}
```

## Freeze the store

While a plan is executed, the meaning of the words must not move. Freeze the store:

```console
$ four-loops freeze
the store is frozen
$ printf '\n-- A note.\n' | cat .concepts/loan.als - | four-loops write .concepts/loan.als --decision L1
four-loops: the store is frozen: loan.als cannot change until the owner opens it
Meanwhile, a need that the code finds is recorded as a difference, `four-loops difference new`, in one of two roles:
- the code cannot or should not follow the concept yet: `--class code-defect`, `aspiration` or `intended-gap`, and the work goes on;
- the concept itself is wrong: `--class definition-defect`, citing under `--ruling` a ruling recorded first with `four-loops decision new`, which proposes the answer to the owner, or with `--kind open-question` when there is none to propose; neither side is fixed silently, and the specification changes once the owner opens the store.
```

The refusal says what may be recorded meanwhile: a need that the code finds becomes a
difference, in one of two roles, while the specification waits for the owner to open the store.

## What you have done

You wrote three concepts and a derived term in Alloy, each beside its entry, proposed the ruling
that they follow, and accepted it into a store that Alloy checks. You saw a concept defined twice
found, a file restored, the code bound to a concept, the page that an agent begins with, an edit
advised on, then refused, and the store frozen.

Next: [install the hook in Claude Code](../how-to/install-the-hook.md), [adopt four-loops in
an existing project](../how-to/adopt-in-an-existing-project.md), or read [why concepts come
first](../explanation/concepts-first.md).
