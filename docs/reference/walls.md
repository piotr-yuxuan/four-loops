# The walls between concepts

Each concept has one folder, and no concept's folder imports another's. The walls are that rule, applied
to the imports of the project's sources in Rust (`.rs`), in Python (`.py`) and in Clojure (`.clj`, `.cljc`, `.cljs` and `.bb`)
by `four-loops check`.

```mermaid
flowchart TB
  syncs["synchronizations<br/>src/syncs/"]
  subgraph concepts["the concepts"]
    direction LR
    order["src/order/"] x--x|"never"| basket["src/basket/"]
  end
  shared["shared folder<br/>src/shared/"]
  syncs -->|"may import"| concepts
  syncs -->|"may import"| shared
  concepts -->|"may import"| shared
```

What lies elsewhere may import all of these, and they may import it, but for what [the root](#what-may-import-what) of a crate or of a
package holds, which, of the three above, only the synchronizations may import.

| To know | Read |
|---|---|
| in which of these places a file lies | [Where a file lies](#where-a-file-lies) |
| whether an import may be, in full | [What may import what](#what-may-import-what) |
| which imports are found, and which are not | [What is read](#what-is-read) |
| what an error or a note of `check` says | [What a crossing says](#what-a-crossing-says), [what will cross a wall](#what-will-cross-a-wall), [code beside its folder](#code-beside-its-folder), [the counts](#the-counts) |
| how a server applies the walls | [The walls on a server without four-loops](#the-walls-on-a-server-without-four-loops), [out of step](#out-of-step) |

## Where a file lies

[The settings](settings.md) name the folder of the synchronizations and that of the shared values. Where they [name
neither](settings.md#words-without-walls), the project has no walls, and nothing below applies to it. A
concept's folder is one that holds a `CONCEPT.md`. A file lies in one place, the first of these that fits:

1. the nearest concept's folder above it;
2. the synchronizations' folder;
3. the shared folder;
4. elsewhere.

So where `src/groceries/` and `src/groceries/basket/` are both concepts' folders, `src/groceries/basket/page.rs`
lies in *basket*, and an import between the two crosses a wall, in either direction. Around a concept that is only
proposed no wall stands yet, and the check [tells of those to come](#what-will-cross-a-wall).

In Clojure, a file also lies in the folder of its own name beside it: `src/groceries/order.clj` lies in `src/groceries/order/`,
since only there can the namespace `groceries.order` be loaded from. Nothing is to be moved. The same holds for `syncs.clj` and `shared.clj`.

A concept has one folder. Of one in Clojure whose code is split between `src/clj/groceries/order/` and
`src/cljs/groceries/order/`, only what is in the folder that holds the `CONCEPT.md` is within the walls. Keep `.clj`, `.cljc` and
`.cljs` side by side, below one folder of sources.

## What may import what

| A file in | another concept | the synchronizations | the shared folder | elsewhere | what the root holds |
|---|---|---|---|---|---|
| a concept's folder | crosses | crosses | may | may | crosses |
| the shared folder | crosses | crosses | may | may | crosses |
| the synchronizations | may | may | may | may | may |
| elsewhere, such as `main.rs` | may | may | may | may | may |

**The root** is the `lib.rs` or the `main.rs` of a crate, or the `__init__.py` of the topmost package.
What it holds itself, its own or passed on, is reached by `crate::Payment` or `from groceries import Payment`.
The root as a whole counts too, since everything else comes in through it: `use crate::*`,
`use crate as root`, `extern crate self as root`, `import groceries`, `from groceries import *`.

In Clojure nothing is the root, for each namespace is reached by its own full name: `src/groceries.clj` and `src/groceries/core.clj` lie
elsewhere, as `src/cli.rs` does.

Test code counts as any other.

## What is read

**In Rust**: the paths that begin with `crate`, `self` or `super`, in the trees of `use`, in types and
expressions, and among the tokens of a macro, `$crate` included; and `extern crate self as <name>`.

- The crate's root is in the nearest folder above the file that holds a `lib.rs` or a `main.rs`. A file with
  none above it is in no crate, and has no import.
- A path is followed through the files, `name.rs` or `name/mod.rs`, as deep as its names go. It leads to
  the last file found: `crate::order::session::Session` to `src/order/session.rs`. A path that leads to no file
  names what the root holds.
- A module written in the file with its body, such as `mod tests { ... }`, is one more step for `super`, among the tokens
  of a macro too.
- Each name that a tree of `use` brings in is one import, at the line where that name begins.

**In Python**: `import` and `from ... import`, wherever they stand, relative ones and those under
`TYPE_CHECKING` included.

- Absolute imports are found from the nearest `src/` above the file that holds no `__init__.py`; where there
  is none, from the folder above the topmost package that the file is in. One whose first name is not found there is
  found from the project's root, as in `from src.groceries.order import Payment`; one whose first name is not there either is
  another library's, and is left out.
- A module leads to its `__init__.py`, else to its file, else to its folder, which may do without an
  `__init__.py` where it holds sources in Python, or in Rust, of which a module is compiled.
- What stands after `import`, or between `from` and `import`, is a module. One that git does not see, such as a
  `_version.py` that is generated or a compiled `.so`, lies where its path says. A name after `from groceries import` that
  is no module seen by git is one that `groceries` holds.

**In Clojure**: every name that leads to a namespace of the project, wherever it stands in the file.

- A namespace is found by the `ns` of the sources that git sees in the project, at their top level, in whatever folder of
  sources they lie. `-` and `_` count as one. Of several files that declare one, it is the one that shares the most leading
  folders with the file that imports, then the first by its path. A namespace that none declares is another library's, and is left out.
- What `:require`, `:use`, `:require-macros` and `:use-macros` name in `ns`, and what `(require '...)` and `(use '...)` name, is a
  namespace, with `:as-alias` too. After a prefix, `[groceries [order :as order] basket]`, each name is one import.
- A symbol that holds a dot counts anywhere else: `groceries.order/pay` without a `require`, `#'groceries.order/pay`, one that is quoted, or
  in the body of a macro. What stands before the slash is the namespace.
- A keyword written with the whole name of a namespace that holds a dot counts, `:groceries.order/paid`, and so do a map
  `#:groceries.order{...}` and a name in `:keys`. `::order/paid` is written with an alias, whose `require` is read.
- A class is a name whose last part begins with a capital, `groceries.order.Payment`, `groceries.order.Payment.` or
  `groceries.order.Payment/create`, and each of those that `(:import (groceries.order Payment Order))` or `(import ...)` names.
  It leads to the source in Java whose path ends with its name, where git sees one, else to the namespace before its last part. What follows a `$` is left out.
- Every branch of a reader conditional is read, as if it stood in the place of the conditional.

What stands in `(comment ...)` or after `#_` is no import. A method of the project that is named `comment` or `import` is
code, and is read: `(comment [this text] ...)` within another form is taken for one, as long as no name in the vector holds a dot. So is what a function
named `import` is given.

**Not read**, in any language:

- a name that another file passes on: an import is judged by where it leads first;
- imports made as the program runs (`importlib`), or by text (`include!`, `#[path = "..."]`);
- a path that begins with a name already in scope, such as that of a child module, `basket::Basket`;
- in Python, an attribute reached through a module that was imported, `groceries.order.Payment` after
  `import groceries.basket`;
- crates and packages of their own: one crate per concept is not known to the walls;
- in Clojure, a name that a namespace passes on, `(def pay order/pay)`, a file loaded by its path, `(load "order/session")`, and a name made
  from a text, `(symbol "groceries.order" "pay")`;
- in Clojure, a keyword or a symbol whose namespace has one word, `:order/paid` or `order/pay`: nothing tells it from an alias or
  from a plain key;
- in Clojure, what a function of the project that is named `comment` is given;
- in Clojure, a namespace that git does not see, such as a generated one, and a class to which `gen-class` gives another
  name than that of its namespace;
- the imports of a source in Java, a module of JavaScript required by a string, and files of EDN.

Of a file that does not parse, what can be read is. A path in a comment or in a string is none, and neither
is `pub(in crate::order)`, which imports nothing.

## What a crossing says

One line for all the imports that lead from one place to another across a wall, with where such a thing belongs instead:

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

Where several lead from the one place to the other, the line gives their number, then each of them; one that stands
twice on a line of a file is named once. The file and the line stand before an import where they are not those of the one
before, and the line alone, `:7`, where the file is the same:

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

The lines that share an advice on where such a thing belongs stand together, and the first of them bears it: a line
without one, as this one, takes that of the nearest line above it that has one. Otherwise the lines come in the order of
their first import. The advice goes by where the import leads:

| The import leads | Where the thing belongs |
|---|---|
| from a concept to another | a reaction, in the synchronizations; a name or a value without meaning, in the shared folder; a value with a meaning, where it is, a synchronization handing it over |
| to the synchronizations | what takes part in a reaction, in the synchronizations, which hand the concept what it needs |
| from the shared folder to a concept | what needs the concept's meaning, in the concept's folder, or in the synchronizations if it is a reaction |
| to what the root holds | where it lies, when the root only passes it on, and the walls stand there too; else in the concept whose meaning it has, in the shared folder if it has none, in the synchronizations if it is a reaction |

## What will cross a wall

A folder that holds a `CONCEPT.proposed.md` and no `CONCEPT.md` is that of a concept once the owner accepts it. An
import that crosses nothing today, and will cross a wall then, gives a note, and fails nothing. The note names the
concept to be accepted, or says `both` where neither of the two is yet:

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

The rest of the note is that of a crossing, with one line for several imports too, and the advice once for the notes as it
is for the errors. It is time to move the code before the acceptance, which would
otherwise make the check fail.

## Code beside its folder

This is the case of Rust and of Python alone: in Clojure, such a file [lies in the folder already](#where-a-file-lies).

In an existing project, a concept's code often lies beside its folder at first: `src/order.rs` beside
`src/order/`, which holds the `CONCEPT.md`. Such a file lies elsewhere until its owner moves it. Nothing that
it imports crosses, nor does an import that leads to it, and it gives one note:

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

The number is counted as if every concept's code already lay in its folder. In Python, `order.py` beside
`order/` is the same case for as long as `order/` holds no `__init__.py`: Python itself then loads `order.py`. A
`syncs.rs` or a `shared.rs` beside its folder gives the same note.

Code beside the folder of a concept that is only proposed gives no note yet. The owner's acceptance brings the
note, and makes nothing fail, since such code still lies elsewhere.

So a flat project comes under its walls one concept at a time.

## The counts

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

The files are the sources in Rust, in Python and in Clojure that git sees below the folders of the settings,
`concepts`, `syncs` and `shared`, or [beside one of them](#code-beside-its-folder), as `src/syncs.rs` is. The imports
are those that lead inside the project. The last number is that of the files that lie elsewhere: neither in a concept's
folder, nor in the synchronizations' or the shared one. Three of them at most are named; of more, whose code waits to be moved,
the number alone is given.

## The walls on a server without four-loops

`check` applies the walls by itself. For a server that has no four-loops, `four-loops page` also writes them as contracts of
import-linter, for a project in Python, in `.four-loops/walls/import-linter.ini`. Its first line gives the command, from the
project's root: `lint-imports .four-loops/walls/import-linter.ini`, after `PYTHONPATH=src` where the packages lie in `src/`.

The file is written once there is a concept, when it would hold a contract, that is when the folder of a concept, or the
shared one, holds an `__init__.py`. Elsewhere nothing is written, and a file that is there stays.

import-linter sees less than `check`, which is the judge. It does not see a folder without an `__init__.py`, nor an import
that is found from the project's root alone, `src.groceries.order`, and refuses a contract between a concept and one whose folder
lies in its own. A concept whose code still lies beside its folder is forbidden to nobody there either.

## Out of step

`four-loops check` compares that file with what `four-loops page` would write, and a difference is a note, which fails
nothing. `four-loops page` writes the file again, and so does each acceptance, but not through a link, which the note then
names. Until then, the server judges by the former walls or, once a package has another name, fails without a word of
four-loops.
