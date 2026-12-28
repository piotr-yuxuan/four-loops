# Four loops, and the effort goes both ways

**Between what you mean and what your program does, meaning changes hands four times, and each time it can be lost, in either direction.**
Agents misread you, which everybody has seen. But you also lose hold of what they write, and your own words change under you while you watch.
four-loops puts a small loop at each of the four places, so that you and your agents end up holding the same meaning.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/four-loops-dark.svg">
  <img alt="A ring of four: you, your words, the agents, the code. Between each two runs a loop, one way from you and one way back. Decide: you say what an idea means, and a small case tests it. Tell: agents read it first, and a proposal comes back where a request adds to it. Check: they write in your words, and what strays is named. Understand: you look for an idea in the code, and find your own words." src="../diagrams/four-loops-light.svg">
</picture>

## What is lost: dilution

A good program rests on a few powerful concepts, each with a deep and precise meaning. A meaning is *deep* when it settles cases that nobody had
listed: from *an order is paid once* it follows that milk added to an order already paid for is a second order. A concept is *powerful* when much of
the program can be said with it.

Dilution is how such a program turns into a large one that nobody can fathom. It comes in two kinds:

- **Conceptual dilution: one idea, several names.** `Basket`, `Cart`, `Trolley`, `BasketV2` and `ShoppingBagService` all hold what somebody is about to buy, each a little
  differently, and none holds it all.
- **Semantic dilution: one name, several ideas.** An *item* is a line on your list, a product on the shelf, and a line on the receipt. The word
  still stands everywhere, and means less each time.

Each feeds the other. Whoever meets three weak names adds a fourth, and whoever meets a vague word uses it for one thing more.

## Your agents dilute what you mean

An agent often guesses where it should ask. In 2024, when researchers made programming problems ambiguous, incomplete or
contradictory, language models answered with code more than 60% of the time, rather than with a question
([Wu and Fard](https://arxiv.org/abs/2406.00215)). And an agent copies the project that it finds, so that one stray name soon has company:
[One idea, one name](one-idea-one-name.md#how-it-spreads) follows one through a small program.

## So do you

Here is a week in which each step makes sense:

| Day | What happens | What *delivered* means |
|---|---|---|
| Monday | You ask an agent to say on the screen when an order is delivered: once everything is at your door. | everything is here |
| Wednesday | The shop has no coriander left, and the order shows as failed. That is harsh, you say: count it as delivered. | nearly everything is here |
| Friday | Half the shopping is missing. The screen says delivered, which is what the agent understood on Wednesday. | the van came |
| Saturday | You did not look in the fridge, since the order was delivered. Your guests are at the table. | everything is here, as you remember it |

You changed what a word means when you saw what it did to your program, as everybody does, and did not notice. There is no dinner.

Research bears on parts of this:

- **You change what you ask for as you see what you get.**
  In a small study, people who judged the output of a language model needed criteria to judge by, and judging changed their criteria. The authors
  call it *criteria drift*, and conclude that criteria cannot be settled entirely before one has seen the output
  ([Shankar and others](https://arxiv.org/abs/2404.12272)). So your entries have to be easy to change, and a change has to be seen.

- **Your words are shared less than you think.**
  Even common nouns were found to have at least ten to thirty measurably different meanings from one person to another
  ([Martí and others](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10320827/)). To use the same word is not yet to mean the same thing.

- **You do not hold what you did not think through.**
  Peter Naur argued in 1985 that a program is above all [a theory in the heads of those who made it](https://pages.cs.wisc.edu/~remzi/Naur.pdf),
  which no document holds in full. Fifty-two engineers learnt a new library, some of them with an assistant that could write the code; in
  the test that followed, those scored 50%, and the others 67% ([Shen and
  Tamkin](https://www.anthropic.com/research/AI-assistance-coding-skills)). Margaret-Anne Storey calls a team's eroding understanding *[cognitive
  debt](https://arxiv.org/abs/2603.22106)*. No test reports it.

Better instructions to agents mend the first half only. The other half needs something that comes back to you.

## The four loops

### 1. Decide: you and your words

**Out:** you say what an idea means, in an [entry](../reference/entry.md) of a page or so, and your `yes` makes it yours.

**Back:** where a sentence is in doubt, an agent can put [one small case with two endings](../reference/questions.md) to you, and you choose.

Suppose that the entry of *Delivery* says: *an order is delivered only if nothing is missing.* On Wednesday your request contradicts that sentence, and an
agent that has read it can say so. You might settle that an order may also arrive *in part*, and name what is missing. On Friday the screen then says *in part*, with the
list, and you go to the shop on the corner.

### 2. Tell: your words and the agents

**Out:** agents read [a line for each concept](../reference/page.md) in `AGENTS.md` before they write.

**Back:** where a request adds to a meaning, the agent is to [propose the sentence](../reference/acceptance.md) and leave it for your `yes`. In [our
trial](../../evals/RESULTS.md), 12 of 53 agents did, at 5 of the 21 requests.

### 3. Check: the agents and the code

**Out:** the agent writes, in your words.

**Back:** what strays is named. Run the [check](../reference/commands.md#check) before each commit: it finds text that changed without you and, where you
have them, [walls](../reference/walls.md) crossed and [claims](what-a-claim-is-worth.md) broken. With walls, Claude Code also gets a
[remark](../reference/advice.md) at the very edit that names a type with a word you avoid, where it edits with its own tools and not from the shell.

This is the shortest loop, and the one that turns most often.

### 4. Understand: the code and you

**Out:** you look for an idea, by its name.

**Back:** you find your own words. `four-loops ask basket` says what the word means here and, in Rust, Python or Clojure, which types and functions hold it. Where the code is [laid out by its
concepts](../how-to/bring-existing-code-under-its-concepts.md), one folder holds the idea, and its entry says what it is for. When you no
longer recognise your ideas in code in Rust, Python or Clojure, [our skill for Claude Code](../how-to/look-for-ideas-that-drifted.md) reads it against your entries, mends what they
already settle, and asks you the rest.

## Ask for explanations and diagrams too

What comes back to you is only worth what you understand of it. So four-loops keeps its own part short: a line for each concept, one case at a
time, and an entry that you can read without any code. It writes no explanation of your program, and draws no diagram of it.

Ask your agents for both, as you ask them for tests: a page that says how a thing works and why, and a picture of whatever a newcomer has to
imagine, in the words of your entries. These pages were made so. Most of them have a picture, and [Quarto](https://quarto.org) makes a book of
them. When you cannot follow an explanation, do not blame yourself: either the page is wrong, or the program is.

## What is known, and what is not

- **The studies above are about people and models, not about four-loops.** Several are small, and some are preprints or essays.
- **What we measured is mostly the first half**, whether agents keep to your words: [What it brings](what-it-brings.md).
- **Whether four-loops keeps you in hold of your own program has not been measured.** We know of no accepted way to measure it. The nearest is
  [the story](written-again-from-seven-ideas.md) of another program of four-loops' owner, who was asked what it was for, and had it written again from seven ideas.

[Concept design](concept-design.md) says where the idea of a concept comes from, and [How the parts work together](how-the-parts-work-together.md) shows
what turns each loop.
