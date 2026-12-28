# Measured on a public project

**Reworked with four-loops for four days, a public program now decides ten of its ideas in 17 places, where it had taken 32, and none of its seven known faults is left.**

The program is [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), in Rust, which says from the text of SQL which columns reach which. Its history is open, so that you can count all this again.

## A project comes together

From 23 to 27 December 2026, agents laid it out by five ideas with its owner, who is that of four-loops too. They used its words, walls and claims together.

| | Before | Four days later |
|---|---|---|
| Places that decide ten ideas, each of which had more than one | 32 | 17 |
| Known faults, of seven | 7 | 0 |
| Tests that pass | 507 of 508 | 861 of 861 |
| Lines of the longest function | 116 | 79 |
| Files and folders of `src/` that import each other in a circle | 14 of 14 | 2 of 16 |
| Lines of code, new features among them | 4,302 | 8,102 |

It is one project, tidied by agents who had been given the list of these ideas and faults: this shows what changed, and not that four-loops alone changed it. The gains did not all come with the layout: when it was done,
on 26 December, the ideas still had 24 places and four faults were left. The rest came the day after, with more work: a new core, [ten times as fast](what-it-brings.md#code-comes-together) as the old one.

## Agents on short requests

**At requests made to trap them, agents with the page of four-loops did what was asked and kept the idea in one place in 39 of 48 changes; with the whole of it, but for the hook's word after an edit, in 38 of 48; on their own, in 36 of 48.** By the measure fixed beforehand this shows no difference: the requests were too easy, and
trapped too few agents to tell.

```mermaid
flowchart TD
    project["The same program, laid out by its five ideas"] --> requests["21 requests, by agents who saw no word on these ideas"]
    requests --> rule["What decides is written down first"]
    rule --> own["on their own"]
    rule --> page["with the page"]
    rule --> all["with the whole, but for<br>the hook after an edit"]
    own --> readers["Two blind readers of each change:<br>has the idea still one place?"]
    page --> readers
    all --> readers
```

- **What was tried.** Agents of Claude Opus 5.6 were given each request alone, in a closed copy. Sixteen of the 21 requests were made to trap them: the program held already, in one place, an idea that they needed. Each of the sixteen was given three times in each way.
- **What went well in all three ways.** All 159 changes did what was asked, by hidden cases, and no agent joined two things that ought to stay apart.
- **What was not tried.** That hook speaks of a new name after an edit by Claude Code's own tools, and these agents all edited from the shell, so that it never spoke. A short request also says nothing of what walls and claims bring over long work.

## Count it again

This gives every number of the trial from the counts that are kept, and needs nothing but Python:

```bash
python3 evals/trial.py count
```

[`evals/`](../../evals/README.md) holds the requests, the programs and the counts, and says how to run both measurements again. [The whole record](../../evals/RESULTS.md) has every table, [the rule](../../evals/RULE.md) was committed before the first
session that counts. Agents designed the trial and did all the judging: no person has checked it.
