# The walls between concepts

Each concept has one folder, and no concept's folder imports another's. The walls are that rule, applied
to the imports of the project's sources in Rust (`.rs`) and in Python (`.py`) by `four-loops check`.

## Where a file lies

[The settings](settings.md) name the folder of the synchronizations and that of the shared values. A
concept's folder is one that holds a `CONCEPT.md`. A file lies in one place, the first of these that fits:

1. the nearest concept's folder above it;
2. the synchronizations' folder;
3. the shared folder;
4. elsewhere.

So where `src/photos/` and `src/photos/album/` are both concepts' folders, `src/photos/album/page.rs`
lies in *album*, and an import between the two crosses a wall, in either direction. Around a concept that is only
proposed no wall stands yet, and the check [tells of those to come](#what-will-cross-a-wall).

## What may import what

| A file in | another concept | the synchronizations | the shared folder | elsewhere | what the root holds |
|---|---|---|---|---|---|
| a concept's folder | crosses | crosses | may | may | crosses |
| the shared folder | crosses | crosses | may | may | crosses |
| the synchronizations | may | may | may | may | may |
| elsewhere, such as `main.rs` | may | may | may | may | may |

**The root** is the `lib.rs` or the `main.rs` of a crate, or the `__init__.py` of the topmost package.
What it holds itself, its own or passed on, is reached by `crate::Outcome` or `from photos import Outcome`.
The root as a whole counts too, since everything else comes in through it: `use crate::*`,
`use crate as root`, `extern crate self as root`, `import photos`, `from photos import *`.

Test code counts as any other.

## What is read

**In Rust**: the paths that begin with `crate`, `self` or `super`, in the trees of `use`, in types and
expressions, and among the tokens of a macro, `$crate` included; and `extern crate self as <name>`.

- The crate's root is in the nearest folder above the file that holds a `lib.rs` or a `main.rs`. A file with
  none above it is in no crate, and has no import.
- A path is followed through the files, `name.rs` or `name/mod.rs`, as deep as its names go. It leads to
  the last file found: `crate::run::session::Session` to `src/run/session.rs`. A path that leads to no file
  names what the root holds.
- A module written in the file with its body, such as `mod tests { ... }`, is one more step for `super`, among the tokens
  of a macro too.
- Each name that a tree of `use` brings in is one import, at the line where that name begins.

**In Python**: `import` and `from ... import`, wherever they stand, relative ones and those under
`TYPE_CHECKING` included.

- Absolute imports are found from the nearest `src/` above the file that holds no `__init__.py`; where there
  is none, from the folder above the topmost package that the file is in. One whose first name is not found there is
  found from the project's root, as in `from src.photos.run import Outcome`; one whose first name is not there either is
  another library's, and is left out.
- A module leads to its `__init__.py`, else to its file, else to its folder, which may do without an
  `__init__.py`.
- What stands after `import`, or between `from` and `import`, is a module. One that git does not see, such as a
  `_version.py` that is generated or a compiled `.so`, lies where its path says. A name after `from photos import` that
  is no module seen by git is one that `photos` holds.

**Not read**, in either language:

- a name that another file passes on: an import is judged by where it leads first;
- imports made as the program runs (`importlib`), or by text (`include!`, `#[path = "..."]`);
- a path that begins with a name already in scope, such as that of a child module, `album::Album`;
- in Python, an attribute reached through a module that was imported, `gallery.run.Outcome` after
  `import gallery.importing`;
- crates and packages of their own: one crate per concept is not known to the walls.

Of a file that does not parse, what can be read is. A path in a comment or in a string is none, and neither
is `pub(in crate::run)`, which imports nothing.

## What a crossing says

One line for each import that crosses, with where the thing belongs instead:

```text
src/importing/session.rs:3: `crate::run::Outcome` crosses the wall between importing and run. If this is a reaction of one to the other, it belongs in src/syncs/; if it is a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

| The import leads | Where the thing belongs |
|---|---|
| from a concept to another | a reaction, in the synchronizations; a name or a value without meaning, in the shared folder; a value with a meaning, where it is, a synchronization handing it over |
| to the synchronizations | what takes part in a reaction, in the synchronizations, which hand the concept what it needs |
| from the shared folder to a concept | what needs the concept's meaning, in the concept's folder, or in the synchronizations if it is a reaction |
| to what the root holds | in the concept whose meaning it has, in the shared folder if it has none, in the synchronizations if it is a reaction |

## What will cross a wall

A folder that holds a `CONCEPT.proposed.md` and no `CONCEPT.md` is that of a concept once the owner accepts it. An
import that crosses nothing today, and will cross a wall then, gives a note, and fails nothing. The note names the
concept to be accepted, or says `them` where neither of the two is yet:

```text
src/queue/mod.rs:3: `crate::loan::Loans` will cross the wall between queue and loan once the owner accepts them. If this is a reaction of one to the other, it belongs in src/syncs/; if it is a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

The rest of the note is that of a crossing. It is time to move the code before the acceptance, which would
otherwise make the check fail.

## Code beside its folder

In an existing project, a concept's code often lies beside its folder at first: `src/run.rs` beside
`src/run/`, which holds the `CONCEPT.md`. Such a file lies elsewhere until its owner moves it. Nothing that
it imports crosses, nor does an import that leads to it, and it gives one note:

```text
src/run.rs: the code of run is not in its folder yet: 3 of its imports will cross a wall once it is src/run/mod.rs
```

The number is counted as if every concept's code already lay in its folder. In Python, `run.py` beside
`run/` is the same case for as long as `run/` holds no `__init__.py`: Python itself then loads `run.py`. A
`syncs.rs` or a `shared.rs` beside its folder gives the same note.

Code beside the folder of a concept that is only proposed gives no note yet. The owner's acceptance brings the
note, and makes nothing fail, since such code still lies elsewhere.

So a flat project comes under its walls one concept at a time.

## The counts

```text
14 files and 31 imports read, 9 files in no concept's folder
```

The files are the sources in Rust and in Python that git sees below the folders of the settings,
`concepts`, `syncs` and `shared`. The imports are those that lead inside the project. The last number is
that of the files that lie elsewhere: neither in a concept's folder, nor in the synchronizations' or the
shared one.

## The walls in an editor and in CI

`check` applies the walls by itself. For the tools that a project already runs, `four-loops page` also
writes the same rule in two files, whose first line gives the command:

| File | For | Command, from the project's root |
|---|---|---|
| `.four-loops/walls/ast-grep.yml` | Rust | `ast-grep scan --rule .four-loops/walls/ast-grep.yml` |
| `.four-loops/walls/import-linter.ini` | Python | `lint-imports .four-loops/walls/import-linter.ini`, after `PYTHONPATH=src` where the packages lie in `src/` |

Each is written when it would hold a rule: for Rust, when the concepts' folders are in a crate; for Python,
when the folder of a concept, or the shared one, holds an `__init__.py`. One that four-loops wrote and that
would hold no rule any more is out of step, and `four-loops page` removes it; a file of that name without
the head that four-loops writes is left alone.

Run ast-grep from the project's root and without an absolute path: from another folder, it finds nothing
and passes. For an editor, `ruleDirs: [.four-loops/walls]` in the project's `sgconfig.yml` names the same
file.

Where the tools see less than `check`, `check` is the judge:

- **ast-grep** reads one file at a time. It does not see what the crate's root holds, nor a tree of `use`
  among the tokens of a macro. It cannot count modules either: by `super`, it takes for a concept a
  submodule of that name, `super::run::start()`, or another item of that name in a `use`, `use super::run`.
  It leaves alone a call of the file's own `super::run()`, and what a module written in the file, such as
  `mod tests`, brings in from that file by one `super` in a `use`.
- **import-linter** does not see a folder without an `__init__.py`, nor an import that is found from the project's root
  alone, `src.photos.run`, and refuses a contract between a concept and one whose folder lies in its own.

A concept whose code still lies beside its folder is forbidden to nobody in these files either.

## Out of step

`four-loops check` compares each file with what `four-loops page` would write. The head of a file names the
concepts' folders from which it was written, and the file must be exactly what these folders give. When it
is, and lacks only the folders of concepts that await the owner, or has too many of them, it awaits the owner
and fails nothing. A folder that holds no entry any more counts as one of these while some concept that the
owner accepted is gone, since what they accepted does not say in which folder it was.

Out of step in anything else is an error, which `four-loops page` mends, but for a file that is a link or
lies in a folder that is one: it then [writes nothing](commands.md#page), and names the link.
