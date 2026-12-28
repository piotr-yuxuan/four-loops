# Commands

`four-loops <command> [options]`. A command works on the project of the current folder ([where the
project is](settings.md#where-the-project-is)); `init` makes the current folder one. `four-loops --help` lists the
commands, `four-loops <command> --help` gives the options of one, and `four-loops --version` the version.

| Command | Does | Described in |
|---|---|---|
| `init <rust\|python\|clojure>` | Gives the current folder, a new project or one that has code, all that four-loops needs. | [the template](template.md) |
| `check [--fresh]` | Says what is wrong with the project's concepts, and what awaits the owner. `--fresh` asks Alloy again what the cache already knows. | [below](#check) |
| `ask [<word or phrase>]` | Says what a word means here, and which names of the code hold it; without a word, lists every name. | [advice on names](advice.md#asking) |
| `keep <name> '<why>'` | Says why a name stays, on which a remark was given. | [advice on names](advice.md#saying-why-a-name-stays) |
| `page` | Writes again what is made from the entries: the page, the file of each concept's folder, the walls' configuration. | [below](#page) |
| `accept [<concept>]` | Shows the owner what awaits them, or one concept, and takes `yes` or `no`. | [acceptance](acceptance.md#accept) |
| `decline <concept>` | Removes, for the owner, the proposal of a concept. | [acceptance](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | Asks the owner a question, read on standard input, or about a claim that breaks. | [questions](questions.md#what-is-asked) |
| `question show [<id>]` | Shows a question, or each one that awaits the owner, without its recommendation until it is answered. | [questions](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | Takes the owner's answer or, with `--choice`, records what they said in conversation. | [questions](questions.md#answer) |
| `question withdraw <id>` | Removes a question that no longer matters. | [questions](questions.md#withdraw) |
| `journal` | Shows the owner what each part of four-loops did, and what came of it. | [the journal](journal.md#what-the-owner-reads) |
| `journal mark <number> <right\|wrong> [<words>]` | Marks an event right or wrong, for the owner. | [the journal](journal.md#a-mark) |
| `hook claude` | Answers Claude Code's hooks, one event in JSON on standard input. | [the hook](hook.md) |

Four of them are the owner's, need a terminal and refuse without one: `accept`, `decline`, `journal mark`, and `question
answer` without `--choice`. So does `question withdraw`, for a question that holds an answer or whose file does not read.

## The files that each writes

Paths are from the project's root. A command that is not here writes nothing in the project.

| Command | Writes | Removes |
|---|---|---|
| `init` | [the files of the template](template.md#the-files), none in the place of another | |
| `page` | `AGENTS.md` or [the file that the settings name](page.md#in-another-file), the `CLAUDE.md` of each concept's folder, `.four-loops/walls/` | |
| `accept` | `CONCEPT.md` and `CONCEPT.als` from their proposals, `.four-loops/accepted/`, the day on which an answer was followed, and all that `page` writes | the proposals accepted or declined; the record of a concept that is gone, the former one of a concept that a proposal renames, and a copy of a record |
| `decline` | for a concept that was only proposed, all that `page` writes | the proposals of the concept |
| `question ask`, `question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | that file |
| `hook claude` | that file too, when the owner answers in [Claude's dialog](questions.md#in-claudes-dialog), `AskUserQuestion` | |

`ask`, `keep`, `check`, `accept`, `decline`, `journal mark`, `hook` and the commands of `question` but `show` also add [what
happened](journal.md#what-is-recorded) to the journal, which lies in git's own folder and not in the project's tree.

`check`, `accept` and `question ask --claim` may ask Alloy, whose verdicts are kept outside the project, in [the user's
cache](environment.md).

## Exit statuses

| Status | Meaning |
|---|---|
| 0 | Passed, or done, also when something awaits the owner. |
| 1 | The check found an error, or a command refused what was asked of it. |
| 2 | The command cannot run: no `four-loops.toml`, settings that do not read, a name that nothing bears, or arguments that do not read. The reason is on standard error, and nothing on standard output, but for what `accept`, `decline` or `question answer` showed the owner before the error. |
| 3 | Undecided: `check` found no error, but some claims have [no verdict](claims.md#no-verdict). |

An error comes first: with errors and claims without a verdict, the status is 1. `hook` alone never exits with
2 ([the answer](hook.md#the-answer)).

Whoever reads the output may stop before its end, as in `four-loops ask | head -2`: what is left is thrown away without a word,
the command does the rest of its work, and its status is the same. Any other error of writing, such as that of a full
disk, stops it.

## check

`four-loops check` reads the [entry](entry.md) of each concept, finds the concepts that share a
name, compares each concept with what the owner [accepted](acceptance.md) of it, compares
[the page](page.md) and the files beside it with the entries, finds the imports that cross
[a wall](walls.md) and those that [will](walls.md#what-will-cross-a-wall), checks the
[claims](claims.md) of each concept that has some and those [across concepts](claims.md#claims-across-concepts), and looks
for the [questions](questions.md) of which something is left. It writes nothing in the tree; in git's own folder, [the
journal](journal.md#what-is-recorded) gets a line for each claim or import that changed since. Where a
proposal waits, the entry and the claims are read as proposed, and the page and the walls as they
stand without it.

```mermaid
flowchart LR
  subgraph order["found, and told, in this order"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"an error"| failed["failed: status 1"]
  order -->|"no error, and a claim<br/>without a verdict"| undecided["undecided: status 3"]
  order -->|"neither, whatever<br/>awaits the owner"| passed["passed: status 0"]
```

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
awaiting the owner: acceptance: Delivery was never accepted
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
error: claim: src/pantry/CONCEPT.als:7: not vacuous: put: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run put expect 0` says so
claims: 16 of 17 checks passed in 469 ms
walls: 7 files and 5 imports read, 1 file in no concept's folder: src/main.rs
failed: 3 errors; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

It prints, in this order:

1. One line per finding, `<level>: <area>: <message>`. The level is `error`, which fails the check,
   `awaiting the owner`, or `note`; neither of these fails it. The area is `entry`, `acceptance`, `page`,
   `wall`, `claim` or `question`. A message on a file names it by its path from the project's root, with its line
   when it has one. The case of [a claim that breaks](claims.md#a-claim-that-breaks) follows its line, on
   lines that begin with two spaces. A character that could hide a text is [shown escaped](acceptance.md#accept).
2. One line on all the claims: how many [checks](claims.md#the-checks) passed, and the milliseconds that
   Alloy took for them, those of an [earlier check](claims.md#the-cache) included. Where Alloy had nothing to check again, no
   time is given. With `--fresh` the solver and the version of Alloy follow, on which that time rests: `minisat with
   optimised natives, Alloy 6.2.0.202501090817`.
   It reads `claims: none` when there are none, and
   `claims: not checked: whether the sentences of each text hold together is not known` when Alloy gave no verdict at all.
3. One line on the walls, [the counts](walls.md#the-counts) of what was read, or `walls: none, since four-loops.toml names no
   folder for them` in a project [without walls](settings.md#words-without-walls).
4. The last line: `passed`, `failed:` with the number of errors, or `undecided:` with the number of
   concepts of which some claim has no verdict, where `TIES.als` counts as one concept more. Where nothing awaits the owner, a check that passes says so:
   `passed; nothing awaits the owner`. When something does, how much follows, then
   the commands that answer it, in the order in which to run them: `accept`, when a concept awaits, and
   `question answer` with the first question, when one does. The first command is whole, and runs from any
   folder. `accept` comes first, unless a question is open about a concept that awaits: the first such
   question then comes before it, since the answer may change the text to accept. A question is about a
   concept when its subject names it [as `accept` does](acceptance.md#accept). A claim that breaks is not
   counted: its question is.

With a concept that awaits and an open question about it, the last line is:

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` writes [the page](page.md), the `CLAUDE.md` of each concept's folder and [the walls'
configuration](walls.md#the-walls-on-a-server-without-four-loops), and prints one line for each file that it
changed, then what to do with them. In a project [without walls](settings.md#words-without-walls) it writes the page alone.

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

Where git ignores every file that it wrote, it speaks of no commit. A file that is in step is left alone; when all are, it says so. `four-loops accept` does the same after each
acceptance, and so does the owner's no to a concept that was only proposed.

It writes nothing at all, says why and exits 1 when a `CONCEPT.md` does not read, when the markers of the
page are [not one pair](page.md#where-the-page-stands), or when a file that it would write is a link or lies
in a folder that is one: what a link leads to may serve other projects. An `AGENTS.md` that leads to another file of the
project [is no such case](page.md#where-the-page-stands).
