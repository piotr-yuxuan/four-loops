# Bring existing code under its concepts, one at a time

At the end of this guide the code of each concept lies in its folder, behind its walls, and the program has worked after each commit
on the way. You need it when your project had code before it had concepts.

Two things come before it:

- **The entries are there, and you have accepted them**: [find the project's concepts](find-a-projects-concepts.md).
- **The concepts' folders lie where your project's own rules allow them.** If it keeps its ideas in one folder, its use cases in
  another and its files or its database in a third, begin with [In a project cut into layers](in-a-project-cut-into-layers.md).

The example is a small crate in Rust, `groceries`, with three flat files. Two concepts were found in it:
*Basket* holds what somebody is about to buy, and *Order* settles what they bought and what paid for
it. The folders hold their entries, and the code still lies beside them:

```text
src/main.rs
src/basket.rs
src/basket/CONCEPT.md
src/order.rs
src/order/CONCEPT.md
```

This is a sound state to be in. Rust reads `src/order.rs` as it always did, and nothing crosses a wall
yet, because no code lies behind one. In Python the order is the same, and [a section at the end](#in-python) says what differs. In Clojure
nothing has to move, and [the walls hold at once](#in-clojure).

You take one file at a time, and stop when you like:

```mermaid
flowchart TD
  N["The check gives a note for each file that waits"] --> S["Take the file with the smallest number"]
  S --> H{"How many imports will cross a wall?"}
  H -->|"none"| M["Move it"]
  H -->|"one or two"| B["Move it, and mend them in the same commit"]
  H -->|"more"| F["Mend them first, then move it"]
  M --> C["Check, test, commit"]
  B --> C
  F --> C
  C -->|"another file waits"| S
```

## Choose the first concept

Run the check. It gives one note for each file that waits, with the number of imports that you will have to mend when it moves:

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
...
passed; nothing awaits the owner
```

Begin with the smallest number: here, *Order*.

- **A file that holds several ideas has first to be split**, each idea in a file named after its concept's folder.
- **Code that belongs to no concept stays where it is**, such as `main.rs`.

<details><summary>The check fails before anything has moved</summary>

A folder may already hold parts of its module, such as `src/order/parts.rs` beside `src/order.rs`. Those
parts are behind the wall of *Order* as soon as the entry is there. An import that leads from them into another concept's
folder, or to what `main.rs` holds, fails the check: mend it first.

</details>

## Move it

Move the file with git, so that its history follows, and build the tests as well:

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo check --all-targets
```

No import of it has to change, since `crate::order` still leads there. A path that the file gives as text does, such as
`include_str!("../tests/a.sql")`, which leads from the file's folder. Another file may name this one so too, often in a test.

Now check:

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
...
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
```

`src/basket.rs` still imports *Order*, and that is no error yet: it lies in no concept's folder. Run
your tests, and commit:

```console
$ git add -A src
$ git commit -m "Move the code of Order into its folder"
```

You may stop here for today, or for a month. *Order* is behind its wall, and the rest works as before.

## Move the next one, and mend what crosses

Move the file that has the next smallest number, and check:

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

These are the two that the note had promised. *Basket* paid for an order by itself, and wrote out its
payment. Both are for the synchronizations: [Mend an import that crosses a
wall](mend-an-import-that-crosses-a-wall.md) treats these very two. When they are mended, the tree is:

```text
src/main.rs
src/basket/CONCEPT.md
src/basket/mod.rs
src/order/CONCEPT.md
src/order/mod.rs
src/syncs/mod.rs
src/syncs/paying_for_it.rs
src/syncs/receipt.rs
```

```console
$ four-loops check
...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

Commit by the number of crossings:

- **With one or two, put the move and the mending in one commit**, so that each commit passes the check.
- **With more, put the file back with git, and mend them while it still lies beside its folder**, in commits of their own. Move it
  last, in a commit that changes nothing else. Nothing fails in the meantime, and the number in the note goes down. The file's
  history is safe too: git follows a file that moved only while about half of it stays the same.

Then look in the folder that you have finished for each `crate::` that leads to another concept. The number counts what the file
imports, and not what imports it: a concept that has moved may import one that still lies
beside its folder, and the check says nothing of it until that one moves too.

## Know when you are done

You are done when no note about a folder is left, and the last number of the line `walls:` counts only what belongs to
no concept, here `main.rs`. If that number stays high, look at the files that it counts: there may be an
idea among them [that has no entry](add-a-concept.md).

## In Python

Move the file in as the folder's `__init__.py`, then have the walls' configuration written again. `src/groceries/order.py` waited beside
`src/groceries/order/`:

```console
$ git mv src/groceries/order.py src/groceries/order/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

- **Commit the configuration with the move**: `git add -A src .four-loops`. `four-loops page` puts the new folder behind its wall
  in [the file that a server may read](run-the-check-in-ci.md#check-the-walls-in-ci-without-four-loops).
- **Add one dot to each relative import of the file**, since it now lies one folder deeper: `from .config import LIMIT`
  becomes `from ..config import LIMIT`, and `from . import config` becomes `from .. import config`. An absolute import, such
  as `from groceries.config import LIMIT`, stays as it is, and so does every import of `groceries.order`.
- **Until the move, put no `__init__.py` in `src/groceries/order/`**: Python would load that folder in place of `order.py`.

## In Clojure

`src/groceries/order.clj` counts as lying in `src/groceries/order/` already, since the namespace `groceries.order` can be loaded from nowhere else.
The walls hold for it as soon as you accept the entry of *Order*, and no note counts what waits. So here the imports are mended before you accept, and
nothing moves after.

- **Propose the entries, and accept none yet.** The check notes each import that will cross a wall once you accept, and fails nothing.
- **Accept one concept at a time**, once [the imports between it and the concepts accepted before it are mended](mend-an-import-that-crosses-a-wall.md).
- **Move a file only where it lies elsewhere**, such as `src/groceries/util/orders.clj`: into `src/groceries/order/`, with its `ns` and each
  `require` that names it.

## See also

- [The walls between concepts](../reference/walls.md#code-beside-its-folder): how code beside its folder counts.
- [In a project cut into layers](in-a-project-cut-into-layers.md): the same moves, inside one layer.
