# Mend an import that crosses a wall

No concept's folder may import another's. When one does, `four-loops check` fails and names the import.
This guide mends it. There are three cases, by what was imported: a reaction, a name, or a value with a
meaning.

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

One function or two may go so. If most of the concept would have to, stop, and ask the owner: the edge between the two
concepts is in the wrong place, and no move of code mends that.

## Check again

In Python, a new folder that holds code, such as `shared/` with its first file, changes the walls' configuration.
`four-loops page` writes it again:

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder
passed
```

Commit that file with the code.

In Rust the configuration is another file, `.four-loops/walls/ast-grep.yml`. It changes when the code of a concept moves
into its folder, and not for a new file in `syncs/` or in `shared/`. So after such a mending there may be nothing to
write, and `four-loops page` says so:

```console
$ four-loops page
Everything is in step with the entries: nothing is written.
```

## See also

- [The walls between concepts](../reference/walls.md): which imports are read, and which are not.
- [How the parts work together](../explanation/how-the-parts-work-together.md): why reactions have a
  folder of their own.
