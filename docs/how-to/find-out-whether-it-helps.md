# Find out whether it helps

At the end of this guide you know, from what happened in your project, which parts of four-loops help there and which only take room,
and what to change. You need it after some weeks of use, when an impression is all that you have. four-loops kept a journal
meanwhile, and you judge a few lines of it. For what was found in other projects, read [what it brings](../why/what-it-brings.md).

The example is `photos`, a project in Python that has had its concepts for three weeks.

## Read the journal

Run this at a terminal, anywhere in the repository:

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open
words: 21 asked
claims: 3 broken, 2 holding again; since they broke, 2 had the question answered, 2 the entry accepted
questions: 4 asked, 3 answered, 0 withdrawn, 1 open; 2 of 3 took the recommendation, 1 after seeing it
entries: 2 accepted, 1 declined
walls: 1 crossed, 1 mended
...
72  2026-12-21T16:40:12Z  remark given  ImportResult (result, Run)  src/photos/importing/session.py
74  2026-12-21T16:45:31Z  remark kept  ImportResult (result, Run)  src/photos/importing/session.py
```

- **Each of the first lines is a part of the tool**: how often that part spoke, then what came of it.
- **Under them come the last twenty events**, each with its number. A remark's line gives the name, then between
  parentheses the word that it holds and the concept that has something to say of this word. The number 73 is
  missing: it says only that the agent was asked about the remark, and the list leaves that out.

<details><summary>The journal holds no remark, or many that stay open</summary>

There is nothing to start: each command, and the hook of Claude Code, adds a line when something happens. The
journal lies in git's own folder, `.git/four-loops/journal.jsonl`, so it is never committed, and nobody else has it.

But Claude Code must call the hook at two moments: once an agent has written a name, and at the end of its turn. A project that was
set up by an earlier four-loops lacks one of them, or both, and its journal then holds no remark, or never learns what became of
one. Run `init` again, with the language that you gave the first time. It adds what is missing, and changes nothing else:

```console
$ four-loops init python
...
completed: .claude/settings.json
...
```

Start a new session of Claude Code for the hook to take effect.

</details>

## Ask each part one question

A remark is what an agent is told of a word in a name that it has just written. The line `remarks:` counts what became of each,
and calls *open* one that has not ended, as while the turn goes on:

```mermaid
flowchart TD
  G["given: the agent is told what a word means here"] --> E{"When its turn ends, what has become of the name?"}
  E -->|"it is gone"| M["mended"]
  E -->|"it stands, and the agent has said why"| K["kept"]
  E -->|"it stands, without a reason"| A["The agent is asked once: rename it, or say why it stays"]
  A -->|"it renames"| M
  A -->|"it says why"| K
  A -->|"it does neither"| U["unanswered"]
```

- **Remarks: did the agent mend the name?** Here seven names of fifteen no longer stand where the remark found them. Most were
  probably changed because of it, but the journal cannot tell why a name went: the file may have been moved, or somebody else
  may have removed the name. The five that were kept are not failures: the agent gave a reason, and [further
  down](#read-why-names-were-kept) you see whether it was a good one. A name that is written again after a reason was given for
  it counts as kept once more. Many *unanswered* ones mean that agents end their turn without listening.
- **Words: do agents ask before they name something?** The page tells them to. If this stays at 0, they do not.
- **Claims: did anything change after Alloy said no?** A claim that breaks is worth something when you answered its
  question, or accepted a new text of its entry. One that broke, with nothing after it, was noise, or still waits.
- **Questions: did you choose, or only agree?** If you take the recommendation each time, and more and more often after
  seeing it, then you no longer decide. Ask for fewer questions, about things that matter more to you.
- **Walls: was the crossing mended?** One that appears and goes is an agent that was told where its code belongs.

A part that says 0 everywhere has cost you something, if only a line on the page, and has given nothing yet.

## Mark a few events

Take a few remarks from the list, look at the name in its file, and mark each by its number. The counts say what followed a remark.
Only you know whether the remark was right, for an agent may well obey a wrong one:

```console
$ four-loops journal mark 72 wrong "The server sends a result, and we name it as it does."
72  2026-12-21T16:40:12Z  remark given  ImportResult (result, Run)  src/photos/importing/session.py  wrong: The server sends a result, and we name it as it does.
```

`right` or `wrong` is enough; the words are for you, in some weeks. Marked by mistake? Mark it again: the last mark
counts. An agent cannot do this for you.

Ten marks tell more than a hundred events without any. The line of each part then ends with them:

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open; you marked 10: 8 right, 2 wrong
...
```

## Read why names were kept

List the reasons from the journal's file, since `four-loops journal` shows none and stops after twenty events. Each line of the file
is an event, and `said`, at the end of the line, is the reason:

```console
$ grep . "$(git rev-parse --git-common-dir)/four-loops/journal.jsonl" | grep -n '"remark kept"'
...
74:{"at":"2026-12-21T16:45:31Z","what":"remark kept",...,"name":"ImportResult","word":"result","concept":"Run","said":"The server calls it so."}
```

The number at the start is that of the event, by which you mark it. With `"remark given"` in place of `"remark kept"`,
the same command lists every remark, the oldest too, each with what the agent was told.

## Act on it

- **Remarks on one word are wrong again and again.** The entry avoids a word that the project needs. Ask an agent to
  propose the entry [without that word](change-what-a-concept-means.md), or with a note that says when it is right.
- **Remarks are kept again and again, for the same reason**, as the command above shows. That reason belongs in the entry, where
  every agent reads it.
- **A claim breaks and nothing follows.** Look at what waits, with `four-loops check`, and [answer the
  question](answer-a-question.md).
- **A part never helps.** Leave it out: a concept needs no claims, and an entry may avoid no word.

## See also

- [The journal](../reference/journal.md): each kind of event, and exactly what each count holds.
- [Advice on names](../reference/advice.md#at-the-end-of-a-turn): what an agent is asked at the end of its turn.
