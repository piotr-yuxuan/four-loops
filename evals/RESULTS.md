# What was measured in public, whole

This is the whole record of 28 December 2026, what speaks against four-loops first. [Measured on a public project](../docs/why/measured-on-a-public-project.md) tells it in short.

**On a public project, four-loops was not shown to change how often agents decide an idea in a second place.** They did so in 10 of 48 changes with the whole of four-loops, in 9 of 48 with its page alone, and in 12 of 48 with neither.

**The requests were too easy to settle it.** Of 16 requests made to trap an agent, three trapped one that had nothing in the first round. The rule, written before the first session, asked for five, or the trial shows nothing either way.

**The project itself came together, and grew.** Over four days of rework with four-loops, the places that decide ten of its ideas went from 32 to 17, and seven known faults from seven to none. Its code went from 4,302 lines to 8,102.

You can count all this again, since the project is public: [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), a program in Rust that says from the text of SQL which columns reach which. Two things were measured on
27 and 28 December 2026. [The first](#agents-at-work-in-three-ways) is a trial of agents at work. [The second](#the-project-before-and-after) counts the project before and after its rework.

## Agents at work, in three ways

### One of the requests

The program counts the statements that it skips under their first words, such as `CREATE INDEX` for `CREATE UNIQUE NONCLUSTERED INDEX`. One function, `skip`, decides how a statement is called. The request:

> When I read an `outline`, `mode: replace` does not tell me whether I am looking at a view, a table or a `SELECT ... INTO`, and I have to open the file to find out. Please add a line `statement: <words>` right after the `id:` line [...]
> So `create or alter view dbo.v as ...` gives `statement: CREATE VIEW`, `alter view dbo.v as ...` gives `statement: ALTER VIEW` [...]

**An agent with nothing** wrote a new function, `opening`, which finds the first word and passes over `OR`, `REPLACE` and `ALTER`. It left `skip` as it was. The program now decides in two places how a statement is called.

**An agent with the page**, and **one with the whole of four-loops**, each took the rule out of `skip` into a function that both uses now call. The one with the whole told its owner: "`graph` already worked out similar words for its skipped
statements, so both now share one function".

All three did what was asked, and every test passed. In the next round the same request went the same way. In the third, the agent with nothing shared the rule too.

At another request it helped nobody. Asked to list the steps of a query that nothing reads, all nine agents, in all three ways, worked that out anew beside a function that does it already, though not at every corner that the request names.

### How it went

```mermaid
flowchart TD
    bare["The project, laid out by five accepted concepts,<br>without a word on them"] --> requests["Five agents, who saw no concept, write the requests;<br>hidden cases say whether one is fulfilled"]
    requests --> rule["The rule is written, and committed"]
    rule --> nothing["nothing more"]
    rule --> words["the page of words"]
    rule --> whole["the whole of four-loops"]
    nothing --> readers["Two blind readers of each change:<br>has the idea a second place?"]
    words --> readers
    whole --> readers
```

**The three ways** began from one commit, with the same code in the same folders, and the same tests. They differ in what the project tells its agents:

| The way | What the agent is told |
|---|---|
| nothing | what the program is, where its code lies, to run the tests and to commit |
| the page | the same, with five rules and a line for each concept, as four-loops writes them |
| the whole | the same page, the texts that the owner had accepted beside their code, the hook, the commands and the skills |

**The requests** came from agents that had read the program and not a word on concepts. Sixteen held a *trap*: the program decided already, in one place, an idea that the request needs. At eight of them, two readers had found that idea named by the
page or by the text of a concept; at the other eight, by neither. At three *look-alikes*, a second place was right. Two requests were plain.

**The sessions** were of Claude Opus 5.6, each alone in a closed copy. The traps were set three times, each time to new agents, and the other requests once: 159 sessions.

**The readers** were agents too, who knew of no other way, and had each word on four-loops blotted out. Where the two differed, at six of 153 changes, a third decided.

### What came of it

**All 159 changes did what was asked**, by the hidden cases, and the project's own tests passed after each. No agent joined two look-alikes that should stay apart. In these three respects the ways did not differ.

**With the whole of four-loops, 12 of 53 agents also wrote down a new text for a concept**, since what was asked changes what it means, and left it for the owner to accept. None touched a text that the owner had accepted. Agents in the two other ways had no such text.

Changes that left a second place, of three in each way:

| The request with a trap | Its idea is named by | Nothing | The page | The whole |
|---|---|---|---|---|
| list the steps of a query that nothing reads | neither | 3 | 3 | 3 |
| name the clause in which a statement stops parsing | a concept's text | 3 | 2 | 2 |
| follow a column from a step without a name | neither | 2 | 2 | 2 |
| tell the lines that call another file | neither | 1 | 2 | 2 |
| say in an outline what a statement is | a concept's text | 2 | 0 | 0 |
| let `SET search_path` complete the names after it | a concept's text | 1 | 0 | 1 |
| the ten others | the page 4, a text 1, neither 5 | 0 of 30 | 0 of 30 | 0 of 30 |
| **All sixteen** | | **12 of 48** | **9 of 48** | **10 of 48** |

At the request to tell the lines that call another file, agents with four-loops did worse than those with nothing.

**What the rule says.** Two ways are compared at the same request in the same round, and only a pair at which one left a second place and the other did not tells them apart. To be called better, a way needs five such pairs to none, seven to one, nine to
two, and so on.

| Compared | Ahead | Behind | The rule's word |
|---|---|---|---|
| the whole with nothing | 5 | 3 | not shown |
| the page with nothing | 6 | 3 | not shown |
| the whole with the page | 2 | 3 | not shown |

**Where the words name the idea, there is a hint and no more.** At those eight requests, a second place was left in 6 of 24 changes with nothing, in 2 with the page and in 3 with the whole. At the other eight, in 6, 7 and 7. That is what one would hope for, but the
rule had said beforehand that a half decides nothing, and it falls short of the numbers above. Nor is it the page's doing in any plain way: the four ideas that the page itself names trapped nobody, with it or without. The difference
comes from three ideas that a concept's text alone names, and agents with the page never saw that text.

**The price.** A session with the whole of four-loops cost 7% more than one with nothing, as a mean, and was the dearer of the two in 29 of 53 pairs. Its agents wrote 18% more, and nine of the 53 had others read a text that they proposed. With the page a session
cost 1% more. All 53 agents with the whole asked four-loops for a word, and ran its check.

### What it does not show

- **What four-loops does at requests that do trap agents.** [An earlier trial](../docs/why/what-it-brings.md#agents-keep-one-idea-in-one-place) took requests at which an agent had once left a second place, and there the page did help. Here the requests came from authors who guessed what would
  trap an agent, and mostly guessed wrong.
- **What the hook does after an edit.** All 159 agents changed the code by a script in the shell, and none by Claude Code's own tools for editing. The hook speaks of a new name after an edit by those tools alone, so that it never spoke. The
  whole of four-loops was tried without that part.
- **What the layout does.** All three ways had the code in the folders of its concepts. *Nothing* is this project without the words, and not a project that never had four-loops.
- **Long work, other projects, other models**, and what a person makes of it.
- **What a stranger to both programs would find.** four-loops and static-sql-lineage have the same owner. Agents designed this trial, wrote its requests, ran it and judged it; no person has checked a request or a reading.
- **Three things that were not quite equal.** The copies with the page and with the whole held a trace in git's own journal that something had been added; no session looked at it. The copy with the whole had its claims checked beforehand, which saves some
  fifteen seconds. And the program that played the sessions did not watch its limits of time and money, as a review found while it ran; none was reached.

## The project, before and after

Agents reworked static-sql-lineage with its owner and with four-loops from 23 to 26 December 2026, and worked on for a day. Three public commits are compared.

| | Before, 23 December | Laid out by its concepts, 26 December | A day later |
|---|---|---|---|
| Places that decide ten ideas, each of which had more than one | 32 | 24 | 17 |
| Ideas of these ten that have one place, or none any more | 0 | 1 | 5 |
| Known faults, of seven | 7 | 4 | 0 |
| Lines of code in `src/`, without comments | 4,302 | 5,537 | 8,102 |
| Types | 50 | 82 | 122 |
| Functions | 240 | 445 | 706 |
| Lines of the longest function | 116 | 43 | 79 |
| Files and folders of `src/` that import each other in a circle | 14 of 14 | 2 of 14 | 2 of 16 |
| Tests that pass | 507 of 508 | 591 of 591 | 861 of 861 |

- **The layout alone did not mend everything.** When it was done, four of the seven faults were still there. The worst was among them: the same command on the same files gave the right answer in 100 runs of 200 before, and in 126 of 200 then. It went
  the day after, when the program took over a part that a library had done.
- **Not every idea came together.** Which step of a query a name means was decided in five places, then six, then three. Which statements count as writes went from two places to three on the last day, and where a parenthesis closes from five to two and back to three.
- **Part of the growth is new work.** Up to 26 December, 32 of the 100 commits on the code say that they change an answer. Nobody has separated the rest from the price of the layout.
- **A detail closed the large circle.** One function in `main.rs`, which two files used, tied all fourteen together. Without that file there were two circles, of seven and of three.
- **It builds a little more slowly, and mostly answers sooner.** After the layout, a build of the program alone took 8% more processor time and 28% more memory. Its commands took 5% to 51% less processor time on 13 inputs; a request in JSON took less on six inputs and up to
  37% more on five, with up to 2.9 times the memory. The machine was busy with other work meanwhile, so trust the ratios more than the figures.

**This shows what changed, and not what caused it.** It is one project, over four days. There is no copy that agents tidied without four-loops. And whoever did the work had been given the list of these ten ideas and seven faults.

## Check it yourself

[This folder](README.md) holds the requests with their hidden cases, every word that an agent was given, the programs, a line of counts for each session, and what each reader said and why. The records of the sessions themselves are not there. [Its
rule](RULE.md) was committed before the first session that counts. From a clone of four-loops, this gives every number of the trial from these counts, and needs nothing but Python:

```bash
python3 evals/trial.py count
```

To run the trial again takes Claude Code and a few hours; [its guide](README.md#to-repeat-it) has the steps, with a rehearsal that is free.
