# Questions

A decision that is the owner's reaches them as a question: one small case with two endings. They choose
one, and only then see what the asker recommends. Their answer is kept.

```mermaid
stateDiagram-v2
  state "open" as Open
  state "answered through an agent" as Relayed
  state "answered by the owner" as Answered
  state "followed" as Followed
  [*] --> Open: question ask
  Open --> Answered: the owner answers
  Open --> Relayed: an agent records<br/>what they said
  Relayed --> Answered: the owner confirms it,<br/>or answers otherwise
  Answered --> Open: not yet
  Relayed --> Open: not yet
  Answered --> Followed: an accepted entry<br/>holds its sentence
  Relayed --> Followed: the owner accepts<br/>a text with its sentence
  Followed --> Answered: the owner answers anew
  Followed --> Open: not yet
```

`question withdraw` removes a question in any of these states; only the owner removes one that holds an answer.

| To know | Read |
|---|---|
| how to ask one | [What is asked](#what-is-asked), and [of a claim that breaks](#a-claim-that-breaks) |
| what its file holds | [The file](#the-file) |
| how the owner reads and answers it | [show](#show), [answer](#answer), and [in Claude's dialog](#in-claudes-dialog) |
| how to be rid of it | [withdraw](#withdraw) |
| what `check` says of it, and what is still to be done | [What follows from an answer](#what-follows-from-an-answer) |
| what a command exits with | [Exit statuses](#exit-statuses) |

## What is asked

`four-loops question ask <id>` reads the question on standard input, in TOML:

```toml
about = "Order"
from = "checkout.py:41 and receipt.py:17 disagree"
case = """
The network fails at noon while Ada pays, so that her order shows as not paid. At one the bank, which was still at
work, says that it took the money. You choose what the list of orders says from then on."""

[[ending]]
happens = """
Not paid: what the bank says at one is refused. Whoever read it at half past twelve can rely on it, but the money
has to go back, and an order that was paid has to be paid again."""
says = "A payment that failed is never taken up again: what is said after is refused."

[[ending]]
happens = """
Paid: the last word counts. Nothing has to be paid again, but whoever read 'not paid' at half past twelve, and
placed a new order, now gets everything twice."""
says = "A payment that failed may still be said to have gone through."

[recommendation]
ending = 1
because = "Whoever read 'not paid' at half past twelve may already have placed a new order."
```

| Key | | Holds |
|---|---|---|
| `about` | required | the subject, such as the name of a concept |
| `from` | required | where the question came from |
| `case` | required | the case, told by what one sees or types |
| `[[ending]]` | two of them | `happens`, what then happens, whose first sentence is the line that the owner picks [in Claude's dialog](#in-claudes-dialog); and `says`, the sentence that the entry would hold, which may be left out |
| `[recommendation]` | may be left out | `ending`, 1 or 2, and `because`; no command shows it before the answer, but it lies in clear in [the file](#the-file) |

Any other key is refused, `asked` and `answer` included: these are four-loops' to write. A text that says nothing is
refused too: an ending without a sentence has no `says`.

The **id** is a few words that whoever asks chooses, such as `order-paid-once`: a letter or a digit, then letters,
digits, `.`, `_` and `-`, all of ASCII. An id that is already in use is refused. A question that was asked wrong, and that nobody
has answered, is [withdrawn](#withdraw) by whoever asked it, and asked anew under the same id: [the journal](journal.md) then counts
one question.

The command prints where the question is kept, and the whole command by which the owner answers it.

### A claim that breaks

`four-loops question ask <id> --claim order.PaidOnce` asks about [a claim that
breaks](claims.md#a-claim-that-breaks): the concept, named [as `accept` names it](acceptance.md#accept), then the
name of the claim. Standard input may then be empty, for this is what four-loops fills in:

| Key | Is |
|---|---|
| `about` | the title of the concept |
| `from` | `claim PaidOnce`, by which `check` knows that the claim was asked |
| `case` | that the claim breaks, with its sentence, then the counterexample in the lines that `check` prints, each a paragraph of its own |
| `[[ending]]` | *This cannot happen: the sentence stands, and the claims lack what forbids it.* and *This can happen: the sentence says too much.* |

What the input gives of `case` and of the two endings stands in the place of these: a case told as a story is
easier to judge than atoms. `about` and `from` are refused there. A `run` that breaks because it finds nothing
has no counterexample, nor has a `check` that expected one, and the two endings above say nothing of either, so that the
input must give the case and both endings.

A claim [across concepts](claims.md#claims-across-concepts) is not asked either way: where the code that joins them is
wrong, neither of the two endings would be true. Ask about the concept whose meaning is in doubt.

A claim that holds, or that nobody could check, is not asked. No claim is checked in a file that holds [a word of
time](claims.md#actions-over-two-moments) or [a carriage return alone](claims.md#the-file), nor in one whose facts
contradict each other: the refusal then says which of these it is.

## The file

The question is kept in `.four-loops/questions/<id>.toml`: what was asked, the day in `asked` and, once it is given,
the answer:

```toml
[answer]
on = 2026-12-23
choice = "1"
words = "I would have ordered again by then."
relayed = true
followed = 2026-12-24
```

| Key | Holds |
|---|---|
| `on` | the day of the answer |
| `choice` | `"1"`, `"2"` or `"neither"` |
| `words` | the owner's own words, when they gave some |
| `relayed` | `true` when an agent recorded what the owner said in conversation, else absent |
| `followed` | the day since which nothing more is to follow from the answer ([below](#what-follows-from-an-answer)) |

The recommendation lies there in clear from the start, so that the diff of a commit that holds the file shows it. The
owner answers the open questions before they read such a commit.

## show

`four-loops question show <id>` prints the case and its endings, each with the sentence that it says, if any: `The entry
would then say: "A payment that failed is never taken up again: what is said after is refused."` It says nothing of the recommendation, not even that
there is one, until the question is answered; then it prints the answer and the recommendation too. While the question
[awaits the owner](#what-follows-from-an-answer), it ends with the whole command by which they answer it. Without an id,
it prints so each question that awaits the owner: the open ones, and those that were answered through an agent and that
nothing else shows them.

## answer

`four-loops question answer <id>`, for the owner, at a terminal, shows the case and its endings, and takes one line: the
choice, then words if they like, such as `1, I would have ordered again by then.` What ends the choice is what ends the
`yes` of [`accept`](acceptance.md#accept): `1?` is no answer.

| Line | Does |
|---|---|
| `1`, `2` or `neither`, with words after it or not | Keeps the answer, then shows the recommendation, if there is one. |
| `not yet` | Leaves the question open, or opens it again. |
| anything else, an empty line included | Changes nothing. |

After the recommendation it takes a second line. An empty line, the end of the input, a line that is no answer or
the same choice without words keeps the answer and its words; another answer replaces it, its words included;
`not yet` opens the question again.

The owner may answer again a question that is already answered, whose answer is shown under the endings, and there too the
same choice without words keeps the words. That is also how they confirm an answer that an agent relayed: `relayed` then
goes. The screen says so:

```text
The answer kept until now: 2, on 2026-12-23, as an agent wrote it down: "Two copies."

Answer `1`, `2` or `neither`, with words after it if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and anything else changes nothing.
```

**In conversation.** An agent to which the owner gave their answer records it with `four-loops question answer <id> --choice
<choice> --words "<their words>"`, where the choice is `1`, `2`, `neither` or `not yet`. It needs no terminal, and marks the
answer as relayed. It prints what the agent is to tell the owner, in the words of [the notice after a dialog](#in-claudes-dialog):
the answer by the title of its ending, so that they see which one it was taken for, then the recommendation, where there is one.
For `not yet` it says only that the question is open. It never replaces an answer that the owner gave themself, at a terminal or in
Claude's dialog.

What is shown at the terminal is escaped, and what is typed before a prompt thrown away, as
[`accept`](acceptance.md#accept) says.

## In Claude's dialog

An agent in Claude Code puts a question to the owner in Claude's own dialog of choices, the tool `AskUserQuestion`. Its call
holds one question, whose text is the id, such as `order-paid-once`, and any two options. [The hook](hook.md#a-question-that-an-agent-puts)
then puts there the words of the question's file, and nothing of what the agent wrote:

| Part | Holds |
|---|---|
| header | `Question` |
| question | the case, each paragraph of it on one line; for a question that has an answer, the one kept until now, by the title of its ending; then `What then? If neither, type: neither, then what is.` |
| first option | `Not now`, with the text `Nothing changes.` |
| second and third options | what happens in an ending each, in their order: its first sentence is the title, and the rest, if any, the text under it. Where both begin with the same sentence, each is a title whole |

Nothing there says that there is a recommendation, nor what the question is about, where it comes from or which sentence the
entry would hold: [`show`](#show) prints these, and the owner reads the sentence when they [accept](acceptance.md#accept) the text that
holds it. What a terminal would obey or not show is escaped, as
[`accept`](acceptance.md#accept) says. Claude Code adds a row in which the owner types what they like. It offers no such dialog
to a subagent, nor in a session with nobody to ask, and refuses one whose two endings happen alike.

| Reply | Does |
|---|---|
| the title of an ending | Keeps that ending as the answer. |
| `neither`, with words after it or not | Keeps `neither`, with these words. |
| `Not now`, or no reply | Changes nothing: an answer kept until now stays. Nothing is said. |
| anything else, `1`, `2` and `not yet` included | Changes nothing. The agent is told so: if the owner settled the question in their own words, how to record them as [relayed](#answer), with the title of the ending that is `1` and of the one that is `2`, which stood in the second row and the third; or, if they had answered it themself before, to put it again. |

The answer is kept as at a terminal: it is the owner's own, not a relayed one, so that it confirms or replaces one that an agent
relayed; the same choice without words keeps the words; and a file that changed meanwhile is not written over. When the
question of the dialog is no longer, word for word, what the file gives, nothing is kept and nothing is said. A sentence that changed
meanwhile, which the dialog does not show, hinders no answer: the owner reads it when they accept. The call holds one
question, so that its one reply is the answer, whatever text Claude Code files it under; and a dialog that shows anything else, such as
a preview beside an ending, is no dialog of four-loops'.

Once an answer is kept, a notice tells the owner which, and only then what was recommended, if anything was:

```text
four-loops: Your answer is kept: Not paid: what the bank says at one is refused.
The recommendation was: Not paid: what the bank says at one is refused.
Its reason: Whoever read 'not paid' at half past twelve may already have placed a new order.
To change your answer, say so.
```

The agent is given the same, to tell the owner in its last message, then [what follows](#what-follows-from-an-answer). To change
an answer, the question is put in a dialog again.

That the answer is the owner's rests on Claude Code, which hands over what its user picked. A program that answers Claude's
dialogs in the owner's stead answers this one too, as a script can type at a terminal.

## withdraw

`four-loops question withdraw <id>` removes a question that no longer matters, or that is to be asked anew. One that holds an answer,
or whose file does not read, only the owner withdraws, at a terminal.

## What follows from an answer

An answer changes no entry by itself. `answer` ends by saying what follows:

- The ending chosen says a sentence: an agent writes it in the [proposal](acceptance.md) of the entry, with the claim that
  states it, for the owner to accept.
- It says none: the code is to change, and no entry does. When a claim that breaks raised the question, it is
  the claims, or the sentence that they state, that an agent mends in a proposal.
- `neither`: the owner's words say what is to follow.

Until then, [`four-loops check`](commands.md#check) gives one line for each question of which something is left, and passes
all the same:

| Line | When |
|---|---|
| `awaiting the owner: question: order-paid-once, about Order, is open` | no answer is given |
| `awaiting the owner: question: order-paid-once was answered through an agent` | the answer was relayed, and nothing else shows it to the owner: it says no sentence, or one that stood in the accepted entry already |
| `note: question: order-paid-once was answered, and no entry holds yet "..."` | the sentence chosen stands in no entry, as proposed where a proposal waits |

Once the owner has accepted a text that holds the sentence, the answer is marked `followed`, and nothing more is said of it,
even if they later accept another text without it. An answer that the owner gave themself is marked at once when the accepted entry
already holds its sentence.

A file that does not read is an error. So is one whose name is no id, such as the copy that a synchronizer of folders
leaves; the line then gives the command by which the owner withdraws it.

## Exit statuses

| Status | When |
|---|---|
| 0 | Done; for `answer` at a terminal, whatever the owner types. |
| 1 | Refused: what is asked is no question, its id is in use, the claim holds or has no verdict, `answer` without a terminal or `--choice`, an answer of the owner that an agent would replace, an answered question withdrawn without a terminal, a file that does not read or that changed meanwhile. |
| 2 | The project has no question, no concept or no claim of that name, or several concepts of it, the id or the choice does not read, or there is no project. |
