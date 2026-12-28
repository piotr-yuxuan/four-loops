# Written again from seven ideas

**In two days, [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) went from 24,708 lines of source to 7,253: about half the size, once the features that its owner gave up are set aside. Its answers got better, and faults came to light that no test had shown.**
In November, eight days of consolidation that kept every feature had taken a seventh off it. In December its owner was first asked what the program is for, features could go, and each of its ideas was written down before any code was.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/written-again-dark.svg">
  <img alt="Lines of Python in the source of kb-mcp: 27,627 on 22 November, 23,908 on 30 November, after eight days of consolidation that kept every feature, 24,708 on 23 December, and 7,253 on 26 December, once it had been written again from seven concepts, with fewer features." src="../diagrams/written-again-light.svg">
</picture>

kb-mcp copies what one person can read at work, such as wiki pages, issues, notes and conversations, to their own machine, searches it, and quotes it to their coding agents. Agents wrote it, in two months and some two thousand commits.

## Why tidying was not enough

Its owner found it "extremely fragmented and with poor conceptual clarity", and set a budget of 12,000 lines. What followed was thorough:

- **34 plans in eight days**, eleven of them for consolidation and nothing else.
- **Ceilings that could only go down**, checked by a test, and a gate that refused new names for old ideas.
- **A list of every feature**, none of which was to be lost.

The source lost a seventh of its lines. Three quarters of that were docstrings: the logic had shrunk by 2%, and 88% of the names were still there. A study of the project then found its structure "already aligned", with 2 or 3% left to gain, unless somebody decided what the program
is for, and what it could do without.

The ideas themselves were not missing. There were twelve, in a page of eleven thousand words.

## What was asked instead

```mermaid
flowchart LR
  A["What is it for?"] --> B["Which few ideas<br/>serve that?"]
  B --> C["What does each<br/>one promise?"]
  C --> D["Do the promises<br/>hold together?"]
  D --> E["Only then:<br/>the code"]
```

1. **What is it for?** The owner answered in two lines. One was to give their agents "good context and understanding of my work". The other was a question of their own: "who told me about x three months ago?"
2. **Which few ideas serve that?** Seven, where there had been twelve: Copy, Search, Answer, Person, Sign-in, Consent and Evaluation. *Stage*, *store* and *connector* went. They say how a program works, and not what it does for somebody.
3. **What does each one promise?** Small cases settled it, each with two endings. A page is taken off the site: does it vanish from my copy, or stay, and be said to be gone? The owner took the second.
4. **Do the promises hold together?** Agents that knew nothing of the project read each text, and a solver tried to break its sentences, before a line was written.

Then the old source was put away, and one agent wrote the program from the seven texts. It answered its first question twelve minutes later, and within the hour it had every feature that was to be kept. Reviews and mending took three hours more that day, and the evenings of
that day and the next.

A trial had once sorted the old code by its twelve ideas, and found 514 imports from one into another. Between the folders of the seven there is none. And of 22 questions that the old code had at some time answered in more than one place, such as *how long do I wait for a server
that is busy?*, 13 now have their answer in a single place, where 4 had.

## What became of the lines

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/where-the-lines-went-dark.svg">
  <img alt="Of the 24,708 lines of the old program, 8,301 served features that its owner agreed to do without, 3,400 met a need that is now met in another way, 5,754 went because all the rest is said in less code, and the new program has 7,253." src="../diagrams/where-the-lines-went-light.svg">
</picture>

- **Trimmed.** Once it is said what a program is for, it can be said what it is not for: dashboards for one reader, runs recorded to be played again, three more ways to cut a text. The owner read the list of what was gone, asked for two things back, and
  had both the same evening.
- **Another way.** The old program kept several stores in step with one another. *A copy, and how old it is* turned out to be one idea, and is now one file.
- **Less code.** For all the rest, it is a little more than half of what it was. The command line was 45 files, and is one.

## What became of the answers

Both programs were asked 144 questions about an invented company, whose answers are known. The first answer held 64% of the expected words, against 37% before: better on 43 questions, and worse on 2. The new answers are twice as long. Cut to the length of
the old ones, they held 49%, better on 27 and worse on 11.

This gain has a cause of its own. A trial had shown on 2 December that an answer finds more when it quotes *the passages that answer* than when it quotes one place in each document. The owner ruled for it as the rewrite began, and it is what the entry of *Search* says it is for.

## The faults that no test had shown

A test checks what its author understood. Where the understanding is wrong, the test is wrong with it, and it passes.

- **Fresh agents that saw the seven texts, and none of the code, asked questions that led to three faults of the new program.** For one of them, a test held the wrong answer to be right: the search was said to have got worse, when a document that it used to find had merely been forgotten.
- **An agent that held the code against the texts found nine places where the two had parted.** Each was mended in the code.
- **Claims about what several ideas promise together led to three more in it**, while 501 tests passed. Asked what lay below one document, the program said "Nothing was found", though it had never read another project that might have held it.

Ordinary reviews found others, and more of them, some twenty-five in the first review of the whole. The texts do not replace them. They give a reviewer something to judge by other than the code itself.

## What this shows

It is one program, written again once, by agents who had two months of its lessons at hand. Nobody wrote it again without four-loops, so nobody can tell its share from that of a fresh start and of a shorter list. What can be told is what the fresh start was made *from*:
seven texts of a page or so, [Search](https://github.com/piotr-yuxuan/kb-mcp/tree/main/src/kb_mcp/search) among them. They are still there, and every agent that works on kb-mcp is told a line of each before it begins.

The counts, and the programs that make them again, are in [`evals/kb-mcp/`](../../evals/kb-mcp).

## Do it with yours

You need not write anything again: [Take only a part, and keep your folders](../how-to/take-only-a-part.md). The first question is the same: [Find a project's concepts](../how-to/find-a-projects-concepts.md).
