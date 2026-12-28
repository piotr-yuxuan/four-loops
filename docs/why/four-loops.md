# Four loops, and the effort goes both ways

**Between what you mean and what your program does, meaning changes hands four times, and each time it can be lost, in either direction.**
Agents misread you, which everybody has seen. But you also lose hold of what they write, and your own words change under you while you watch.
four-loops puts a small loop at each of the four places, so that you and your agents end up holding the same meaning.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/four-loops-dark.svg">
  <img alt="A ring of four: you, your words, the agents, the code. Between each two runs a loop, one way from you and one way back. Decide: you say what an idea means, and a small case tests it. Tell: agents read it first, and propose where they would have guessed. Check: they write in your words, and the check names what strays. Understand: you look for an idea in the code, and find it in your own words." src="../diagrams/four-loops-light.svg">
</picture>

## What is lost: dilution

A good program rests on a few powerful concepts, each with a deep and precise meaning. A meaning is *deep* when it settles cases that nobody had
listed: from *a run ends once* it follows that an import carried on after an interruption is a second run. A concept is *powerful* when much of
the program can be said with it.

Dilution is how such a program turns into a large one that nobody can fathom. It comes in two kinds:

- **Conceptual dilution: one idea, several names.** `Outcome`, `ImportResult` and `JobStatus` all say how work ended, each a little differently, and
  none says it all.
- **Semantic dilution: one name, several ideas.** A *result* is how an import ended, what a search found, and what a function returns. The word
  still stands everywhere, and means less each time.

Each feeds the other. Whoever meets three weak names adds a fourth, and whoever meets a vague word uses it for one thing more.

## Your agents dilute what you mean

An agent rarely says that it did not understand. When researchers made the text of programming problems ambiguous, incomplete or
contradictory, language models answered with code more than 60% of the time, rather than with a question
([Wu and Fard](https://arxiv.org/abs/2406.00215)). And an agent copies the project that it finds, so that one stray name soon has company:
[One idea, one name](one-idea-one-name.md#how-it-spreads) follows one through a small program.

## So do you

Here is a week in which nobody makes a mistake:

| Day | What happens | What *done* means |
|---|---|---|
| Monday | You ask for a command that imports pictures. An import is done once every picture is in. | every picture is in |
| Wednesday | One picture of four hundred cannot be read, and the import shows as failed. That is harsh, you say: count it as done. | nearly every picture is in |
| Friday | The disk is full, and half the pictures are missing. The screen says done, which is what the agent understood on Wednesday. | nothing crashed |
| Sunday | You empty the memory card, since the import was done. | every picture is in, as you remember it |

You changed what a word means when you saw what it did to your program, as everybody does. You did not say so, not even to yourself, and
two hundred pictures are gone.

Research has met each part of this:

- **You change what you ask for as you see what you get.**
  People who judged the output of a language model needed criteria to judge by, and judging changed their criteria. The authors call it
  *criteria drift*, and conclude that criteria cannot be settled entirely before one has seen the output
  ([Shankar and others](https://arxiv.org/abs/2404.12272)). So your entries have to be easy to change, and a change has to be seen.

- **Your words are shared less than you think.**
  Even common nouns were found to have at least ten to thirty measurably different meanings from one person to another
  ([Martí and others](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10320827/)). To use the same word is not yet to mean the same thing.

- **You do not hold what you did not think through.**
  Peter Naur argued in 1985 that a program is above all [a theory in the heads of those who made it](https://pages.cs.wisc.edu/~remzi/Naur.pdf), and
  that the text alone cannot bring it back. Fifty-two engineers learnt a new library, some of them with an assistant that could write the code; in
  the test that followed, those scored 50%, and the others 67% ([Shen and
  Tamkin](https://www.anthropic.com/research/AI-assistance-coding-skills)). Margaret-Anne Storey calls the understanding that a team loses *[cognitive
  debt](https://arxiv.org/abs/2603.22106)*. No test reports it.

Better instructions to agents mend the first half only. The other half needs something that comes back to you.

## The four loops

### 1. Decide: you and your words

**Out:** you say what an idea means, in an [entry](../reference/entry.md) of a page or so, and your `yes` makes it yours.

**Back:** where a sentence is in doubt, you get [one small case with two endings](../reference/questions.md), and see whether you still mean it.

On Wednesday, the entry of *Importing* says: *an import is done once every picture is in.* Your request contradicts it, and the contradiction is now
in plain sight. You might settle that an import may also end *incomplete*, and name what it left out. On Friday the screen then says *incomplete*, and the
memory card stays full.

### 2. Tell: your words and the agents

**Out:** every agent reads [a line for each concept](../reference/page.md) before it writes.

**Back:** where a request adds to a meaning, the agent [proposes the sentence](../reference/acceptance.md) and leaves it for your `yes`. It does not
always see it: in [our trial](measured-on-a-public-project.md), 12 of 53 agents that had the whole tool did.

### 3. Check: the agents and the code

**Out:** the agent writes, in your words.

**Back:** what strays is named. In Claude Code, a [remark](../reference/advice.md) meets a word that you avoid at the very edit that adds it. The
[check](../reference/commands.md#check) finds the text that changed without you, the import that [crosses a wall](../reference/walls.md) and the
sentence that [contradicts another](what-a-claim-is-worth.md).

This is the shortest loop. Like the one before, it turns without anybody having to think of it.

### 4. Understand: the code and you

**Out:** you look for an idea, by its name.

**Back:** you find your own words. `four-loops ask done` says what the word means here and which names hold it. Where the code is [laid out by its
concepts](../how-to/bring-existing-code-under-its-concepts.md), one folder holds the idea, and its entry says what it is for. When you no
longer recognise your ideas in the code, [two agents read it against your entries](../how-to/look-for-ideas-that-drifted.md), and bring you five
questions at most.

## Ask for explanations and diagrams too

What comes back to you is only worth what you understand of it. So four-loops keeps its own part short: a line for each concept, one case at a
time, and an entry that you can read without any code. It writes no explanation of your program, and draws no diagram of it.

Ask your agents for both, as you ask them for tests: a page that says how a thing works and why, and a picture of whatever a newcomer has to
imagine, in the words of your entries. These pages were made so. Each idea that one of them rests on is drawn, and [Quarto](https://quarto.org) makes a book of
them. When you cannot follow an explanation, do not blame yourself: either the page is wrong, or the program is.

## What is known, and what is not

- **The studies above are about people and models, not about four-loops.** Several are small, and some are preprints or essays.
- **What we measured is mostly the first half**, whether agents keep to your words: [What it brings](what-it-brings.md).
- **Whether four-loops keeps you in hold of your own program has not been measured.** We know of no accepted way to measure it. The nearest that we have is
  [the story of one program](written-again-from-seven-ideas.md), whose owner was asked what it was for, and wrote it again from seven ideas.

[Concept design](concept-design.md) says where the idea of a concept comes from, and [How the parts work together](how-the-parts-work-together.md) shows
what turns each loop.
