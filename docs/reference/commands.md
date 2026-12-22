# Commands

`four-loops <command> [options]`. A command works on the project of the current folder ([where the
project is](settings.md#where-the-project-is)). `four-loops --help` lists the commands, and
`four-loops --version` gives the version.

| Command | Does |
|---|---|
| `check [--fresh]` | Says what is wrong with the project's concepts ([below](#check)). `--fresh` asks Alloy again what the cache already knows. |
| `accept [<concept>]` | Shows the owner what awaits them, and takes `yes` or `no` ([acceptance](acceptance.md#accept)). |
| `decline <concept>` | Removes, for the owner, the proposal of a concept ([acceptance](acceptance.md#decline)). |
| `question ask <id>` | Asks the owner a question, read on standard input ([questions](questions.md#what-is-asked)). |
| `question show [<id>]` | Shows a question, or each open one, without its recommendation ([questions](questions.md#show)). |
| `question answer <id>` | Takes the owner's answer, or records one with `--choice` and `--words` ([questions](questions.md#answer)). |
| `question withdraw <id>` | Removes a question that no longer matters ([questions](questions.md#withdraw)). |

`accept`, `decline` and `question answer` are the owner's: they need a terminal, and refuse without one.

## Exit statuses

| Status | Meaning |
|---|---|
| 0 | Passed, or done, also when something awaits the owner. |
| 1 | The check found an error, or a command refused what was asked of it. |
| 2 | The command cannot run: no `four-loops.toml`, settings that do not read, or arguments that do not. The reason is on standard error, and nothing on standard output. |
| 3 | Undecided: no error was found, but some claims have no verdict, because a command of Alloy passed its deadline or because no Alloy could be asked. |

An error comes first: with errors and claims without a verdict, the status is 1.

## check

`four-loops check` reads the [entry](entry.md) of each concept, finds the concepts that share a
name, compares each concept with what the owner [accepted](acceptance.md) of it, checks the
[claims](claims.md) of each concept that has some, and looks for the [questions](questions.md) of
which something is left. It writes nothing in the project. Where a proposal waits, the entry and
the claims are read as proposed.

```console
$ four-loops check
error: entry: src/run/CONCEPT.md:29: "job:" says nothing after its colon or its comma: write "job: say <replacement>", "job: <why>" or "job" alone
awaiting the owner: acceptance: Loan was never accepted
error: claim: src/shelf/CONCEPT.als: not vacuous: Book: no instance has it non-empty, up to scope 5
claims: 12 of 13 checks passed in 310 ms, minisat with optimised natives, Alloy 6.2.0, ran
failed: 2 errors; 1 awaits the owner: `cd '/home/me/library' && four-loops accept`
```

It prints, in this order:

1. One line per finding, `<level>: <area>: <message>`. The level is `error`, which fails the check,
   `awaiting the owner`, or `note`; neither of these fails it. The area is `entry`, `acceptance`, `claim` or
   `question`. A message on a file names it by its path from the project's root, with its line
   when it has one. A character that could hide a text is [shown escaped](acceptance.md#accept).
2. One line on the claims of all the concepts: how many checks passed, the milliseconds that Alloy
   took for them, the solver, and `ran`, or `cached` when no claim had to be checked again. It reads
   `claims: none` when no concept has claims, and `claims: not checked` when Alloy gave no verdict
   at all.
3. The verdict: `passed`, `failed:` with the number of errors, or `undecided:` with the number of
   concepts of which some claim has no verdict. When something awaits the owner, how much follows, with the
   whole command that answers it, from any folder: `accept` or, when only questions wait, `question
   answer` with the first of them.
