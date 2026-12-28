# What it brings

**Three projects have been worked on with four-loops. In each, faults came to light that no test had shown, and no idea reaches into another's code any more.** One was written again, one was moved a step at a time, and the third is four-loops itself.

| Project | What was done | What changed |
|---|---|---|
| [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp), Python | written again from seven ideas, in two days | 24,708 lines of source became 7,253, and its first answers hold 64% of the expected words, against 37%. [The whole story](written-again-from-seven-ideas.md) |
| [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), Rust | moved into its five ideas, one step at a time, in four days | 37 imports between ideas became none, and no answer changed on the way. Its seven known faults are gone |
| [four-loops](https://github.com/piotr-yuxuan/four-loops), Rust | built from its own eight ideas | four sentences of its own definitions contradicted the rest, and were mended in one night |

## Faults that tests cannot see

A test checks what its author understood. What each idea *means*, written down apart from the code, gives readers and a solver something else to judge by:

- **Readers who see the texts alone.** In kb-mcp, readers who had the seven texts and none of the code found three faults of the program. For one, a test held the wrong answer to be right.
- **An agent that holds the code against the texts.** In kb-mcp it found nine places where the two had parted, all mended in the code.
- **Claims about what several ideas promise together.** In kb-mcp they led to three faults while 501 tests passed: the program said "Nothing was found" of a project that it had never read.
- **A solver on the texts themselves.** In four-loops, it broke four sentences of eight texts.

The first two are skills that `four-loops init` gives, `cold-reader` and `reader-of-meaning`. Claims are [stated in Alloy](../how-to/state-a-claim.md), which an agent writes for you.

## Code comes together

static-sql-lineage was laid out by its ideas between 23 and 27 December 2026. Both states are in its public history.

| | Before | Four days later |
|---|---|---|
| Places that decide ten ideas, each of which had more than one | 32 | 17 |
| Known faults, of seven | 7 | 0 |
| Tests, all passing after | 508 | 861 |
| Lines of its longest function | 116 | 79 |

It was worked on by agents with its owner, who knew these ideas and faults: this shows what such a rework changed. [Measured on a public project](measured-on-a-public-project.md) has every count, and the programs that make them again.

## Agents keep one idea in one place

Twenty requests, each of which had once led an agent to give a second type or rule to an idea of kb-mcp, were given again to agents of Claude Opus 5.6: the same request, on the same code, in a closed copy, twice each way. On their own they had a few lines
on what the program is. With four-loops they also read its page first: a few general rules, and a line for each idea.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/forty-agents-dark.svg">
  <img alt="Agents of 40 that did what was asked and kept the idea in one place: 9 on their own, and 21 that read the page of four-loops first." src="../diagrams/forty-agents-light.svg">
</picture>

- **The rule was fixed beforehand.** Hidden tests said whether a request was fulfilled. A program looked for the second thing, and what it could not tell went to agents who did not know which way they were reading.
- **Pair against pair, the page came out ahead 13 times to 2**, by the strictest count.
- **It helps from the first day.** On these short requests the general rules that open the page did as much by themselves, so that a project gains before it has many words.

This tried the page alone. What the texts and the claims bring shows over longer work, above.

## Decisions reach you in a form that you can answer

A question is one small story with two ways to end. In static-sql-lineage, its owner settled the first five in 22 minutes, each time otherwise than the agent would have, and three of the five still stand.

## It stays out of the way

| | Median, on four-loops' own repository |
|---|---|
| The hook, at an edit or a shell command | 1 to 6 ms |
| `four-loops check`, nothing changed | 78 ms |
| `four-loops check --fresh`, every claim tried again | 1.5 s |

A quiet laptop, with an AMD Ryzen 7 7840HS, on 22 December 2026.

## What it asks of you

- **Your reading**: a page or so for each idea, which you accept.
- **Your attention, when a meaning changes**: a story of some 200 words.

You decide how much of it to take: [Take only a part, and keep your folders](../how-to/take-only-a-part.md).

## How far this goes

These are three projects of one person, worked on with one model, Claude Opus 5.6. None of them was reworked a second time without four-loops, so the first two tables tell what changed, and not which share is the tool's. For your own project, only use will tell:

- **After two weeks, look for the word to avoid in what your agents wrote.** If it is as frequent as before, take the words out: nothing else depends on them.
- **`four-loops journal` says what each part told your agents, and what came of it** ([find out whether it helps](../how-to/find-out-whether-it-helps.md)).
