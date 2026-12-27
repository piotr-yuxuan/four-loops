# A new project in Python

At the end of this lesson you can say in plain words what an idea of your program is, have every agent read those words
before it writes, and tell where a piece of code belongs when two ideas meet. You learn it on a small program that
imports pictures: you write it yourself, run into the wall between its two ideas, and join them in the right place.

four-loops keeps one short text for each idea of a program, which coding agents read before they write. There are [three
ways](../../README.md#choose-your-way) to use it, each of which holds the one before:

- **Words**: the texts alone. [Your first word](your-first-word.md) teaches this way, and is the shorter lesson.
- **Words and walls**: each idea has its folder too, and the check finds every import that leads from one into another.
  **This lesson teaches this way.**
- **Words, walls and claims**: a solver also tries to break some sentences of the texts. [An existing project in
  Rust](an-existing-project-in-rust.md) teaches it.

It takes about half an hour. You need `git`, `make`, Python 3.11 or later, and `four-loops`, with its Java and its
Alloy ([install four-loops](../how-to/install-four-loops.md)). Walls need neither of these two, but the example that
comes with a new project has claims, and the first check below does not pass without them. You need no agent today, and
no knowledge of four-loops.

This is the way through it:

```mermaid
flowchart LR
  accept["Accept the idea<br/>that comes with<br/>the project"] --> write["Write the text<br/>of a second idea"]
  write --> cross["Write its code:<br/>the check fails"]
  cross --> join["Join the ideas:<br/>the check passes"]
  join --> run["Run the<br/>program"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for something that is left
out, or that differs on your machine. Where a file is shown, save it whole, under the path that stands above it. Six
questions stand on the way: answer each of them for yourself before you open its answer, since the next step rests on it.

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
owner is you. The *claims* are the sentences that a solver has tried to break: they are for [another
day](../why/what-a-claim-is-worth.md). The *walls* stand between ideas, and you will run into one below.

Keep this beginning in git:

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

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

**Question 1.** An agent is asked to show how the last import went. It is about to write a function `import_status`,
which returns `"ok"` or `"partial"`. Which lines of this entry speak against it?

<details><summary>Answer</summary>

Three of them.

- **The name**: *status: say outcome*.
- **The endings**: a run is *done*, *failed with its reasons* or *interrupted*. There is no *partial*.
- **The place**: *Deciding how a piece of work ended* is done in *Run* and nowhere else, so that a function elsewhere may
  ask a run for its outcome, and may not make up one of its own.

If you want imports that end *partial*, it is the entry that has to change first, and that is for you to decide.

</details>

Is this an idea that your program needs? It is. To import a folder of pictures is a piece of work, and you
will want to know how it ended. So take it as your own, with `four-loops accept`.

That command fills the screen, and what comes first is not what you have just read. It shows two files. The
first, `CONCEPT.als`, holds the claims, for the solver: you need not read them. The second is the entry itself. What the
solver found stands above both, *its claims hold*, with the number of sentences that they quote. The other sentences
nobody has tried: they are yours to judge.

Then the command waits at a `>`. By typing `yes` you say that the sentences of the entry are what you mean:

```console
$ four-loops accept

Run, in src/photos/run/ (1 of 1)

As it stands, its claims hold: no case was found against them. They quote 2 of its sentences.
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

From now on *Run* means what you accepted. Each text of a project goes the same way:

```mermaid
stateDiagram-v2
  direction LR
  state "It awaits you" as awaits
  state "It is accepted" as accepted
  [*] --> awaits: you or an agent<br/>write a text
  awaits --> accepted: you read it<br/>and type yes
  accepted --> awaits: a word changes, or<br/>an agent proposes another
```

`check` passes in both states, since what awaits you is a decision and not a mistake. An agent proposes in a file beside
the entry, `CONCEPT.proposed.md`, and what you accepted holds until you have typed another `yes`. Why no agent may type it
for you is told in [why only you accept a meaning](../why/why-only-you-accept.md).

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

**Question 2.** A folder holds `cat.png`, a copy of it named `cat again.png`, and `notes.txt`. By your entry, how many
pictures does the collection gain, does the import stop, and what are you told?

<details><summary>Answer</summary>

One picture: two copies are one, whatever their names. The import does not stop at `notes.txt`, which is left out, and
you are told so, with the reason. You are told nothing of the copy, since the entry says nothing of it.

An agent would otherwise have guessed each of these. The tests that you write below hold the program to them.

</details>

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

Every agent that begins here reads that line before it writes.

**Question 3.** You wrote every word of this entry yourself. When you check again, does anything await you?

<details><summary>Answer</summary>

Yes, *Importing* does. four-loops finds a text in a file and cannot know who wrote it: you, an agent or a colleague. A
text is yours once you have accepted it, whoever wrote it.

</details>

Check again:

```console
$ four-loops check
awaiting the owner: acceptance: Importing was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; 1 awaits the owner: `cd '.../photos' && four-loops accept`
```

Accept it, as you did before:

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

It is tidy, and it would work.

**Question 4.** The code says *outcome*, as it should. Yet one of its lines does what the entry of *Run* keeps for *Run*
alone. Which one?

<details><summary>Answer</summary>

The last one, `return Failed(tuple(left_out)) if left_out else Done()`. It decides how a piece of work ended. To say so, the
file imports three names of *Run*, and that is what the check can see.

</details>

See what the project says of it:

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/photos/importing/__init__.py:9: 3 imports cross the wall between importing and run: `photos.run.Done`, `photos.run.Failed`, `photos.run.Outcome`. A reaction of one to the other belongs in src/photos/syncs/; a name or a value without meaning, in src/photos/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 3 imports read, 1 file in no concept's folder: src/photos/__init__.py
failed: 1 error
```

Three imports, and one mistake. Between any two concepts there is a **wall**: the code of one never imports
that of the other. With this one line, nobody could read, test or change *Importing* any more without *Run*.

The note above the error is housekeeping, and fails nothing. The folder now holds code, and a file that four-loops writes
for another tool must take that into account: you will let `four-loops page` do it in a moment.

**Question 5.** Suppose that you had followed your first thought, and written an `ImportResult` in `importing/` without
importing anything. What would the check have said?

<details><summary>Answer</summary>

Nothing: it would have passed. No import crosses, so there is nothing for it to see, and the program would answer one
question, *how did this import end?*, in two places.

Against that you have the words. An agent reads the line of *Run* in `AGENTS.md` first and, in Claude Code, is reminded
when it adds a name that holds *result*. Both tell it, and neither stops it. [One idea, one
name](../why/one-idea-one-name.md) shows what follows when nothing is told.

</details>

## Let the two ideas meet

The message says where such code belongs, and leaves it to you to say what it is. In plain words it is this: *an import is
a piece of work, so it is carried out as a run*.

**Question 6.** Is that sentence a part of *Importing*, a part of *Run*, or of neither? Take each idea away in turn, and
see whether the other still makes sense.

<details><summary>Answer</summary>

Of neither. *Run* makes sense in a program that has never seen a picture, and *Importing* in one that keeps no record of
its work. The sentence is what this program makes of the two together, so it needs a place of its own.

</details>

Such a reaction of one idea to another is a **synchronization**. It lives in the folder that `four-loops.toml` names
`syncs`, whose code may import both. These are the three places below `src/photos/`, where each arrow is an import:

```mermaid
flowchart TB
  sync["<b>syncs/import_is_a_run.py</b><br/>an import is<br/>carried out as a run"]
  importing["<b>importing/</b><br/>which files are<br/>left out, and why"]
  wall[["the wall:<br/>no import,<br/>either way"]]
  run["<b>run/</b><br/>how a piece<br/>of work ended"]
  sync --> importing
  sync ~~~ wall
  sync --> run
```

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
files should count as done, you know which file to open.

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

## What you can do now

- Say what an idea of a program is, in an entry that somebody who writes no code can judge, and accept it.
- Tell an error of `four-loops check`, which is to be mended, from what awaits you, which is to be decided.
- Read the message of an import that crosses a wall, and give a reaction between two ideas its place in `syncs/`.
- Say what the check does not see: a second type for an idea that has one already, where nothing is imported.

## Where to go from here

Before you let an agent in, open `AGENTS.md`, whose first lines are yours to write. Say there in a sentence what
the program does for somebody. Take out the lines that call *Run* an example, since you have made it your own.

- You wrote *Importing* alone, from what you know. For the idea that comes next, albums perhaps, sit down with
  an agent: [Add a concept to a project that has some](../how-to/add-a-concept.md) takes you through it, to your
  *yes*.
- To see a solver find the gap in a sentence, take the next lesson, [An existing project in
  Rust](an-existing-project-in-rust.md).
- What happens in a day of work with an agent, and which part of four-loops does what, is told in [How the parts work
  together](../why/how-the-parts-work-together.md).
