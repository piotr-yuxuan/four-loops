# What it brings

**Of all that four-loops gives to agents, one part is shown to help: the page that they read before they write, and in it the five general rules above your words.** Given a task that
tempts an agent to write a second type or rule for an idea that has one, 27 of 40 agents did so without the page, and 16 of 40 with it. The rules by themselves
did as much, with 15 of 40, and the rest of the tool is not shown to add to them. What four-loops gives to *you*, the claims, the questions and
the guard over your texts, has shown its use in single cases, and nobody has measured it on a person.

This page gives each number with its denominator and its limit, those that speak against four-loops among them. The agents were Claude Opus 5.6, in Claude Code,
in December 2026.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/forty-agents-dark.svg">
  <img alt="Of 40 agents that read nothing of the kind first, 27 left a second type or rule for one idea; of 40 that read five general rules, 15; of 40 that read the page, 16." src="../diagrams/forty-agents-light.svg">
</picture>

This is the count of agents that left a second type or rule for an idea that had one:

- **Nothing**: a few lines on what the program is, where its code lies and which tests to run.
- **The rules**: the same, with the five rules that open the page, such as *before you add a type or a function, look for the concept that already holds the
  idea, and extend it.*
- **The page**: the same, with a line for each concept of the project. It is the page of a project with walls. That of [the words alone](../reference/page.md#the-page-of-a-project-without-walls) holds two of these
  five rules, and has not been tried.

## How it was measured

```mermaid
flowchart LR
  request["20 requests that had once<br/>led an agent to a duplicate"] --> copies["The same request, each way<br/>in a closed copy, twice"]
  copies --> tests{"Hidden tests:<br/>is it fulfilled?"}
  tests -->|yes| program["A program looks for<br/>the second thing"]
  program -->|"cannot tell"| readers["Two agents who do not know<br/>the way read the change"]
  program --> rule["The rule, written<br/>beforehand, decides"]
  readers --> rule
```

- **A pair is one request, done in two ways.** Only the pairs at which one way left a second thing and the other did not tell the two ways apart.
- **The rule was fixed before the first session that counts**: a way is *better* at five such pairs to none, seven to one, nine to two, and so on. A way that changes
  nothing is called better two or three times in a hundred.
- **No person judged.** The readers were agents of the same model, and read the 57 changes of 120 that the program could not settle.
- **The project was a private one**, of 4,300 to 26,300 lines of Python as it stood at each request, so these requests cannot be shown or repeated. For that reason the same question was asked again on a
  public project, whose requests, tests and results are in this repository: [Measured on a public project](measured-on-a-public-project.md).

## What is shown, and what is not

| Compared | Pairs | Better : worse | The word |
|---|---|---|---|
| The page with nothing | 40 | 13 : 0 | **better** |
| The five rules with nothing | 40 | 12 : 0 | **better** |
| The page with its five rules alone | 40 | 1 : 2 | not shown |
| The whole tool with the page alone | 32 | 0 : 6 | **worse**, though two pairs are in doubt, and either would make it *not shown* |

- **The words of the concepts are not shown to add to the rules.**
  The trial could hardly have shown it: at none of the twenty requests did a line of the page name the thing that stood already.

- **The whole tool did no better than its page.**
  The entries had been written for the trial and accepted by nobody, and the concepts' folders held no code, so that the walls had nothing to say.

- **One request spoils the picture a little.** The hidden tests could not see a second thing that all four agents with the rules or the page left there, and neither with nothing. Counted, the
  page is ahead by 13 to 2.

- **The price is small.** A session took 1.71 dollars with the page, and 1.48 with nothing.

- **Not known**: whether it holds for other models, and after hours of work, with the page read long ago.

## The agent had usually seen the original

At 44 of 49 duplicates from real sessions on that project, with Claude Opus 5.5, the original stood in the agent's context, word for word, when it wrote the second one. So the trouble was seldom to
*find* what is there. Why the agents wrote another all the same is not known.

## What a duplicate costs

- **The next change seldom misses one of the two places**: of 29 changes asked of a program in which an idea had two places, none reached one of them alone.
- **Over months they drift apart all the same**: of 45 ideas that two public projects decided in more than one place, 16 gave different answers by December 2026.

## The other parts, one by one

### Claims find what reading misses, and miss what reading finds

- **In the eight entries of four-loops itself, four sentences broke in one night**: each said something that the rest of its entry denied.

- **Claims [across several concepts](../how-to/state-a-claim.md#claim-what-several-concepts-keep) found three faults in a running program**, with which 501 of its 502 tests passed, and the last failed for another reason. Each was then
  seen on the program itself, and mended the same day. Two of the three were noticed while the claims were being written, before the solver ran. The writing also gave three false alarms.

- **con: a claim that holds may ask little.**
  In three projects, 55 passages are quoted by a claim that holds. At 27 of them the main thing that the passage says could be false, and the claim would hold all the same.

- **Reading and solving do not replace each other.** Two careful readers named three contradictions, two of which no claim had shown. A claim showed one that ten careful readings had
  passed over.

### Remarks on names are mostly wrong

In Claude Code, an agent that adds a name holding a word of a concept is told what the word means here.

- **Of 192 such remarks, played over the whole history of one project, 19 would have been right.** On two others there were five, and one was right.
- **They are not shown to do good or harm.** Where one was right, 5 of 8 agents did what it asks, and so did 4 of 8 that had been told nothing.
- **They can be turned off**, and the question at the end of a turn with them: take the entry for `Edit|Write` out of `PostToolUse` in [the project's settings](../reference/template.md#claudesettingsjson). A later `init` puts it back.

### A folder for each concept is for people

- **Agents did not do better by it**: in one program as it was, and in a copy moved into a folder for each concept, without walls and without a word to the agents of it, 10 of 35 left a second thing.
- **What it is for is that a person finds their way**, and that a reaction between two ideas has one place. Nobody has measured that.
- **con: it costs a move.** Each import that crosses from one concept into another is an error until somebody has undone it. [Taking the words alone](../how-to/take-the-words-alone.md)
  asks for no move at all.

### The questions reach you in a form that you can answer

- **Agents in an owner's place could answer 13 questions of 13 at first reading**, once the rules for writing them had been changed, and 11 before.
- **Five had been answered in real use when this was counted, each against what the agent would have chosen.**

### The hook and the check do not keep anybody waiting

| | Median |
|---|---|
| The hook, at an edit or a shell command | 1 to 6 ms |
| `four-loops check`, nothing changed | 78 ms |
| `four-loops check --fresh`, Alloy asked everything again | 1.5 s |

This is four-loops on its own repository, with eight concepts and 108 checks, on a quiet laptop with an AMD Ryzen 7 7840HS, on 22 December 2026. While other work
ran there, the check with nothing changed took 117 to 132 ms.

### The tool's own tests notice what is broken

On 22 December 2026 `cargo mutants` spoiled the Rust code in 1,580 small places. The tests missed 74 at first and, once more had been written, 18, each of which was looked at.

## What it asks of you

- **Your reading.** The eight entries of four-loops are 1,400 words, and you accept each one. The first ones of a project take 35 to 40 minutes, by an estimate.
- **Some context of every session.** The page is some 400 to 600 words.
- **Your attention, when a meaning changes**: a question is some 200 words to read.

## How to know in your own project

Trials say what agents leave behind within the hour. Whether four-loops serves *you*, only use will tell.

- **After two weeks, look for the word to avoid in what your agents wrote.** If it is as frequent as before, take the words out.
- **`four-loops journal` says how often remarks, claims, questions and walls spoke, and what followed.** Your marks, *right* or *wrong* beside a line, tell the rest
  ([find out whether it helps](../how-to/find-out-whether-it-helps.md)).
