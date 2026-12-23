# Mend an import that crosses a wall

No concept's folder may import another's. When one does, `four-loops check` fails and names the import.
This guide mends it. There are three cases, by what was imported: a reaction, a name, or a value with a
meaning. Two more are told after them: an import that stands in [a test](#a-test), and [a type that most of a concept
takes](#a-type-that-most-of-a-concept-takes).

The example is a small program that imports folders of pictures and puts them in albums. It has three
concepts: *Importing*; *Album*; and *Run*, which carries out a piece of work and says how it ended.
Each mending is shown in Python, then in Rust.

## See what crosses

```console
$ four-loops check
error: wall: src/photos/album/album.py:3: `photos.importing.picture_id.picture_id` crosses the wall between album and importing. If this is a reaction of one to the other, it belongs in src/photos/syncs/; if it is a name or a value without meaning, in src/photos/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/photos/importing/screen.py:3: `photos.run.outcome.Outcome` crosses the wall between importing and run. ...
error: wall: src/photos/importing/session.py:5: `photos.run.runs` crosses the wall between importing and run. ...
...
failed: 3 errors
```

Of each import, ask what it brings in:

| It brings in | Example | Go to |
|---|---|---|
| something to call: when this happens here, that happens there | `runs` | [a reaction](#a-reaction) |
| a name, a path, an identity, which means the same everywhere | `picture_id` | [a name](#a-name) |
| a value that only one concept can explain | `Outcome` | [a value with a meaning](#a-value-with-a-meaning) |

## A reaction

*Importing* starts a run, and ends it:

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

In Rust the import was `use crate::run::Run;`, and the mending is the same. `bring_in` returns a
`Vec<String>`, and the rest moves:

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

Whoever called `bring_in`, the command line for instance, now calls `import_pictures`.

## A name

*Album* keeps the identity of each picture, and *Importing* had written the function that computes it:

```python
# src/photos/album/album.py
from photos.importing.picture_id import picture_id
```

Does one need to know what an import is, to understand it? No. The same picture has the same identity,
wherever its copies lie. So it is no more *Importing*'s than *Album*'s. Move its file to the shared
folder, and import it from there:

```console
$ git mv src/photos/importing/picture_id.py src/photos/shared/picture_id.py
```

```python
# src/photos/album/album.py
from photos.shared.picture_id import picture_id
```

In Rust, `use crate::importing::PictureId;` becomes, once the type is in `src/shared/picture_id.rs`:

```rust
// src/album/mod.rs
use crate::shared::picture_id::PictureId;
```

If it is the first file there, declare the two modules: `mod shared;` in the crate's root, and `pub mod picture_id;` in
`src/shared/mod.rs`.

Take care that nothing with a meaning slips in with it. If you would have to look in an entry to explain
a value, it is not for the shared folder.

## A value with a meaning

*Importing* shows one line about an import, with the way in which it ended:

```python
# src/photos/importing/screen.py
from photos.run.outcome import Outcome


def line(folder: str, outcome: Outcome) -> str:
    return f"The import of {folder}: {outcome.ending}"
```

`Outcome` means something: a piece of work is done, failed or interrupted, and *Run* alone decides
which. In the shared folder, it would belong to nobody. Copied into *Importing* under another name, it
would be a second answer to the same question. So it stays where it is. *Importing* asks for a plain
text, which is all that it uses, and a synchronization hands it over:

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

In Rust, `use crate::run::Outcome;` goes in the same way. `line` takes `ending: &str`, and *Run*, which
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

If the concept needs so much of the other's value that no plain text or number will do, the function is
probably in the wrong folder. Move it whole into the synchronizations.

One function or two may go so. If most of the concept would have to, no move of code mends that: see [the last
case](#a-type-that-most-of-a-concept-takes).

## A test

Test code counts as any other. Ask what the test needs of the other concept:

- **a helper that knows no concept**, such as one that writes a scratch folder: move it to the shared folder, in Rust under
  `#[cfg(test)]`;
- **a value of the other concept, to try this one with**: since the mending above, this concept takes a plain text, a
  number or a list. Write that value in the test;
- **both concepts at work**: then it tests what ties them. Move it to the project's `tests/` or, in Rust, to the foot of
  that synchronization's file.

## A type that most of a concept takes

*Importing* takes the `Outcome` of a run in one function. Suppose that *Report* took it in nine functions out of ten. Handing
over a text nine times would only hide that *Report* is about runs.

Do not count imports to see this, since one `use` may stand above seventeen lines that need it. Count the functions that
name the type in what they take or give. Where they are most of the concept, stop, move nothing, and put the edge to the
owner, with that count. There are three ways out, and each changes what a concept means:

- the two are one concept, and their folders become one;
- the type is what the first concept is about, and the edge between them moves: the type, or the functions, change sides;
- the first concept does its work on anything of a certain kind, and its entry says so under *Generic over*. It then takes any
  such thing, and a synchronization gives it runs.

Never move a type with a meaning to the shared folder to be rid of the errors. The check would pass, and the concept that
owned it would be an entry without code.

## Check again

In Python, a new folder that holds code, such as `shared/` with its first file, changes the walls' configuration,
and the check notes it until `four-loops page` writes it again:

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder
passed
```

Commit that file with the code.

## See also

- [The walls between concepts](../reference/walls.md): which imports are read, and which are not.
- [How the parts work together](../explanation/how-the-parts-work-together.md): why reactions have a
  folder of their own.
