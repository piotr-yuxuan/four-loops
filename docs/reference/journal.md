# The journal

The journal is the record of what each part of four-loops did and of what came of it. The owner reads it with `four-loops journal`, and
marks an event right or wrong, to [find out whether four-loops helps](../how-to/find-out-whether-it-helps.md).

| To know | Read |
|---|---|
| in which file it is, and who shares it | [Where it lies](#where-it-lies) |
| what the keys of a line hold | [A line](#a-line), and [the keys of an answer and of a mark](#the-keys-of-an-answer-and-of-a-mark) |
| which events are recorded, and when | [What is recorded](#what-is-recorded) |
| what `four-loops journal` prints, and what each count holds | [What the owner reads](#what-the-owner-reads) |
| how an event is marked | [A mark](#a-mark), by [its number](#the-number-of-an-event) |
| how the file is written, and what of it is passed over | [How a line is written](#how-a-line-is-written), [a line that does not read](#a-line-that-does-not-read) |

## Where it lies

The journal is the file `four-loops/journal.jsonl` in the common folder of the git repository, the one that `git rev-parse
--git-common-dir` prints: `.git/four-loops/journal.jsonl` in an ordinary clone. It is therefore never committed, the
worktrees of a clone share it, and it stays when one of them is removed. A submodule has its own. Nothing is sent
anywhere.

Outside git there is no journal, and nothing is recorded.

## A line

Each event is one line, a JSON object:

```json
{"at":"2026-12-22T14:03:11Z","what":"remark given","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here."}
{"at":"2026-12-22T14:09:40Z","what":"remark asked","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order"}
{"at":"2026-12-22T14:10:02Z","what":"remark kept","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"The bank calls it so."}
{"at":"2026-12-22T15:20:00Z","what":"claim broken","root":"/home/me/groceries","name":"PaidOnce","concept":"Order","said":"An order is paid at noon, and again at one."}
{"at":"2026-12-22T15:24:30Z","what":"question asked","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"claim PaidOnce"}
{"at":"2026-12-23T08:02:19Z","what":"question answered","choice":"1","recommended":true,"claim":"PaidOnce","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"I would have ordered again by then."}
{"at":"2026-12-23T08:31:07Z","what":"entry accepted","root":"/home/me/groceries","concept":"Order"}
{"at":"2026-12-23T08:31:44Z","what":"claim holds","root":"/home/me/groceries","name":"PaidOnce","concept":"Order"}
{"at":"2026-12-23T18:00:05Z","what":"mark","event":1,"mark":"wrong","said":"The word is the bank's."}
```

The keys come in this order, and one without a value is left out:

| Key | Holds |
|---|---|
| `at` | when, in universal time, to the second |
| `what` | what happened: one of the values [below](#what-is-recorded) |
| those of one value of `what` alone | they follow it, and are given [below](#the-keys-of-an-answer-and-of-a-mark) |
| `session` | the session of the coding agent, where one is known: the one that [the hook](hook.md) is told, or for a command that of the variable `CLAUDE_CODE_SESSION_ID`, which Claude Code sets in its shell |
| `agent` | the subagent, when one did it |
| `root` | the absolute path of the project, in its worktree |
| `file` | the file, from `root`, with `/` |
| `line` | the line in that file, from 1 |
| `name` | the name that it is about: that of the code, of the claim or of the question |
| `word` | the word that the name holds, or the word asked |
| `concept` | the concept, by its title; left out for a claim [across concepts](claims.md#claims-across-concepts) |
| `said` | the remark, the reason, the counterexample, or the owner's words |

## What is recorded

The first word of `what` is the part of the tool by which the journal counts.

| `what` | When |
|---|---|
| `remark given` | An agent is given [a remark on a name](advice.md#a-remark-on-a-name) that it adds; `said` is the remark. The same remark, given again to the same agent before it has ended, as when the name is taken out and written again, leaves another line, and is still one remark: it [counts](#what-the-owner-reads) once. |
| `remark asked` | At the end of its turn, the agent is asked to mend the name or to say why it stays. |
| `remark mended` | At the end of its turn, the name no longer stands in its file. |
| `remark kept` | The agent [said why](advice.md#saying-why-a-name-stays) the name stays; `said` is the reason. |
| `remark unanswered` | The agent was asked, and ended its turn again with the name there and no reason. |
| `word asked` | Somebody [asked](advice.md#asking) what a word means; `word` is the word or the phrase. To [list every name](advice.md#without-a-word) asks no word, and is not recorded. |
| `claim broken` | [A claim](claims.md) breaks that did not break before; `name` is the claim, `said` the counterexample. |
| `claim holds` | A claim that broke holds again. |
| `question asked` | [A question](questions.md) is put to the owner, or an answer is taken back by `not yet`; `name` is its id, `concept` its subject, `said` where it came from. |
| `question answered` | The owner answered; `said` is their words. Another answer to the same question is another line. |
| `question withdrawn` | The question was removed. |
| `entry accepted` | The owner accepted the text of a concept; `said` is their words. |
| `entry declined` | The owner declined it; `said` is their words. |
| `wall crossed` | An import crosses [a wall](walls.md) that it did not cross before; `name` is what is imported, and `concept` the one whose folder holds the file or, for a file of the shared folder, the one imported. |
| `wall mended` | A crossing is gone. |
| `mark` | The owner marked an event; `said` is their words. |

`remark mended`, `remark kept` and `remark unanswered` end a remark. Each remark that ends has a line of its
own, even when one reason ends several. Whatever follows a remark repeats the keys that tell it, `agent`, `root`, `file`,
`line`, `name`, `word` and `concept`; its `session` is that of the remark, but for `remark kept`, which gives that of whoever
said why.

`four-loops check` records a claim and an import when they change, and not each time that it runs: a claim that stays
broken for three days, while the check runs fifty times, is one event. What changed is told from the last line on that claim, or
on that import in that file, in the same worktree. So a claim that breaks in two worktrees is two events, which [the
counts](#what-the-owner-reads) take for one break.

Whoever does what is recorded goes on when the journal cannot be written, without a word: the hook, `ask`, `check`,
`question`, `accept` and `decline`.

### The keys of an answer and of a mark

| `what` | Key | Holds |
|---|---|---|
| `question answered` | `choice` | `"1"`, `"2"` or `"neither"` |
| | `recommended` | whether the choice is the ending that was recommended; left out when nothing was |
| | `replaced` | `true` when the choice replaced another once the recommendation was shown, else left out |
| | `relayed` | `true` when an agent recorded what the owner said in conversation, else left out |
| | `claim` | the claim whose break raised the question, where one did |
| `mark` | `event` | the [number](#the-number-of-an-event) of the event that is marked |
| | `mark` | `"right"` or `"wrong"` |

## How a line is written

A line is appended whole, in one write, so that several sessions may write at once and lose nothing. The folder and
the file are made when they are missing. The newline comes before the line and not after it: a line cut short, as by a
full disk, then stays alone, and the next event does not join it. So the file begins with an empty line, and does
not end with a newline. The file is never written again from its start: no event is changed or removed.

## A line that does not read

A line that does not read is passed over, and stays in the file: one that was cut short, or one that another version
of four-loops wrote with a value of `what` that this one does not know, such as `remark dropped`, which an earlier one
wrote of a remark on an edit that was never made: that remark then shows as open. `four-loops journal` says how many there
are. A key that is not known is passed over too, and its line counts.

## The number of an event

The number of an event is the rank of its line from the start of the file, from 1. Empty lines have no rank; every
other line has one, a mark and a line that does not read included. As lines are only ever added at the end, a number never
changes.

## A mark

A mark is a line like any other, which names its event by the number. The last mark on an event counts. A mark on a
number that is no event's, such as that of another mark, counts for nothing.

`four-loops journal mark <number> <right|wrong> [<words>]` marks an event, and shows it with its mark. It is the owner's: it
needs a terminal, and [the hook](hook.md#what-a-shell-command-is-refused) refuses it to an agent. It exits 1, with the reason on
standard error, for a number that is no event's, outside git, and when the journal cannot be read or written.

## What the owner reads

`four-loops journal` prints the counts, then the last twenty events, of the git repository in which the current folder lies.
That need not be a project of four-loops. For the lines above, it prints:

```text
since 2026-12-22: 8 events
remarks: 1 given, 0 mended, 1 kept, 0 unanswered, 0 open; you marked 1: 0 right, 1 wrong
words: 0 asked
claims: 1 broken, 1 holding again; since they broke, 1 had the question answered, 1 the entry accepted
questions: 1 asked, 1 answered, 0 withdrawn, 0 open; 1 of 1 took the recommendation, 0 after seeing it
entries: 1 accepted, 0 declined
walls: 0 crossed, 0 mended
1  2026-12-22T14:03:11Z  remark given  TransactionManager (transaction, Order)  src/basket/checkout.py  wrong: The word is the bank's.
3  2026-12-22T14:10:02Z  remark kept  TransactionManager (transaction, Order)  src/basket/checkout.py
4  2026-12-22T15:20:00Z  claim broken  PaidOnce  -
5  2026-12-22T15:24:30Z  question asked  order-paid-once  -
6  2026-12-23T08:02:19Z  question answered  order-paid-once  -
7  2026-12-23T08:31:07Z  entry accepted  Order  -
8  2026-12-23T08:31:44Z  claim holds  PaidOnce  -
```

- **The first line** gives the day of the first event and the number of events, marks left out. When some lines do not
  read, it ends with their number: `since 2026-12-22: 8 events; not read: 2 lines`. Without any event it is `no event yet`, and
  nothing follows it but the lines that do not read, as in `no event yet; not read: 2 lines`.
- **A line for each part**, those that never spoke included. When the owner marked events of that part, the line ends with
  how many of them they marked, and how. An event marked twice counts once.
- **The last twenty events**, the oldest first: the number, `at`, `what`, the name or, without one, the word or else the
  concept, the file, and the mark with the owner's words. After the name that a remark is about come, between
  parentheses, the word that it holds and the concept that avoids or owns this word. A `-` stands for a subject or a file that is
  not there. A `remark asked` is left out, since it tells nothing to judge, and its number is passed over. What was said is not
  shown: the line of the file holds it, as `said`.

| Part | What its counts say |
|---|---|
| `remarks` | The remarks given and how each ended. *Open* are those that have not ended: the turn goes on, or it was interrupted, or the worktree is gone. That a remark was asked about is in the file, and neither in the counts nor in the list. |
| `words` | The words asked. |
| `claims` | How many times a claim broke, and how many times one held again. Then, of those breaks, after how many the question that the claim raised was answered, and after how many an entry of the same concept was accepted. This second half is left out when no claim broke. |
| `questions` | Each question once, by its id and the last thing that happened to it: *open* when it was asked and nothing more. Then, of the answers to a question that had a recommendation, how many chose it, and how many of these replaced another answer after the owner saw it. This second half is left out when there is no such answer. |
| `entries` | The entries accepted, and the proposals declined. |
| `walls` | The crossings that appeared, and those that went. |

A break of a claim, or a crossing of one import in one file, counts once whatever the number of worktrees where a check
finds it: from the first event that says so, until a check finds, in any of these worktrees, that the claim holds again, or
that the crossing is gone. One that is mended in a worktree therefore counts again when a new worktree, made before the
change reached its branch, finds it once more. A check in a worktree where none had found the break records nothing,
and does not end it.

Two things the counts cannot tell apart:

- **Two projects of one repository**, each with its own `four-loops.toml`, are counted together. A claim, an import or a question
  that has the same names in both counts as one: a break of `PaidOnce`, of a concept *Order*, in the one and then in the other is one
  break.
- **A break left in a worktree that is thrown away** is never mended there. When the same claim breaks again, weeks later and
  for another reason, the later break is taken for the first, and adds nothing to the count. So it goes on until the claim is
  mended in a worktree where a check found it broken. The same is true of a crossing.

Outside git it prints `no journal: this folder is in no git repository`, with status 0.
