# What it brings

**Three projects have been laid out by their concepts with four-loops. In each, sentences or code turned out to say something that nobody meant, and no concept reaches into another's code any more.** One was written again, one was moved a step at a time, and the third is four-loops itself.

| Project | What was done | What changed |
|---|---|---|
| [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp), Python | written again from seven concepts, in two days | 24,708 lines of source became 7,253, about half once the features given up are set aside. The first answer holds 64% of the expected words, against 37%, or 49% at the old length. [The whole story](written-again-from-seven-ideas.md) |
| [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), Rust | laid out by its five concepts, one step at a time, then its core written again | 37 imports between concepts became none, and as the code moved, in 35 commits, not one answer changed. The seven known faults went with the work around it, and its new core is ten times as fast. [Measured on a public project](measured-on-a-public-project.md) |
| [four-loops](https://github.com/piotr-yuxuan/four-loops), Rust | built from its own eight concepts | four sentences of its own entries broke when a solver tried them, and were mended the same night |

## Faults that no test had shown

A test checks what its author understood. What each concept *means*, written down apart from the code, gives readers and a solver something else to judge by:

- **Readers who see the entries alone.** In kb-mcp, fresh agents that saw the seven entries and none of the code asked questions that led to three faults of the new program. For one, a test held the wrong answer to be right.
- **An agent that holds the code against the entries.** In kb-mcp it found nine places where the two had parted, all mended in the code.
- **Claims about what several concepts promise together.** In the new kb-mcp they led to three faults while 501 tests passed. Writing them down found more than running them did.
- **A solver on the entries themselves.** In four-loops, it broke four sentences of eight entries.

The first two are skills that `four-loops init` gives, `cold-reader` and `reader-of-meaning`. Claims are [stated in Alloy](../how-to/state-a-claim.md), which an agent writes for you.

## Agents say when a meaning changes

In a trial on static-sql-lineage, 53 sessions of Claude Opus 5.6 were each given a request, with all that four-loops gives. In 12 of them the agent saw that what was asked added to what a concept means. It did the work, wrote the new sentence as a proposal beside the entry, and left it for the owner to accept. None touched
an entry that the owner had accepted.

One request, for example, was to follow a column from a step of a query that has no name. The entry of *Lineage* said that a walk may begin at a column of a step, "named by its write and by the step's name". All three who had that request with four-loops proposed to add what holds for a step without one: its kind, and its place in the file.

## Code comes together

| static-sql-lineage | 23 December 2026 | 26 December, laid out by its concepts | 27 December, its core written again |
|---|---|---|---|
| Places that decide ten ideas, each of which had more than one | 32 | 24 | 17 |
| Known faults, of seven | 7 | 4 | 0 |
| Tests that pass | 507 of 508 | 591 of 591 | 861 of 861 |
| Lines of its longest function | 116 | 43 | 79 |
| Lines of code | 4,302 | 5,537 | 8,102, new work among them |
| `lineage`, on nine public dbt projects | not timed | 17.7 s | 1.7 s |
| Of their 1,214 models, those whose answer has a gap | not counted | 153 | 18 |

It grew, and does more: it can now say what nothing uses any more, follow a whole table as well as a column, and keep an answer short enough for an agent to read. The time and the gaps, taken by its agents on 27 December, come from the way the new core works. It walks each parsed
query once, where the old one called the analysis of an engine, and a trial of an hour had shown both gains before the core was written. A gap is a place where the program says that something may be missing.

Its agents and its owner knew these ideas and faults from the start. [The whole record](../../evals/RESULTS.md) has every count, and [`evals/`](../../evals/README.md) the programs that make them again.

## Agents keep one idea in one place

Twenty requests, each of which had once led an agent to give a second type or rule to an idea of kb-mcp, were given again to agents of Claude Opus 5.6: the same request, on the same code, in a closed copy, twice each way. On their own they had a few lines
on what the program is. The others also read the page of four-loops first: a few general rules, and a line for each concept.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/forty-agents-dark.svg">
  <img alt="Agents of 40 that did what was asked and kept the idea in one place: 9 on their own, and 21 that had read the page of four-loops first." src="../diagrams/forty-agents-light.svg">
</picture>

- **The rule was fixed beforehand.** Hidden tests said whether a request was fulfilled. A program looked for the second thing, and what it could not tell went to agents who did not know which way they were reading.
- **Pair against pair, the page came out ahead 13 times to 2**, by the strictest count.
- **It helps from the first day.** On these requests the general rules that open the page did as much by themselves, so that a project gains before it has many words.

A second trial, on a public project in good order, took requests that nobody had strayed at before. They were too easy to tell the ways apart: a second place was left in 10 of 48 changes with four-loops, and in 12 of 48 without its words. [Measured on a public project](measured-on-a-public-project.md) tells of it.

## Decisions reach you in a form that you can answer

A question is one small story with two ways to end. In static-sql-lineage, once the first had been put in plainer words, its owner settled five in 22 minutes, each time otherwise than the agent would have. Three of the five still stand.

## It stays out of the way

| | Median, on four-loops' own repository |
|---|---|
| The hook, at an edit or a shell command | 1 to 6 ms |
| `four-loops check`, nothing changed | 78 ms |
| `four-loops check --fresh`, every claim tried again | 1.5 s |

A quiet laptop, with an AMD Ryzen 7 7840HS, on 22 December 2026.

## What it asks of you

- **Your reading**: a page or so for each concept, which you accept.
- **Your attention, when a meaning changes**: a story of some 200 words.

You decide how much of it to take: [Take only a part, and keep your folders](../how-to/take-only-a-part.md).

## How far this goes

These are projects of one person, worked on with one model, Claude Opus 5.6. None of them was worked on a second time without four-loops, so what changed in them is not all its doing, and nobody can say how much is. For your own project, only use will tell:

- **After two weeks, look for the word to avoid in what your agents wrote.** If it is as frequent as before, take the words out: nothing else depends on them.
- **`four-loops journal` says what each part told your agents, and what came of it** ([find out whether it helps](../how-to/find-out-whether-it-helps.md)).
