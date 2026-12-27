# Mend an import that crosses a wall

At the end of this guide `four-loops check` finds no import from one concept's folder into another's, and each thing that was
imported lies where it belongs. You need it when the check fails with a line `error: wall:`. When a note counts the imports that
*will* cross a wall, begin with [bring existing code under its concepts](bring-existing-code-under-its-concepts.md), which says when
to mend them.

The example is a small program that imports folders of pictures and puts them in albums. It has three
concepts: *Importing*; *Album*; and *Run*, which carries out a piece of work and says how it ended.
Each mending is shown in Python, and folded under it in Rust.

## See what crosses

Run the check. It names each import, and the two concepts:

```console
$ four-loops check
error: wall: src/photos/album/album.py:3: `photos.importing.picture_id.picture_id` crosses the wall between album and importing. A reaction of one to the other belongs in src/photos/syncs/; a name or a value without meaning, in src/photos/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/photos/importing/screen.py:3: 2 imports cross the wall between importing and run: `photos.run.outcome.Outcome`, src/photos/importing/session.py:5 `photos.run.runs`.
...
failed: 2 errors
```

Of each import, ask what it brings in:

```mermaid
flowchart TD
  I{"Does it make something happen there, when this happens here?"}
  I -->|"yes"| R["A reaction: a synchronization makes the call"]
  I -->|"no"| N{"Does it mean the same everywhere?"}
  N -->|"yes"| H["A name, a path or an identity, or what computes one: it moves to the shared folder"]
  N -->|"no"| M{"Do most functions of this concept need it?"}
  M -->|"no"| V["A value with a meaning: it stays, and a synchronization hands it over"]
  M -->|"yes"| O["Move nothing: the owner decides on the edge"]
```

In the example, `runs` is [a reaction](#a-reaction), `picture_id` [a name](#a-name) and `Outcome` [a value with a
meaning](#a-value-with-a-meaning). An import that stands in a test has [a section of its own](#a-test).

## A reaction

Move the call to a synchronization, a file that may import both concepts:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="The folders of Importing and Run may not import each other. A synchronization, import_is_a_run, lies in a folder of its own and may import both." src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

Here *Importing* starts a run, and ends it:

```python
# src/photos/importing/session.py
from photos.run import runs


def bring_in(folder: Path) -> None:
    run = runs.start(f"import {folder}")
    left_out = [f"{file.name}: empty" for file in sorted(folder.iterdir()) if not file.read_bytes()]
    if left_out:
        runs.finish(run, "failed", reasons=left_out)
    else:
        runs.finish(run, "done")
```

Say it in one sentence: *an import is a piece of work, so it is carried out as a run*. That sentence
belongs to neither concept. It gets a file of its own among the synchronizations, named after it. Leave
to *Importing* what it alone knows, which files were left out, and move the rest:

```python
# src/photos/importing/session.py
def bring_in(folder: Path) -> list[str]:
    """Adds the pictures of the folder, and says which files were left out, each with the reason."""
    return [f"{file.name}: empty" for file in sorted(folder.iterdir()) if not file.read_bytes()]
```

```python
# src/photos/syncs/import_is_a_run.py
from photos.importing import session
from photos.run import runs


def import_pictures(folder: Path) -> None:
    run = runs.start(f"import {folder}")
    left_out = session.bring_in(folder)
    if left_out:
        runs.finish(run, "failed", reasons=left_out)
    else:
        runs.finish(run, "done")
```

Whoever called `bring_in`, the command line for instance, now calls `import_pictures`.

<details><summary>A reaction in Rust</summary>

The import was `use crate::run::Run;`. `bring_in` returns a `Vec<String>`, and the rest moves:

```rust
// src/syncs/import_is_a_run.rs
use std::path::Path;

use crate::importing;
use crate::run::Run;

pub fn import_pictures(folder: &Path) -> Run {
    let mut run = Run::start(format!("import {}", folder.display()));
    run.finish(importing::bring_in(folder));
    run
}
```

Here `finish` takes the list of reasons, and the run has failed when there are any. If yours takes an `Outcome`, choose it
in this file, as the one in Python does: `Outcome::Done` when the list is empty, `Outcome::Failed` with the list
otherwise. If this is the first synchronization, declare it too: `mod syncs;` in the crate's root, and
`pub mod import_is_a_run;` in `src/syncs/mod.rs`.

</details>

## A name

Move its file to the shared folder, and import it from there. *Album* keeps the identity of each picture, and *Importing* had
written the function that computes it:

```python
# src/photos/album/album.py
from photos.importing.picture_id import picture_id
```

Does one need to know what an import is, to understand it? No. The same picture has the same identity,
wherever its copies lie. So it is no more *Importing*'s than *Album*'s:

```console
$ git mv src/photos/importing/picture_id.py src/photos/shared/picture_id.py
```

```python
# src/photos/album/album.py
from photos.shared.picture_id import picture_id
```

Take care that nothing with a meaning slips in with it. If you would have to look in an entry to explain
a value, it is not for the shared folder.

<details><summary>A name in Rust</summary>

`use crate::importing::PictureId;` becomes, once the type is in `src/shared/picture_id.rs`:

```rust
// src/album/mod.rs
use crate::shared::picture_id::PictureId;
```

If it is the first file there, declare the two modules: `mod shared;` in the crate's root, and `pub mod picture_id;` in
`src/shared/mod.rs`.

</details>

## A value with a meaning

Leave the value where it is. Have this concept ask for a plain text, a number or a list, and a synchronization hand it over.
*Importing* shows one line about an import, with the way in which it ended:

```python
# src/photos/importing/screen.py
from photos.run.outcome import Outcome


def line(folder: str, outcome: Outcome) -> str:
    return f"The import of {folder}: {outcome.ending}"
```

`Outcome` means something: a piece of work is done, failed or interrupted, and *Run* alone decides
which. In the shared folder, it would belong to nobody. Copied into *Importing* under another name, it
would be a second answer to the same question. *Importing* uses its text alone, so it asks for that:

```python
# src/photos/importing/screen.py
def line(folder: str, ending: str) -> str:
    return f"The import of {folder}: {ending}"
```

```python
# src/photos/syncs/last_import.py: the last import is shown with the way in which its run ended.
from photos.importing import screen
from photos.run import runs


def last_import() -> str:
    run = runs.last("import ")
    if run is None:
        return "Nothing has been imported yet."
    ending = run.outcome.ending if run.outcome else "not ended"
    return screen.line(run.work.removeprefix("import "), ending)
```

- **If one function or two need so much of the value that no plain text or number will do**, they are
  probably in the wrong folder. Move them whole into the synchronizations.
- **If most of the concept would have to move so**, no move of code mends that: see [the last
  case](#a-type-that-most-of-a-concept-takes).

<details><summary>A value with a meaning in Rust</summary>

`use crate::run::Outcome;` goes in the same way. `line` takes `ending: &str`, and *Run*, which
knows its outcomes, says how each is written, by an `impl Display for Outcome`:

```rust
// src/syncs/last_import.rs
use crate::importing;
use crate::run::Run;

pub fn last_import(folder: &str, run: &Run) -> String {
    let ending = run.outcome.as_ref().map_or("not ended".to_string(), |outcome| outcome.to_string());
    importing::line(folder, &ending)
}
```

</details>

## A test

Test code counts as any other. Ask what the test needs of the other concept:

- **A helper that knows no concept**, such as one that writes a scratch folder: move it to the shared folder, in Rust under
  `#[cfg(test)]`.
- **A value of the other concept, to try this one with**: since the mending above, this concept takes a plain text, a
  number or a list. Write that value in the test.
- **Both concepts at work**: then it tests what ties them. Move it to the project's `tests/` or, in Rust, to the foot of
  that synchronization's file.

## A type that most of a concept takes

Move nothing, and put the edge to the owner. *Importing* takes the `Outcome` of a run in one function. Suppose that *Report* took it
in nine functions out of ten: handing over a text nine times would only hide that *Report* is about runs.

To see this, count the functions that name the type in what they take or give, and give the owner that count. The number of imports
does not tell, since one `use` may stand above seventeen lines that need it.

There are three ways out, and each changes what a concept means:

- **The two are one concept**, and their folders become one.
- **The type is what the first concept is about**, and the edge between them moves: the type, or the functions, change sides.
- **The first concept does its work on anything of a certain kind**, and its entry says so under *Generic over*. It then takes any
  such thing, and a synchronization gives it runs.

Never move a type with a meaning to the shared folder to be rid of the errors. The check would pass, and the concept that
owned it would be an entry without code.

## Check again

Run the check. In Python, run `four-loops page` before it where a new folder holds code, such as `shared/` with its first file: that
changes the walls' configuration, which the check notes until it is written again.

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; nothing awaits the owner
```

Commit that file with the code.

## See also

- [The walls between concepts](../reference/walls.md): which imports are read, and which are not.
- [How the parts work together](../why/how-the-parts-work-together.md): why reactions have a
  folder of their own.
