# One idea, one name

**An agent may write a second type for an idea that your program has already, and nothing in the code says that the two are one.**
four-loops has you write it down first, in a few lines of plain Markdown. This page shows, on one small edit, what goes wrong without
that, why the usual remedies come too late, and what changes with it.

## One edit

A small program in Python keeps pictures. Importing a folder of them may take an hour, so somebody gave work that lasts a place in the
code: each piece of work is a *run*, and a run that ends gets an `Outcome`.

```python
# src/photos/run/outcome.py: how a piece of work ended
@dataclass(frozen=True)
class Outcome:
    ending: Literal["done", "failed", "interrupted"]
    at: datetime
    reasons: tuple[str, ...] = ()
```

Some weeks later you ask an agent: *Show the last import of pictures, with what went wrong.* It opens `src/photos/importing/`, finds no
type there that says how an import went, and writes one:

```python
# src/photos/importing/session.py
@dataclass
class ImportResult:
    finished_at: datetime
    status: Literal["success", "error"]
    errors: list[str]
```

The code is tidy, its tests pass, and the screen shows what you asked for. You merge it.

## What the program now says

On Sunday you import a folder, and all goes well. On Monday you import another, and the laptop goes to sleep half way. On Tuesday you ask for the last import:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="On Sunday an import goes well; on Monday the laptop sleeps half way. Asked on Tuesday how the last import ended, Outcome says interrupted, and ImportResult, which saved nothing on Monday, says success, which was Sunday." src="../diagrams/two-answers-light.svg">
</picture>

The new command asks `ImportResult`, so the screen says *success*.

- **The two answers disagree where it hurts.**
  `ImportResult` cannot say *interrupted*, and nobody can tell from the code whether an import cannot be interrupted, or whether its author
  did not know that the first type existed.

- **Nothing warned you**: each type does exactly what its tests say.

## How it spreads

- **The next agent copies it.**
  It looks for the way in which this program says how work ends, and finds two. In one experiment, where one file of three departed from
  what a model would have written by itself, 21% of the new code departed with it; with two files of three, 49%; with all three, 96%
  ([Zhu and others](https://arxiv.org/abs/2610.38244), a preprint).

- **A change may reach one of the two places.**
  You ask that a folder with one unreadable picture count as done, with a remark. An agent finds one of the two types, changes it, and tells
  you truthfully that it is done.

- **A word takes two meanings.**
  Elsewhere in the program a *result* is what a search has found. Ask that results be kept for a month, and an agent may take you either way.

- **You lose hold of your own program.**
  You merged every one of these changes, and each was reasonable. Yet to say how the program knows that work has ended, you must now read
  its code.

The example is invented, but the fault is not: in one real project of 27 days, agents came to write eight types called `Outcome`, in eight
modules.

## Why the agent did it

- **It was not careless.**
  It read your request, which speaks of an import, and the folder of imports, which says nothing of runs. It wrote what the two suggested.

- **It lacked one sentence**: *in this program, a piece of work that ends says so in one way, and here it is.*

- **It could not remember it either.**
  Somebody who had worked on the program in the spring might have. An agent begins each session without that memory.

## Why the usual remedies come too late

| Remedy | What it sees | What it misses here |
|---|---|---|
| Tests | the code does what its author meant | `ImportResult` does |
| A finder of copies | texts and structures that repeat | the two types share no name, no field and no line |
| A review of the change | a tidy new type | the type that it repeats is not in the change |
| Renaming | names | `ImportOutcome` is still a second one |

All four look at the code, and what is missing is not in the code.

## What is written first

Each idea gets an *entry*: one file, `CONCEPT.md`, beside the code of the idea, or in a folder of words where the code is not yours to
arrange. Here is a part of the one for *Run* ([the whole format](../reference/entry.md)), with what each line answers above:

```markdown
# Run

## Purpose
Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.

## Operational principle
After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended: done,
failed with its reasons, or interrupted. A run ends once.

## Words to avoid
- result: say outcome

## Done here and nowhere else
Deciding how a piece of work ended.
```

- **The purpose** speaks to an agent that has just been asked to show an import.
- **The operational principle**, a short story in which the idea does its work, says that work may be interrupted.
- **The word to avoid** is the one that the agent was about to use.
- **The last line** says where the deciding is done.

four-loops calls such an idea a **concept**, after Daniel Jackson: a purpose, served by something that the program keeps in mind and by some
actions. *Run* is one, since the program does something for you with it. `Outcome` is not: it is a part of what a run keeps.

## The same edit, with the entry

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant Page as The page in AGENTS.md
  participant Code
  Agent->>Page: reads it, as the session starts
  Page-->>Agent: Run says how work ended. Avoid: result
  You->>Agent: Show the last import, with what went wrong
  Agent->>Code: looks for the last run that was an import
  Code-->>You: Monday's import: interrupted
```

No type was added, and the screen is right on Tuesday.

## How much of it to write

- **One word is a beginning**: the one that your agents get wrong today. [Your first word](../tutorials/your-first-word.md) takes ten minutes.
- **Few projects need more than nine entries**, which is perhaps an hour of your time.
- **An agent may write the first draft**, and should. What only you can do is to recognise your own idea in it, or not
  ([why only you accept a meaning](why-only-you-accept.md)).

## What it does not do

- **It protects only what it names.** An idea without an entry is as exposed as before.
- **An agent may read a word and not keep to it.**
  Over ten turns of conversation, the share of instructions still kept fell from about 82% to 76% for one strong model, and to 58% for
  another ([MTAC-IFBench](https://arxiv.org/abs/2609.14992), a preprint).
- **It may add nothing where the code already speaks its words**: on one such project no difference could be measured. It should help most early in a project, or when a second kind of something arrives.
- **It does not compare an entry with what the code does.** That is for your tests, and for a person or an agent who reads both.

What was measured of all this, for better and for worse, is told in [What it brings](what-it-brings.md).
