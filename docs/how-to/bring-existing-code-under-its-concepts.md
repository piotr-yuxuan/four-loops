# Bring existing code under its concepts, one at a time

Your project had code before it had concepts. This guide moves the code of one concept into its folder,
then that of the next, with a commit after each and a program that works all along. You need the
entries first: run `four-loops init rust` or `four-loops init python` at the project's root, which leaves your code as
it is, [find the project's concepts](find-a-projects-concepts.md), and accept them.

If your project keeps its ideas in one folder, its use cases in another and its files or its database in a third, begin with
[In a project cut into layers](in-a-project-cut-into-layers.md), which says where the concepts' folders go there.

The example is a small crate in Rust, `photos`, with three flat files. Two concepts were found in it:
*Importing* brings in the pictures of a folder, and *Run* carries out a piece of work and says how it
ended. The folders hold their entries, and the code still lies beside them:

```text
src/main.rs
src/importing.rs
src/importing/CONCEPT.md
src/run.rs
src/run/CONCEPT.md
```

This is a sound state to be in. Rust reads `src/run.rs` as it always did, and nothing crosses a wall
yet, because no code lies behind one.

It is different where a folder already holds parts of its module, such as `src/run/parts.rs` beside `src/run.rs`. Those
parts are behind the wall of *Run* as soon as the entry is there. An import that leads from them into another concept's
folder, or to what `main.rs` holds, fails the check: mend it first.

## Choose the first concept

```console
$ four-loops check
note: wall: src/importing.rs: the code of importing is not in its folder yet: 2 of its imports will cross a wall once it is src/importing/mod.rs
note: wall: src/run.rs: the code of run is not in its folder yet: 0 of its imports will cross a wall once it is src/run/mod.rs
...
passed; nothing awaits the owner
```

There is one note for each file that waits, with the number of imports that you will have to mend when
it moves. Begin with the smallest number: here, *Run*.

A file that holds several ideas has first to be split, each idea in a file named after its concept's
folder. Code that belongs to no concept, such as `main.rs`, stays where it is.

## Move it

Move the file with git, so that its history follows. No import of it has to change, since `crate::run` still leads
there, and nor has its text, but for a path that it gives as text, such as `include_str!("../tests/a.sql")`: that one leads
from the file's folder. Another file may name this one so too, often in a test. So build the tests as well:

```console
$ git mv src/run.rs src/run/mod.rs
$ cargo check --all-targets
```

Now check:

```console
$ four-loops check
note: wall: src/importing.rs: the code of importing is not in its folder yet: 2 of its imports will cross a wall once it is src/importing/mod.rs
...
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/importing.rs, src/main.rs
passed; nothing awaits the owner
```

`src/importing.rs` still imports *Run*, and that is no error yet: it lies in no concept's folder. Run
your tests, and commit:

```console
$ git add -A src
$ git commit -m "Move the code of Run into its folder"
```

You may stop here for today, or for a month. *Run* is behind its wall, and the rest works as before.

## Move the next one, and mend what crosses

```console
$ git mv src/importing.rs src/importing/mod.rs
$ four-loops check
error: wall: src/importing/mod.rs:5: 2 imports cross the wall between importing and run: `crate::run::Outcome`, `crate::run::Run`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

These are the two that the note had promised. *Importing* started a run by itself, and wrote out its
outcome. Both are for the synchronizations: [Mend an import that crosses a
wall](mend-an-import-that-crosses-a-wall.md) treats these very two. When they are mended, the tree is:

```text
src/main.rs
src/importing/CONCEPT.md
src/importing/mod.rs
src/run/CONCEPT.md
src/run/mod.rs
src/syncs/import_is_a_run.rs
src/syncs/last_import.rs
src/syncs/mod.rs
```

```console
$ four-loops check
...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

With two crossings, put the move and the mending in one commit, so that each commit passes the check. With more, put the
file back with git, mend them while it still lies beside its folder, in commits of their own, and move it last, in a
commit that changes nothing else. Nothing fails in the meantime, and the number in the note goes down. The file's
history is safe too: git follows a file that moved only while about half of it stays the same.

The number counts what the file imports, and not what imports it. A concept that has moved may import one that still lies
beside its folder, and the check says nothing of it until that one moves too. So look in the folder that you have
finished for each `crate::` that leads to another concept.

## Know when you are done

No note about a folder is left, and the last number of the line `walls:` counts only what belongs to
no concept, here `main.rs`. If that number stays high, look at the files that it counts: there may be an
idea among them that has no entry.

## In Python

The order is the same. `src/photos/run.py` waits beside `src/photos/run/`, and moves in as its
`__init__.py`:

```console
$ git mv src/photos/run.py src/photos/run/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

`four-loops page` puts the new folder behind its wall in [the file that a server may
read](run-the-check-in-ci.md#check-the-walls-in-ci-without-four-loops). Commit it with the move: `git add -A src .four-loops`.

Then add one dot to each relative import of the file, since it now lies one folder deeper: `from .config import LIMIT`
becomes `from ..config import LIMIT`, and `from . import config` becomes `from .. import config`. An absolute import, such
as `from photos.config import LIMIT`, stays as it is, and so does every import of `photos.run`.

Until the move, do not put an `__init__.py` in `src/photos/run/`: Python would load that folder in place of
`run.py`.
