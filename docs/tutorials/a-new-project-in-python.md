# A new project in Python

In this lesson you begin a small program that imports pictures. You first say what its two ideas are, in
plain words, and accept them. Then you write the code, and see what happens when one idea strays into the
folder of the other. At the end you have a project whose tests pass, whose words are yours, and in which an
agent can go to work.

It takes about half an hour. You need `git`, `make`, Python 3.11 or later, and `four-loops`, with its Java
and its Alloy ([install four-loops](../how-to/install-four-loops.md)): without these two, the first check below
does not pass. You need no agent today, and no knowledge of four-loops.

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for something
that is left out, or that differs on your machine. Where a file is shown, save it whole, under the path that
stands above it.

## Begin the project

Make a folder with a git repository in it, go there, and ask four-loops for a project in Python:

```console
$ git init -q photos
$ cd photos
$ four-loops init python
created: .claude/agents/careful-reader.md
...
created: tests/test_run.py
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

It names each file that it made. Three places matter today:

- `src/photos/` is the program, with a folder for each of its ideas. There is one so far, `run/`.
- `AGENTS.md` is what a coding agent reads before anything else.
- `four-loops.toml` tells four-loops where to look:

```console
$ cat four-loops.toml
# Where four-loops finds this project's concepts; the paths are from this file.
concepts = "src/photos"
syncs = "src/photos/syncs"
shared = "src/photos/shared"
```

Everything already works. Ask the project to check itself:

```console
$ make check
...
Ran 2 tests in ...

OK
awaiting the owner: acceptance: Run was never accepted
claims: 14 of 14 checks passed in ...
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; 1 awaits the owner: `cd '.../photos' && four-loops accept`
```

The tests ran first, then `four-loops check`. It passed, and it says that one thing awaits the owner. The
owner is you. (The *claims* are sentences that a program has tried to break. You can leave them for another
day, and read then [what a claim is worth](../explanation/what-a-claim-is-worth.md). The *walls* stand between
ideas, and you will run into one below.)

Keep this beginning in git:

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

You now have a project that builds, and one command that says whether it is in order.

## Read an idea, and make it yours

What awaits you is *Run*, the idea that came with the project. four-loops calls such an idea a **concept**,
and the file that says what it means its **entry**. Read this one through:

```console
$ cat src/photos/run/CONCEPT.md
# Run

## Purpose

Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.

## Operational principle

After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended: done,
failed with its reasons, or interrupted. A run ends once.

## State

- For each run: its work, when it started and, once it has ended, its outcome.

## Actions

- start (work): a new run of this work begins.
- finish (run, outcome): the run ends with this outcome.

## Words to use

- run
- outcome

## Words to avoid

- result: say outcome
- job: say run
- status: say outcome, once the run has ended

## What it is not

A schedule of the work to come, nor a record of what the work printed.

## Done here and nowhere else

Deciding how a piece of work ended.
```

There is no code in it, and nothing that only a programmer could judge. The purpose says what a run is for.
The *operational principle* is a short story in which it does its work. The last section says what no other
part of the program may do: decide how a piece of work ended.

Is this an idea that your program needs? It is. To import a folder of pictures is a piece of work, and you
will want to know how it ended. So take it as your own, with `four-loops accept`.

That command fills the screen, and what comes first is not what you have just read. It shows two files. The
first, `CONCEPT.als`, holds the claims: sentences of the entry, each written once more in a language in which a
program, Alloy, can look for a case that makes it false. The second is the entry itself. You need not read the
first one today. What the program found stands above it, *its claims hold*, with the number of sentences that
they quote. The others nobody has tried: they are yours to judge.

Then the command waits at a `>`. By typing `yes` you say that the sentences of the entry are what you mean.
The claims are recorded with them, so that nobody can change either file later without your being asked:

```console
$ four-loops accept

Run, in src/photos/run/ (1 of 1)

As it stands, its claims hold: no case was found against them. They quote 3 of its sentences.
You have not accepted it yet.
This is its whole text.

---- CONCEPT.als, for the solver: you need not read it
-- Run: the sentences of CONCEPT.md, each stated so that it can break.
...
-- "A run ends once."
assert EndsOnce {
...
---- CONCEPT.md
# Run
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes
Accepted: Run.
...
```

The last line that it prints is a command that keeps your acceptance in git. You may paste it. Nothing else
has changed since you last committed, so this does the same, and is shorter:

```console
$ git add -A
$ git commit -q -m "Accept Run"
```

From now on *Run* means what you accepted. If anybody changes a word of it, `check` will tell you. An agent
may propose another text, but [only you accept one](../explanation/why-only-you-accept.md).

## Write an idea of your own

The program has a second idea, and this one nobody has written for you: bringing the pictures of a folder
into your collection. Write its entry by hand, in a new folder. The headings are those that you have just
read.

`src/photos/importing/CONCEPT.md`:

```markdown
# Importing

## Purpose

Bring the pictures of a folder into the collection, each of them once.

## Operational principle

After a folder is imported, the collection holds every picture of that folder. A picture that it held already,
under whatever name, is not there twice. A file that is no picture is left out, and whoever imported the folder
is told which, with the reason.

## State

- The collection: the pictures that it holds.

## Actions

- import (folder): the collection gains each picture of the folder that it did not hold.

## Words to use

- import
- collection
- left out: said of a file that was not imported

## Words to avoid

- scan: say import
- library: say collection
- skipped: say left out

## What it is not

A copy of the folder: its other files stay behind, and so do the names that its pictures had.

## Done here and nowhere else

Deciding whether a file is a picture, and whether the collection holds it already.
```

You have just decided three things that an agent would otherwise have guessed. Two copies of a picture are
one picture. A stray file does not stop an import. And you are told of it.

Now give the new word to the agents. `four-loops page` adds a line for it to `AGENTS.md`, and puts a file
beside the entry that brings the whole of it to any agent who opens that folder.

```console
$ four-loops page
written: AGENTS.md
written: src/photos/importing/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Importing" AGENTS.md
- **Importing** (`src/photos/importing/`): bring the pictures of a folder into the collection, each of them once. Avoid: scan (say import), library (say collection), skipped (say left out). Done only there: deciding whether a file is a picture, and whether the collection holds it already.
```

Every agent that works here will have read that line before it writes.

Check again:

```console
$ four-loops check
awaiting the owner: acceptance: Importing was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; 1 awaits the owner: `cd '.../photos' && four-loops accept`
```

You wrote the entry, but four-loops cannot know that it was you. Tell it, as you did before:

```console
$ four-loops accept

Importing, in src/photos/importing/ (1 of 1)
...
> yes, a picture is its content and not its name
Accepted: Importing.
...
$ git add -A
$ git commit -q -m "Say what importing means"
```

The words after your *yes* are kept with it, for the day when you wonder why. Your program now has two ideas,
each in a file that you can read in a minute, and there is no code yet for the second.

## Write the code, and meet a wall

From here on an agent would do the work. Today, play the agent yourself, to see what it will meet. You are
asked to *import a folder of pictures, and say how it ended*. Your first thought is a new type,
`ImportResult`. But you have read `AGENTS.md`: here one says *outcome* and not *result*, and it is *Run* that
decides it. So you bring the `Outcome` of *Run* to where you are writing:

`src/photos/importing/__init__.py`:

```python
"""Importing: the pictures of a folder, brought into the collection, each of them once.

`CONCEPT.md`, beside this file, says what that means.
"""

from hashlib import sha256
from pathlib import Path

from photos.run import Done, Failed, Outcome

# How the content of a picture begins: a JPEG, then a PNG.
PICTURES = (b"\xff\xd8\xff", b"\x89PNG")


def bring_in(folder: Path, collection: Path) -> Outcome:
    """Adds the pictures of the folder to the collection, and says how the import ended."""
    collection.mkdir(parents=True, exist_ok=True)
    left_out = []
    for file in sorted(path for path in folder.iterdir() if path.is_file()):
        content = file.read_bytes()
        if content.startswith(PICTURES):
            (collection / sha256(content).hexdigest()).write_bytes(content)
        else:
            left_out.append(f"{file.name}: not a picture")
    return Failed(tuple(left_out)) if left_out else Done()
```

It is tidy, and it would work. See what the project says of it:

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/photos/importing/__init__.py:9: 3 imports cross the wall between importing and run: `photos.run.Done`, `photos.run.Failed`, `photos.run.Outcome`. A reaction of one to the other belongs in src/photos/syncs/; a name or a value without meaning, in src/photos/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 3 imports read, 1 file in no concept's folder: src/photos/__init__.py
failed: 1 error
```

The first line is housekeeping. The folder now holds code, and a file that four-loops writes for another tool must take
that into account. It is a note, which fails nothing: you will let `four-loops page` do it in a moment.

Three imports, and one mistake. Between any two concepts there is a **wall**: the code of one never imports
that of the other. With this one line, nobody could read, test or change *Importing* any more without *Run*.
Look at the last line of the function too. It decides how a piece of work ended, and you accepted that this is
decided in *Run* and nowhere else.

The check sees this because an import crosses from one folder to another. Had you written an `ImportResult`
after all, nothing would have crossed, and nothing would have failed. Against that, the line in `AGENTS.md`
is all that you have. [Concepts first](../explanation/concepts-first.md) tells what follows when it is not there.

## Let the two ideas meet

The message leaves one question: is this a reaction of one idea to the other? It is, and it fits in a sentence:
*an import is a piece of work, so it is carried out as a run*. That sentence belongs neither to *Importing*
nor to *Run*. It is a **synchronization**, and it lives in the folder that `four-loops.toml` names `syncs`.

First, leave to *Importing* only what it alone knows: which files were left out, and why. Save this over what
you wrote:

`src/photos/importing/__init__.py`:

```python
"""Importing: the pictures of a folder, brought into the collection, each of them once.

`CONCEPT.md`, beside this file, says what that means.
"""

from hashlib import sha256
from pathlib import Path

# How the content of a picture begins: a JPEG, then a PNG.
PICTURES = (b"\xff\xd8\xff", b"\x89PNG")


def bring_in(folder: Path, collection: Path) -> list[str]:
    """Adds the pictures of the folder to the collection. Returns the files left out, each with the reason."""
    collection.mkdir(parents=True, exist_ok=True)
    left_out = []
    for file in sorted(path for path in folder.iterdir() if path.is_file()):
        content = file.read_bytes()
        if content.startswith(PICTURES):
            (collection / sha256(content).hexdigest()).write_bytes(content)
        else:
            left_out.append(f"{file.name}: not a picture")
    return left_out
```

Then write the sentence down as code, in a file named after it:

`src/photos/syncs/import_is_a_run.py`:

```python
"""An import is a piece of work, so it is carried out as a run."""

from datetime import datetime
from pathlib import Path

from photos import importing
from photos.run import Done, Failed, Run


def import_pictures(folder: Path, collection: Path, now: datetime) -> Run:
    """Imports the folder as a run, which has failed if a file was left out."""
    run = Run.start(f"Import {folder.name}", now)
    left_out = importing.bring_in(folder, collection)
    run.finish(Failed(tuple(left_out)) if left_out else Done())
    return run
```

Hold both to their word. The first two of these tests are sentences of your entry, and the third is the
synchronization:

`tests/test_importing.py`:

```python
"""The sentences of the entry of *Importing*, and the synchronization with *Run*."""

import unittest
from datetime import UTC, datetime
from pathlib import Path
from tempfile import TemporaryDirectory

from photos.importing import bring_in
from photos.run import Done, Failed
from photos.syncs.import_is_a_run import import_pictures

MONDAY = datetime(2026, 1, 5, 12, tzinfo=UTC)
CAT = b"\x89PNG, a cat"


class ImportingTest(unittest.TestCase):
    def setUp(self) -> None:
        scratch = TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.folder = Path(scratch.name, "monday")
        self.folder.mkdir()
        self.collection = Path(scratch.name, "collection")

    def test_a_picture_is_not_there_twice_whatever_its_name(self) -> None:
        (self.folder / "cat.png").write_bytes(CAT)
        (self.folder / "cat again.png").write_bytes(CAT)
        self.assertEqual(bring_in(self.folder, self.collection), [])
        self.assertEqual([picture.read_bytes() for picture in self.collection.iterdir()], [CAT])

    def test_a_file_that_is_no_picture_is_left_out_with_the_reason(self) -> None:
        (self.folder / "cat.png").write_bytes(CAT)
        (self.folder / "notes.txt").write_text("Buy film.")
        self.assertEqual(bring_in(self.folder, self.collection), ["notes.txt: not a picture"])
        self.assertEqual([picture.read_bytes() for picture in self.collection.iterdir()], [CAT])

    def test_an_import_is_carried_out_as_a_run(self) -> None:
        self.assertEqual(import_pictures(self.folder, self.collection, MONDAY).outcome, Done())
        (self.folder / "notes.txt").write_text("Buy film.")
        run = import_pictures(self.folder, self.collection, MONDAY)
        self.assertEqual(run.outcome, Failed(("notes.txt: not a picture",)))


if __name__ == "__main__":
    unittest.main()
```

Write again what four-loops makes from the folders, and let the project check itself:

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ make check
...
Ran 5 tests in ...

OK
claims: 14 of 14 checks passed
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; nothing awaits the owner
```

It passes. Nothing awaits you either, since you wrote code and changed no meaning. Each idea now has one
place, and so has what happens between them. If you decide one day that an import with a stray note among its
files should count as done, you will change one line, and you know in which file.

## See it work

The program still lacks a command. This one starts an import and prints its outcome. It belongs to no concept,
so it stands beside their folders, from where it may import any of them:

`src/photos/__main__.py`:

```python
"""Imports the pictures of a folder: `python3 -m photos <folder> <collection>`."""

import sys
from datetime import UTC, datetime
from pathlib import Path

from photos.run import Failed
from photos.syncs.import_is_a_run import import_pictures

folder, collection = map(Path, sys.argv[1:])
run = import_pictures(folder, collection, datetime.now(UTC))
if isinstance(run.outcome, Failed):
    print(f"{run.work}: failed", *run.outcome.reasons, sep="\n  ")
else:
    print(f"{run.work}: done")
```

Give it a folder, beside the project, that holds nothing but a note:

```console
$ mkdir ../monday
$ echo "Buy film." > ../monday/notes.txt
$ PYTHONPATH=src python3 -m photos ../monday ../collection
Import monday: failed
  notes.txt: not a picture
```

The program says how a piece of work ended, with the reason, as the entry of *Run* promised. If you like, try
it on a folder of your own pictures, in JPEG or in PNG. It only reads that folder, and writes its copies in
`../collection`.

Then keep your work:

```console
$ make check
...
walls: 7 files and 6 imports read, 2 files in no concept's folder: src/photos/__init__.py, src/photos/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Import the pictures of a folder"
$ git status --short
```

The two files *in no concept's folder* are the command that you have just written and `src/photos/__init__.py`,
which came with the project and holds nothing but a few words. That is no error. The check names such files, as long as
they are few, because an idea without an entry could be hiding in one, and none is in these.

## The next day

You have a small program and, beside its code, two pages that say what it is about. An agent that begins a
session here reads your words first. When its code crosses a wall, `make check` says so, and says where that
code belongs. When it thinks that a word should change its meaning, it proposes, and you decide.

Before you let one in, open `AGENTS.md`, whose first lines are yours to write. Say there in a sentence what
the program does for somebody. Take out the lines that call *Run* an example, since you have made it your own.

You wrote *Importing* alone, from what you know. For the idea that comes next, albums perhaps, sit down with
an agent: [Add a concept to a project that has
some](../how-to/find-a-projects-concepts.md#add-a-concept-to-a-project-that-has-some) takes you through it, to
your *yes*.
