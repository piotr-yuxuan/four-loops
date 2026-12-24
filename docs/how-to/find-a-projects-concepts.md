# Find a project's concepts

This guide takes you, the owner of a project, through one sitting with a coding agent. At its end the
project has a few [entries](../reference/entry.md), one for each of its ideas, and they wait for your
yes. The sitting takes about an hour. It works in a new project as in one that has code already.

The example is a small program in Python, `photos`, which imports folders of pictures and keeps them
in albums. Agents wrote most of it, and nobody has said yet what its ideas are.

If your project has its concepts already and lacks one, go to [add a concept to a project that has
some](#add-a-concept-to-a-project-that-has-some). If a page of it states them already, such as `docs/concepts.md`,
read the sitting below, then [what is different for you](#where-a-page-states-the-concepts-already).

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## Before you begin

If the project has a `four-loops.toml`, this is done: go on to the sitting. Otherwise, give the project what
four-loops needs, from its root. It replaces none of your files:

```console
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
completed: AGENTS.md
...
created: four-loops.toml
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

For a project in Rust, it is `four-loops init rust`. Among [what it gives](../reference/template.md) are the settings, which
say where the concepts are to live, and the two skills of this sitting: `concept-design`, which leads it, and
`cold-reader`, which reads its outcome. Add them to git with the line that `init` prints, then commit.

In a project that has code, `init` also says which folders it chose for the concepts. If your project has rules of its own on
where code goes, settle that first: [In a project cut into layers](in-a-project-cut-into-layers.md) shows how.

## Start the sitting

Start Claude Code at the project's root and type `/concept-design`. The agent first looks whether the
project states its ideas somewhere, in a glossary for instance. If it does, the agent [begins from
there](#where-a-page-states-the-concepts-already). If not, it reads no further, and asks:

> Before I look any further: which five to ten words name what this project does for somebody? One
> line for each, the word and what it is for. If you would rather see mine first, say so.

## Answer from memory

Write what comes to mind, without opening the code. What you leave out, and what you hesitate over,
is as useful to the agent as the rest:

> - import: bring the pictures of a folder in
> - album: pictures that go together, to find them again
> - job: something that takes long, like an import, and that I want to follow
> - collection: all the pictures

It asks before it reads so that you hear your own words first, and not those that the code has
drifted to.

## Look at the table

The agent now reads the documentation and the names in the code. It comes back with a small table:

| Concept | Purpose | Folder | What it gathers |
|---|---|---|---|
| Importing | bring the pictures of a folder into the collection, each of them once | `src/photos/importing/` | `scan` and `ImportResult` of `importer.py` |
| Album | let somebody find again the pictures that belong together | `src/photos/album/` | `albums.py` |
| Run | carry out a piece of work and say how it ended | `src/photos/run/` | `Job` of `jobs.py`, `status` of `importer.py` |

Under it, the agent says where it departed from you:

> You said *job*. The code uses it for a thing that waits in a queue, so I propose *run* for a piece
> of work that has begun. *Collection* has no entry of its own: nothing is done with it but importing
> and making albums, so both entries speak of it.

Ask one thing of each line: would you miss this, if the program stopped doing it? If you would not, it
is no concept. If you cannot say what a line means in your own words, say so: the agent has to find
better ones.

The agent writes its proposals in the folders of the table, among your sources, and then runs the project's own checks.
A test of yours that lists or measures the sources may refuse files that are no code. The agent then has it pass over
these files by name, over nothing else, and tells you.

## Judge one case at a time

The agent does not ask what you think of the entries. It asks about the cases that they leave open, one
at a time, seven at most, in Claude's own dialog of choices:

```text
Ada imports the folder Holidays. In August her brother gives her the same pictures on a memory stick, where each file has another name. She imports the stick, then looks for the beach. You choose what makes two files the same picture.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  The beach is there once: a file that holds the same picture is left out, whatever its name.
    Nothing is kept twice, but the name that her brother gave the picture is lost.
  The beach is there twice, once under each name.
    No name is lost, but whoever tidies the collection has to find the copies.
```

Pick the ending that you mean: here, that the beach is shown once. Your answer is kept, and only then do you read what the agent would have
recommended:

```text
four-loops: Your answer is kept: The beach is there once: a file that holds the same picture is left out, whatever its name.
The recommendation was: The beach is there once: a file that holds the same picture is left out, whatever its name.
Its reason: She has one picture of the beach, and the two files are copies of it.
To change your answer, say so.
```

You may also type your answer as you would to a colleague: "Once, one beach is enough." The agent then records it for you, with
your words ([answer a question](answer-a-question.md)).

If it recommended the other ending, it asks whether you keep yours. Then it writes the sentence into
the proposal and puts the next case.

Two answers are better than a polite yes. "Neither", with what should happen instead, often shows the
idea that was missing. "I do not understand" sends the agent back for a smaller case. You may also
stop at any moment: what is settled is in the proposals, and another `/concept-design` goes on from
there.

## Finish at a terminal

At the end, the agent has each entry read by four others who see nothing else, the skill `cold-reader`. Two say what
they took it to mean, and two look for sentences that cannot all be true. It mends what the code or your own words
settle, and asks you the rest. Its last message says what your answers changed, which sentences are its own and
not yours, and what only you can do. That is the command or commands of
the last line of the check, in their order:

```console
$ four-loops check
awaiting the owner: acceptance: Album has a proposal: src/photos/album/CONCEPT.proposed.md
awaiting the owner: acceptance: Importing has a proposal: src/photos/importing/CONCEPT.proposed.als, src/photos/importing/CONCEPT.proposed.md
awaiting the owner: acceptance: Run has a proposal: src/photos/run/CONCEPT.proposed.als, src/photos/run/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/photos' && four-loops accept`
```

While a question about one of these entries is open, the line gives the command that answers it before this one: your
[answer](answer-a-question.md) may still change the text.

Run it yourself. It shows you one concept after another, and asks for `yes` or `no` after each.

Where a concept has claims, they come first, and they are in Alloy, a language made for a program. You need not read
them. A line above them says whether they hold, and each one stands under the sentence of the entry that it restates.
If that line says that one does not hold, type nothing, and ask the agent for the case.

The entry comes after them, whole, in plain words. That is what you judge. Your `yes` says that its sentences are what
you mean. Read those that the agent called its own with the most care: nobody asked you about them.

Then run the `git` line that the command prints at its end, so that your yes is kept.

## Where a page states the concepts already

Suppose that `photos` has a page, `docs/concepts.md`, which defines *import*, *album* and *run*, and that the first
lines of `AGENTS.md` send every agent there. The agent does not ask you for a list. It carries each definition, in the
page's words, into the proposal of an entry, and asks you only about what the page leaves open, contradicts or lacks.

For some days there are then two texts on *run*. Only one counts at a time: the page until your yes, and the entry from
then on.

An entry is not laid out as such a page is, so look for each thing where it now stands:

| The page holds | Where it goes |
|---|---|
| what a thing is: "a run is a piece of work that has begun" | on the line of its word, under *Words to use*: `- run: a piece of work that has begun` |
| what it is for, often not said at all | under *Purpose*; where the page never said it, the sentence is the agent's own, and the agent tells you so |
| a list of the types or functions of the code | it stays on the page: an entry has no place for it |
| scenarios, one after the other | they stay on the page, but for the one story that the entry tells |

Read the purposes with the most care: they may be new to you. An entry is also shorter than a long definition. The agent's
last message lists the sentences that it shortened or left out: read these beside the old page before you say yes, since
`four-loops accept` shows you the entry and not the page.

The same message names each line of `AGENTS.md` that still leads to the old page. Once you have accepted, have
these lines changed, and the definitions taken off the page. Otherwise the next agent finds two answers to what a run
is.

### Where a test reads the page

Suppose that `docs/concepts.md` also lists the types of each concept, and that a test refuses a type that is not listed:

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/photos").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

The page then gives way in three steps, concept by concept, and the test passes after each:

1. **While the entry of *Run* waits, change nothing.** The page counts, and the test reads it as before.
2. **Once you have accepted it, take the definition of *Run* off the page**, with its words to use and to avoid, and put a
   link to `src/photos/run/CONCEPT.md` in its place. Change the lines of `AGENTS.md` in the same commit. The list of types
   stays: the code has not moved, and only that list says yet which types are part of *Run*.
3. **When the code of *Run* [moves into its folder](bring-existing-code-under-its-concepts.md), take its types off the
   list.** The folder now says where they belong. Change the test in the same commit, so that it takes the folder's word:

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/photos").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

The test needs that change once, with the first concept that moves. When the last one has moved, the page holds its
scenarios and what belongs to no concept. If your code stays in [layers](in-a-project-cut-into-layers.md), the types
outside the domain stay on the list for good, and so does the page.

## Add a concept to a project that has some

Suppose that `photos` has the entries of *Importing* and *Run*, which you accepted some time ago, and that you now
want to keep pictures in albums. The project needs no `four-loops init` again. Start Claude Code at its root, and
name the idea as you type the command, with what it is for:

> /concept-design Album: pictures that go together, to find them again

The sitting is the same, but shorter. The agent finds the entries that are there, so it does not ask you for the
words of the whole project. It reads them, and the code that touches albums. Then it puts to you the cases that the
new idea leaves open, one at a time, and first those on its edge with the others. When a picture is taken out of its
last album, does the collection still hold it?

It writes a proposal in a new folder, `src/photos/album/`: `CONCEPT.proposed.md` and, where a sentence can be put to
the test, `CONCEPT.proposed.als`. It writes one more beside each entry that your answers change. None of the entries
that you accepted changes until you say so. You finish [at a terminal](#finish-at-a-terminal), as above:

```console
$ four-loops check
awaiting the owner: acceptance: Album has a proposal: src/photos/album/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

After your yes, the line of *Album* on the page in `AGENTS.md`, which gave its name alone, says what it is for, and the
agent may begin on its code.

You may also write the entry yourself, as [a new project in
Python](../tutorials/a-new-project-in-python.md#write-an-idea-of-your-own) does: a `CONCEPT.md` in a new folder, then
`four-loops page`, then `four-loops accept`.

## Next

In a project that has code, the code now moves under its concepts, [one at a
time](bring-existing-code-under-its-concepts.md). In a new one, ask for the first piece of work: the
agent finds your words in `AGENTS.md`. When an idea changes later, [change what the concept
means](change-what-a-concept-means.md), or start `/concept-design` again for that concept alone.
