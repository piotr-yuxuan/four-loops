# Written again from seven ideas

**In November, eight days of consolidation took a seventh off [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp). In December, two days with four-loops brought it from 24,708 lines to 7,253.** The agents were as able
in November. What had changed is that the program's owner had been asked what it is for, and that each of its ideas had been written down before any code was.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/written-again-dark.svg">
  <img alt="Lines of Python in the source of kb-mcp: 27,627 on 22 November, 23,908 on 30 November after eight days of consolidation, 24,708 on 23 December, and 7,253 on 26 December, once it had been written again from seven ideas." src="../diagrams/written-again-light.svg">
</picture>

kb-mcp copies what one person can read at work, such as wiki pages, issues, notes and conversations, to their own machine, searches it, and quotes it to their coding agents. Agents wrote it, in two months and some two thousand commits.

## Why tidying was not enough

Its owner found it "extremely fragmented and with poor conceptual clarity", and set a budget of 12,000 lines. Everything that one does in such a case was done:

- **34 plans in eight days**, eleven of them for consolidation and nothing else.
- **Ceilings that could only go down**, checked by a test, and a gate that refused new names for old ideas.
- **Independent estimates and reviews** of each step.

The source lost a seventh of its lines. By the project's own count, three quarters of that were docstrings: the logic itself had shrunk by 1.3%, and 93% of the names were still there. It then examined itself, and found its structure "already aligned", with 2 or 3% left to gain.

It was right, by its own lights. Each part did what the other parts expected of it. Those expectations had even been written down, in eleven thousand words that nobody could hold in mind. Whether they still made sense together, nobody had asked.

## What was asked instead

```mermaid
flowchart LR
  A["What is it for?"] --> B["Which few ideas<br/>serve that?"]
  B --> C["What does each<br/>one promise?"]
  C --> D["Do the promises<br/>hold together?"]
  D --> E["Only then:<br/>the code"]
```

1. **What is it for?** The owner's answer has two lines: my agents work from what my colleagues wrote, and say where they read it; and I find again who told me about something three months ago.
2. **Which few ideas serve that?** The old program had twelve, and now has seven, in under five thousand words. *Stage*, *store* and *connector* were among them, which say how a program works and not what it does for somebody. The seven are Copy, Search, Answer, Person,
   Sign-in, Consent and Evaluation.
3. **What does each one promise?** Small cases settled it, each with two endings. A page is taken off the site: does it vanish from my copy, or stay, and be said to be gone? The owner chose the second.
4. **Do the promises hold together?** Strangers read each text, and a solver tried to break its sentences, before a line was written.

Then the old source was put away, and one agent wrote the program from the seven texts. It answered its first question twelve minutes later, and within the hour it did all that it was to do. Three hours of reviews and mending
followed.

In the old code, laid out by its twelve ideas, 514 imports ran from one idea into another. In the new one there is none. And of 22 questions that the old code had at some time answered in more than one place, such as *how
long do I wait for a server that is busy?*, 13 now have their answer in a single place, where 4 had.

## What became of the lines

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/where-the-lines-went-dark.svg">
  <img alt="Of the 24,708 lines of the old program, 7,633 served features that its owner let go, 4,068 are no longer needed, such as stores to keep in step, 5,754 went because the same work is said in less code, and the new program has 7,253." src="../diagrams/where-the-lines-went-light.svg">
</picture>

- **Trimmed.** Once it was said what the program is for, it could be said what it is not for: dashboards for one reader, four ways to cut a text, runs to be recorded and replayed. The owner read the list of what was gone, asked for two things back,
  and had both the same evening.
- **Not needed.** The old program kept several stores in step with one another. *A copy, and how old it is* turned out to be one idea, and one file.
- **Said more simply.** Leave aside all that was trimmed, and the old program was still about twice the size of the new one. Where 45 files carried a command to its answer, one does.

## What became of the answers

Both programs were asked 144 questions about an invented company, whose answers are known. The first answer held 64% of the expected words, against 37% before: it was better on 43 questions, and worse on 2. The new answers are also longer. Cut to
the length of the old ones, they still held 49%.

The owner had ruled some weeks before that an answer quotes *the passages that answer*, and not the documents that hold them. That sentence is now what *Search* is for, and the program was written from it.

## The faults that no test could see

A test checks what its author understood. Where the understanding is wrong, the test is wrong with it, and it passes.

- **Readers who saw the seven texts, and none of the code, found three faults of the program.** One of them had a test that held the wrong answer to be right.
- **An agent that held the code against the texts found nine places where the two had parted.** Each was mended in the code.
- **Claims about what several ideas promise together led to three more**, while 501 tests passed. The program said "Nothing was found" of a project that it had never read.

Tests and ordinary reviews found others, and more of them: the texts replace neither. They give both something to judge by, other than the code itself.

## What this shows

It is one program, written again once, by agents who had two months of its lessons at hand, with a shorter list of features. Nobody wrote it again without four-loops, so its share cannot be told from that of a fresh start. What can be told is what the
fresh start was made *from*: seven short texts, which are still there, and which every agent that works on kb-mcp now reads first.

The counts, and the programs that make them again, are in [`evals/kb-mcp/`](../../evals/kb-mcp).

## Do it with yours

You need not write anything again. [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage) went the other way, one idea at a time, and not one of its answers changed: [Take only a part, and keep your
folders](../how-to/take-only-a-part.md). The first question is the same: [Find a project's concepts](../how-to/find-a-projects-concepts.md).
