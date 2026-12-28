# Find a project's concepts

At the end of one sitting with a coding agent, your project has a few [entries](../reference/entry.md), one for each of its ideas,
and they wait for your yes. The sitting takes about an hour. You need it when the project has no entry yet, be it new or full of
code.

Three cases have a guide of their own:

- **The project has entries, and lacks one**: [add a concept](add-a-concept.md).
- **It has a glossary already**, such as `docs/concepts.md`: read the sitting below, then [turn a glossary into
  entries](turn-a-glossary-into-entries.md), which says what is different for you.
- **You cannot arrange its code by concept**, as in a project that you share at work: [take the words
  alone](take-the-words-alone.md).

Who does what:

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant Readers as Four other agents
  participant T as Your terminal
  You->>Agent: five to ten words, from memory
  Agent->>Agent: reads the documentation and the code
  Agent->>You: a small table of concepts
  loop seven cases at most
    Agent->>You: one case, two endings
    You->>Agent: what should happen
  end
  Agent->>Readers: each entry, and nothing else
  Readers->>Agent: what they understood
  You->>T: four-loops accept
  T->>You: each entry, for your yes or no
```

The example is a small program in Python, `photos`, which imports folders of pictures and keeps them
in albums. Agents wrote most of it, and nobody has said yet what its ideas are.

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## Before you begin

Give the project what four-loops needs, from its root. If it has a `four-loops.toml`, this is done: go on to the sitting.
The command replaces none of your files:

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
project states its ideas somewhere. If it does not, the agent reads no further, and asks:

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

Ask one thing of each line of the table with which the agent comes back, once it has read the documentation and the names in the
code: would you miss this, if the program stopped doing it?

| Concept | Purpose | Folder | What it gathers |
|---|---|---|---|
| Importing | bring the pictures of a folder into the collection, each of them once | `src/photos/importing/` | `scan` and `ImportResult` of `importer.py` |
| Album | let somebody find again the pictures that belong together | `src/photos/album/` | `albums.py` |
| Run | carry out a piece of work and say how it ended | `src/photos/run/` | `Job` of `jobs.py`, `status` of `importer.py` |

- **If you would not miss it, it is no concept.** Say so.
- **If you cannot say what a line means in your own words, say that too**: the agent has to find better ones.

Under the table, the agent says where it departed from you:

> You said *job*. The code uses it for a thing that waits in a queue, so I propose *run* for a piece
> of work that has begun. *Collection* has no entry of its own: nothing is done with it but importing
> and making albums, so both entries speak of it.

<details><summary>A test of yours lists or measures the sources</summary>

The agent writes its proposals in the folders of the table, among your sources, and then runs the project's own checks.
Such a test may refuse files that are no code. The agent then has it pass over these files by name, over nothing else, and tells
you.

</details>

## Judge one case at a time

Pick the ending that you mean. The agent does not ask what you think of the entries. It asks about the cases that they leave open,
one at a time, seven at most, in Claude's own dialog of choices:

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

Here you mean that the beach is shown once. Your answer is kept, and only then do you read what the agent would have
recommended:

```text
four-loops: Your answer is kept: The beach is there once: a file that holds the same picture is left out, whatever its name.
The recommendation was: The beach is there once: a file that holds the same picture is left out, whatever its name.
Its reason: She has one picture of the beach, and the two files are copies of it.
To change your answer, say so.
```

The agent then writes the sentence into the proposal and puts the next case. Other replies serve as well:

- **In your own words**, as you would to a colleague: "Once, one beach is enough." The agent records it for you, with
  your words ([answer a question](answer-a-question.md)).
- **"Neither", with what should happen instead.** It often shows the idea that was missing.
- **"I do not understand."** The agent goes back for a smaller case.
- **"Enough for today."** What is settled is in the proposals, and another `/concept-design` goes on from there.

## Finish at a terminal

Read the agent's last message: it says what your answers changed, which sentences are its own and not yours, and what only you can
do. Before it, the agent has had each entry read by four others who see nothing else, the skill `cold-reader`. Two say what
they took it to mean, and two look for sentences that cannot all be true. It has mended what the code or your own words
settle, and asked you the rest.

What only you can do is the command or commands of the last line of the check, in their order:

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

Run it yourself. It shows you one concept after another, and asks for `yes` or `no` after each:

- **Judge the entry**, which comes last, whole, in plain words. Your `yes` says that its sentences are what
  you mean. Read those that the agent called its own with the most care: nobody asked you about them.
- **You need not read the claims that may stand above it.** They are in Alloy, a language made for a program, and each stands under the
  sentence of the entry that it restates. A line above them says whether they hold. If it says that one does not, type nothing, and
  ask the agent for the case.

Then run the `git` line that the command prints at its end, so that your yes is kept.

## Next

- **In a project that has code**, the code now moves under its concepts, [one at a
  time](bring-existing-code-under-its-concepts.md).
- **In a new one**, ask for the first piece of work: the agent finds your words in `AGENTS.md`.
- **When an idea changes later**, [change what the concept means](change-what-a-concept-means.md), or start `/concept-design` again
  for that concept alone.
