# The page of concepts

The page gives every agent the project's words before it writes. It stands in `AGENTS.md`, at the
project's root, which coding agents read when a session starts, or in [another file](#in-another-file). `four-loops page` writes it from
the [entries](entry.md), with two other things:

```mermaid
flowchart LR
  entry["CONCEPT.md<br/>of each concept"]
  entry -->|"in one line"| page["the page,<br/>in AGENTS.md"]
  entry -->|"imported whole"| folder["CLAUDE.md,<br/>beside the entry"]
  entry -->|"by its folder"| walls["the walls, for<br/>import-linter"]
  page --> every["every agent,<br/>as it starts"]
  folder --> there["an agent that<br/>opens a file there"]
  walls --> server["a server without<br/>four-loops"]
```

The [walls for import-linter](walls.md#the-walls-on-a-server-without-four-loops) are for a project in Python.

`four-loops check` compares each with what `four-loops page` would write. Nobody edits the page by hand. A project [without
walls](#the-page-of-a-project-without-walls) gets the page alone.

| To know | Read |
|---|---|
| in which file and between which markers the page stands | [Where the page stands](#where-the-page-stands) |
| what it tells an agent to do | [The opening](#the-opening), and [the page of a project without walls](#the-page-of-a-project-without-walls) |
| what it says of a concept | [The line of a concept](#the-line-of-a-concept), and [of one that is only proposed](#the-line-of-a-concept-that-is-only-proposed) |
| what the `CLAUDE.md` of a concept's folder holds | [The file of a folder](#the-file-of-a-folder) |
| when `check` finds them out of step | [Out of step](#out-of-step) |

## Where the page stands

The page stands between two markers, each on a line of its own:

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
...
<!-- /four-loops:page -->
```

The opening marker is a line that begins with `<!-- four-loops:page`, whatever follows. The closing one is
the line `<!-- /four-loops:page -->`.

| `AGENTS.md` | What `four-loops page` does |
|---|---|
| holds one pair of markers | writes the page in its place, markers included; every other byte stays as it was |
| holds no marker | adds the page at its end, after a blank line |
| does not exist | creates it, with the page alone |
| is a link to another file of the project | does the same in that file, and the link stays |
| is a link that leads out of the project, or nowhere | writes nothing, since other projects may read what it leads to; `check` gives an error, until a file stands in its place |
| holds one marker without the other, or more than one pair | writes nothing, and names the line of the marker that is out of place; `check` gives an error |

### In another file

[The settings](settings.md) may name another file for the page, such as `page = "CLAUDE.local.md"`, which Claude Code reads and
which a person keeps out of git. All that the table says of `AGENTS.md` then holds for that file. four-loops writes the page
there and nothing in `AGENTS.md`, and [`init`](template.md) adds no import of it to `CLAUDE.md`: whoever names the file sees to
it that agents read it.

Lines that an earlier page left in `AGENTS.md` are an error of the check, since agents go on reading them and nothing
writes them again:

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

The check looks for them in `AGENTS.md` alone. A page left in a file that the settings named before is for you to remove.

### When nothing is written

When a `CONCEPT.md` does not read, `four-loops page` writes nothing at all, and gives what is wrong with it.
`check` then compares every line but that one's, and every folder's file but its own.

## The opening

The page opens with what an agent does with the words:

- use each for what it means here;
- look for the concept that already holds an idea before adding to the code;
- [ask what a word means](advice.md#asking) before naming a type or a function with it;
- keep to [the walls](walls.md);
- propose a change of an entry rather than make it, and go on from a proposal that is there already;
- run `four-loops check` before each commit.

The folders that it names, that of the synchronizations and that of the shared values, come from [the settings](settings.md). Its last
sentence, `The concepts, each with its folder:`, stands there only when a line follows it.

## The page of a project without walls

Where [the settings](settings.md) name no folder for the walls, no code lies beside an entry. The page then says nothing of
where code goes, and what a concept does and no other stands after `Done by it alone:`. This is the whole of it for a project
whose entries are below `docs/words/`:

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
## The words of this project

Each word below names one idea of this project. Its entry, the `CONCEPT.md` in the folder named beside it, says
what it means.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you name a type or a function after one of them, or change what it does, read its entry.
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
- Where `four-loops` is installed, `four-loops ask <word>` says what a word means here and which names hold it.
- Only whoever answers for the words, whom `docs/words/README.md` names, changes an entry. To propose a change, write
  the whole new text to `CONCEPT.proposed.md` in the same folder, and tell them. Where such a file is there
  already, go on from it.

The words, each with the folder of its entry:

- **Pantry** (`docs/words/pantry/`): know what is at home, so that nothing is bought twice. Avoid: stock (say pantry). Done by it alone: deciding what is at home.
<!-- /four-loops:page -->
```

four-loops does not write that `README.md`, which is the project's own: [the guide](../how-to/take-the-words-alone.md) gives one
to copy, and `check` notes that it is missing. No `CLAUDE.md` is written beside an entry either, since
no agent works in that folder.

## The line of a concept

After the opening comes one line for each concept that has a `CONCEPT.md`, sorted by folder:

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| Part | Comes from |
|---|---|
| The name | the entry's title |
| The folder | where the entry lies, from the project's root |
| What it is for | the first sentence of *Purpose*, which ends at the first full stop, question mark or exclamation mark that a space or the end follows, but for that of `e.g.` or `i.e.` |
| `Avoid:` | *Words to avoid*, in their order; left out when there is none |
| `Done only there:` | *Done here and nowhere else*, whole |

The texts are put on one line. Their first letter is put in lower case, unless the first word holds
another capital, as `SQL` does.

A word to avoid is followed, in brackets, by what to say instead and by the note, where the entry gives
some: `purchase (say order)`, `status (say payment, once the order is paid)`, `rule (a claim is to be broken, not
obeyed)`, or `layer` alone.

## The line of a concept that is only proposed

A concept whose folder holds a `CONCEPT.proposed.md` and no `CONCEPT.md` comes after all the others, by folder too. Its
line gives its name and its folder, so that nobody gives the idea a second name or a second place while the proposal
waits:

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

It says nothing of what the text says, which is not the owner's yet. The line stands only as long as the proposal
does: commit the page together with the proposals that it names, as [the line that `accept` gives](acceptance.md#accept)
does, and run `four-loops page` after deleting one. In a clone that has the page without the proposal, `check` gives an
error. A proposal that changes an entry changes nothing on the page before it is accepted.

## The file of a folder

The `CLAUDE.md` of each concept's folder imports the entry, which an agent then has whole when it opens a file there; a concept that is
only proposed has none yet. Where there is none, `four-loops page` writes one
of two lines, a comment that says who wrote it and the import:

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

A `CLAUDE.md` that somebody wrote keeps its text. It is in step when one of its lines is `@CONCEPT.md` and
nothing else; `four-loops page` adds that line at the end of one that lacks it.

A `CLAUDE.md` that is a link, or that lies below a folder that is one, is never replaced, nor what the link leads to
written. Where it lacks the line, `four-loops page` writes nothing, and `check` gives an error that names the link, until
a file or a folder stands in its place:

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## Out of step

`four-loops check` compares the page line by line:

- the opening, the markers and the order of the lines must be what `four-loops page` would write;
- so must the line of each concept: it is out of step when it differs, when it is missing, and when it is
  left over from a concept that is gone.

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

Where git ignores the file, neither line speaks of a commit.

A concept whose entry awaits the owner, because it is new, only proposed, was edited in place or is gone, may put its own line and
its folder's file out of step. That is one note for all such files, and fails nothing; but one whose proposal does not
read [awaits nobody](acceptance.md#how-a-concept-stands) yet. Anything else that is out of step is an error, which
`four-loops page` mends. For a concept that awaits, a line edited by hand cannot be told from a line that waits, since
only digests of the accepted text are kept.

While a line of `check` names a link, `four-loops page` writes none of these files, whatever the other lines say, until a
file or a folder stands in the link's place.
