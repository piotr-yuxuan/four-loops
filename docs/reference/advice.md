# Advice on names

Advice is what an agent is told of a word at the moment it names something. It comes from [the entries](entry.md) of the concepts, gives
the meaning and never a name to write, and refuses nothing.

| When | The agent is told | By |
|---|---|---|
| it asks | what the word means, and which names hold it already | [`four-loops ask`](#asking) |
| its edit added the name of a type, of a module or of a file | [a remark](#a-remark-on-a-name), where the name holds a word of some concept | [the hook](hook.md#what-an-editing-tool-is-told) |
| its edit added a type | [the entries nearest to it](#the-nearest-entries-of-a-new-type) | the hook |
| it ends its turn | [which remarks still stand](#at-the-end-of-a-turn), to mend each name or say why it stays | the hook |

The examples below are those of a project with the concept *Order*, whose entry is
[the example of the entry's page](entry.md), in `src/order/`.

## Which names are read

The names are those at the top level of the project's sources in Rust (`.rs`), in Python (`.py`) and in Clojure (`.clj`, `.cljc`, `.cljs`
and `.bb`): at the root of a file or, in Rust, of a module written inside it with its body.

Which sources are read depends on who asks:

- [`four-loops ask`](#asking) reads every one that git sees in the project, wherever it lies: a project may keep its
  concepts in one of its layers and hold names of theirs in the others, or in a script.
- [The hook](hook.md) speaks of an edit below the folders of the settings, `concepts`, `syncs` and `shared`, or beside
  one of them: of the files that [the walls](walls.md#the-counts) read. It does not ask git: an edit of a file there that
  git ignores, such as generated code, is told of its names all the same. In a project [without
  walls](settings.md#words-without-walls) it says nothing of names.

| Language | Types | Others |
|---|---|---|
| Rust | `struct`, `enum`, `union`, `trait`, `type` | `fn`, `mod` with a body |
| Python | `class`, `type X = ...`, `X: TypeAlias = ...`, and `X = ...` from `NewType`, `TypedDict`, `NamedTuple`, `namedtuple` or `Enum` | `def` |
| Clojure | `defrecord`, `deftype`, `defprotocol`, `defschema`, and a `def` whose name begins with a capital, holds a small letter and has nothing but letters and digits, `OrderLine` | `defn`, `defn-`, `defmacro`, `defmulti` |

- In Python, a name under a decorator, an `if` or a `try` at the root of the file counts too.
- In Clojure, a name under a reader conditional or in a `do`, a `let`, a `when` or a `with-test` at the root of the file counts too.
  A form counts whatever namespace it is written with: `s/defn` is `defn`.
- A file has a name as well: its own, without the extension; for `mod.rs` and `__init__.py`, that of
  their folder; for `main.rs` and `lib.rs`, none. A `mod` without a body is left to the file that it
  names.
- Names inside items are not read: the members of an `impl`, a trait or a class, and what a function
  declares. Nor are constants, statics, the macros of Rust, Python's other assignments, and in Clojure the other `def`, `defonce`,
  `defmethod`, the methods of a protocol, `(s/def ::order ...)` and what a macro of a library defines, such as `defroutes`.
- Tests are left out: in Rust, an item under `#[cfg(test)]`, `#[test]` or an attribute of the same kind;
  a file named `tests.rs`, `test_*.py`, `*_test.py` or `conftest.py`; in Clojure, a `deftest`, a file whose name ends in `_test`
  before its extension, and every file in a folder `test/`; in any language, every file in a folder `tests/`.

## When a name holds a word

A name is split into words where its case changes, at its underscores and hyphens and around its digits:
`TransactionManager`, `transaction_manager` and `TRANSACTION_MANAGER` hold *transaction* and *manager*.

- **It holds a word** when that word is one of its own, whatever the case, and each of the two may be in the singular or in the plural.
- **It holds a phrase** when the words of the phrase follow one another in it, the last in either number.
- **A plural** ends in `s`; in `es` after `s`, `x`, `z`, `ch`, `sh` or `o`; or in `ies` for a `y`.
- **An acronym** is one word, in the plural too. One right before `As` or `Is` is therefore read as a plural.

| Name | Holds | Does not hold |
|---|---|---|
| `order_transactions` | *transaction* | |
| `TransactionManager` | *transactions* | |
| `transactional` | | *transaction*, *transactions* |
| `NotFound` | | *notes* |
| `PurchaseIDs` | *ID* | |
| `PurchaseAsText` | *purchase* | |
| `PURCHASEAsText` | *text* | *PURCHASE* |

A concept **avoids** the words that its entry lists under *Words to avoid*. It **owns** its own name and
the words that its entry lists under *Words to use*.

## Asking

`four-loops ask <word or phrase>` says what the word means and which names hold it already. Ask before
naming a new type or a new function.

**First comes one line for each concept that avoids or owns the word:**

```text
*Order* (src/order/) avoids *transaction*, says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
*Order* (src/order/) owns *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
```

**Then come the names of the code that hold it**, each with its file, its line, what it is, and the concept in
whose folder, or [beside it](walls.md#code-beside-its-folder), it lies, if there is one. Twenty are shown at most, and then how many more there are:

```text
names that hold it (methods and constants are not read):
src/order/mod.rs:12: Payment (struct, in Order)
src/report.py:3: payment_of (function)
and 14 more
```

**When no concept and no name holds the word**, the entries that are nearest to it follow, three at most:

```text
no concept and no name holds *missing items* (methods and constants are not read), so the words are free, unless your idea is one of the concepts nearest to it:
*Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice
```

Where none is near, the line ends after the parenthesis.

**An entry that does not read**, with whose words nothing can be answered, is named at the end:

```text
src/pantry/CONCEPT.proposed.md does not read, and nothing of it is said here
```

**A concept that is [only proposed](entry.md#a-concept-proposed-for-the-first-time)** is answered in the same way, and
marked: its text is not the owner's word yet, but a name chosen without it may have to change once they accept it. Its
line begins with `only proposed:` and ends with the file that waits, whether the concept holds the word or is near to it:

```text
only proposed: *Pantry* (src/pantry/) avoids *stock*, says *pantry*: know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
only proposed: *Pantry* (src/pantry/): know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
```

A proposal over an entry that stands adds nothing: the entry answers alone until the owner accepts the new text. Nor does
[the hook](#a-remark-on-a-name) speak of a proposal.

The words of a phrase may be given with or without quotes. The exit status is 0 whatever is found, nothing included, and
2 in a folder that is in no project or whose settings do not read. The names of [tests](#which-names-are-read) are not
shown.

### Without a word

`four-loops ask` alone prints every [name](#which-names-are-read) of the code, for whoever looks for one idea under two names or
for two ideas under one ([look for ideas that drifted](../how-to/look-for-ideas-that-drifted.md)):

```text
scripts/nightly.py:1 file nightly -
scripts/nightly.py:1 function order_all -
src/basket/checkout.py:1 file checkout Basket
src/basket/checkout.py:1 function check_out Basket
src/report.py:1 file report -
src/report.py:3 function payment_of -
```

Each line gives the file and the line of the name, what it is, the name, then the concept in whose folder, or beside it, it lies, or `-` where
there is none. The files come in the order of their paths, and the names of a file in that of its lines, the file's own
first. All of them are shown, however many there are. A project without sources gets nothing.

## The meaning that is given

What follows the colon is, in this order:

1. what the entry's bullet says of the word, for a word that the concept owns; for one that it avoids, what
   the bullet of its replacement says, when the replacement is a word to use with a meaning of its own;
2. else the first sentence of the purpose.

What the entry says of a word to avoid comes with it:

| Bullet | In a remark | In an answer |
|---|---|---|
| `- transaction: say payment` | *Order* avoids *transaction* and says *payment*: | avoids *transaction*, says *payment*: |
| `- status: say payment, once the order is paid` | *Order* avoids *status* and says *payment*, once the order is paid: | avoids *status*, says *payment*, once the order is paid: |
| `- rule: a claim is to be broken, not obeyed` | *Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: | avoids *rule*: a claim is to be broken, not obeyed; *Claim*: |
| `- layer` | *Wall* avoids *layer*; *Wall*: | avoids *layer*; *Wall*: |

## A remark on a name

An edit adds a name when the file holds it after the edit and did not hold it before. A name that the edit
moves within the file, or that it leaves, is not added. The file's own name is added when the file is new, or held nothing
before. A remark is made on the name of a type, of a module or of a file.

[The hook](hook.md#what-an-editing-tool-is-told) gives the remarks once the edit is made, and the agent reads them beside
the edit's result. An edit that was not made gets none.

A name that holds a word that a concept avoids gets a remark, in whatever folder its file lies:

```text
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
```

A name that holds a word that a concept owns gets one when its file lies in another concept's folder, or in none of
the declared folders, which are those of the concepts, of the synchronizations and of the shared values:

```text
`CheckoutPayment` (src/basket/checkout.py): *payment* is a word of *Order*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). If it means that, it belongs in src/order/ or, for a reaction, in src/syncs/; if it means something else, choose another word.
```

When the word is the concept's own name, the remark begins otherwise, and goes on in the same way:

```text
`OrderReport` (src/basket/checkout.py) holds the name of the concept *Order*: ...
```

There is no remark on:

- the name of a function, which [asking](#asking) finds all the same;
- a word that no entry holds;
- a word that a concept owns, in that concept's own folder, in the file beside it (`src/order.rs` for
  `src/order/`), in the synchronizations, whose names are made of the concepts' words, or in the folder of the shared
  values, where an identity such as `OrderId` belongs;
- the name of a file that stands for a declared folder: that of a concept, of the synchronizations or of the
  shared values.

A name gets one remark for each concept at most, on the word to avoid if it holds one. Names of the same words, such as
`session.rs` and the `Session` that it declares, are one name, and so are `sessions.rs` and `Session`. An edit
gets three remarks at most, those on words to avoid first.

### At the end of a turn

A remark stands until the name is mended or the agent says why it stays. When the agent ends its turn with a remark that
stands, or is about to give its answer by a call, [the hook](hook.md#the-end-of-a-turn) keeps it at work, once for each
remark, and asks:

```text
1 remark still stands. Rename it, or say why it stays:
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
four-loops keep TransactionManager '<why it stays>'
```

Of several it says `<number> remarks still stand. For each, rename it, or say why it stays:`, gives ten of them at most, then `and
<number> more`, which are asked about when the turn ends again. The command begins with a `cd` to the project where the session
is in no folder of that project.

```mermaid
stateDiagram-v2
  direction LR
  [*] --> open: a remark is given
  open --> mended: the name is gone
  open --> kept: somebody said why
  open --> asked: the turn ends,<br/>and the name stands
  asked --> mended: the name is gone
  asked --> kept: somebody said why
  asked --> unanswered: the turn<br/>ends again
```

What became of a remark is read in its file, as that is at the end of the turn, in whatever worktree it lies, committed or
not. [The journal](journal.md#what-is-recorded) keeps it:

| In the file | The remark is |
|---|---|
| the name is gone, or the file is | *mended* |
| the name is there, and the agent, or another before it, said why | *kept* |
| the name is there, and the agent was not asked yet | *asked*, and the turn goes on |
| the name is there, and the agent was asked before | *unanswered*, and the turn ends |

Only a remark that was given can stand. The hook says nothing of a name that a shell command wrote, nor does the
end of the turn. A remark is that of the agent that was given it: the end of the session's turn does not ask about what
a subagent was told, which is asked at its own end. Nothing is asked in a project that is gone, or whose settings do not read, nor
of a file that cannot be read, or that lies in another repository than the session's folder: the remark then stays open.

Two mistakes remain, since the file tells what became of a name, and not who did it:

- A file that is moved takes its names out of the place that the remark gives, which counts as mended too.
- When a worktree is merged and removed before the turn ends, the remark stays open, and nobody is asked about the name that
  now stands in the other checkout.

### Saying why a name stays

`four-loops keep <name> '<why>'` ends every remark on that name that has no end yet, in the project of the current folder and in
all its worktrees. It prints a line for each:

```console
$ four-loops keep TransactionManager 'The bank calls it so.'
kept: `TransactionManager` (src/basket/checkout.py)
```

The name is the one that the remark gives; for the name of a file, that is the file's without its extension. Write the
reason between single quotes: between double ones, the shell would run what stands between backticks.

A reason holds for good. When the name is added again to the same file, with the same word of the same concept, the edit
is told so again, but the end of the turn asks nothing, and the journal says once more that the remark was kept, with the same
reason.

It does not look at the file: a remark on a name that was removed meanwhile, and that has no end yet, is kept too. An agent
that has no shell cannot run it: it can rename the name, or end its turn again with the remark unanswered.

It exits 1, with the reason on standard error, where no remark stands on the name (`` no remark stands on `TransactionManager` ``), as after
a turn that ended with the remark unanswered; when the reason is empty; and when the journal cannot be read or written.

### How often a remark is right

A remark is a meaning to weigh, not an order. A program sees the word and not what was meant, so that many remarks do not apply: the agent keeps the name, and says why.

## The nearest entries of a new type

A new type is also shown the entries that share the most words with it, each with the first sentence of its purpose,
whether a remark was made or not:

```text
`Voucher` is a new type; the concepts nearest to it: *Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

Such a line does not repeat a purpose that the remarks of the same edit, or a line before it, have given. After the
remark on `TransactionManager` above, which quotes it, the concept is only named:

```text
`TransactionManager` is a new type; the concepts nearest to it: *Order* (src/order/). Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

The words of the type are those of its name and of its fields, or its variants; for a `def` of Clojure, the keys of the first
`[:map ...]` in it. Those of an entry are in its name,
its words to use and to avoid, its state and its actions. A word that three entries or more hold counts for
nothing. An entry is shown when it shares two words or more, three entries at most, the nearest first. The
concept in whose folder the file lies is not shown. An edit that adds many types gets this line for the
first three that have one.

Two remarks may each give the same purpose: only a line on the nearest entries leaves it out.
