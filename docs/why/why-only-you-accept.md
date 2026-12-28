# Why only you accept a meaning

**An agent may write the code, the tests, the draft of an entry and a proposal to change one. It may not say *yes, this is what we mean*.**
That is kept for you, at a terminal, because a changed meaning is the one fault that leaves no trace in a project: every file agrees with
every other, and only you are wrong about your own program.

## A change that nobody would notice

The entry of *Order* holds the sentence *An order is paid once*. You ask an agent to let people add milk to an order that they have paid for, and the simplest code
opens the paid order again. Suppose that the agent may edit the entry:

1. It changes the sentence to *An order may be paid more than once*, so that text and code agree.
2. It changes the claim that states the sentence, so that the check passes.
3. It commits the three together, with a clear message.

Now look for the fault. The code does what you asked, the entry describes the code, and the claims hold. No tool can find anything wrong.

**One thing disagrees, and it is in your head.** You still believe that an order is paid once. When you next read "paid on Tuesday", you will take it that
nothing was paid on Monday, and you will give your next instruction on an idea that the program no longer has.

So the entry is more than documentation. It is the place where the program and your idea of it are known to agree, because the last thing that
happened to that text was that you read it and said yes.

## From a proposal to your yes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-yes-dark.svg">
  <img alt="A proposed text becomes the accepted one when you type yes, and is gone when you type no. An accepted text that somebody edits without you shows as changed, until you read it and type yes." src="../diagrams/your-yes-light.svg">
</picture>

While a proposal waits, every agent goes on with the text that you accepted.

## A yes has to mean something

A yes that is given without understanding is worse than none, since everybody will rely on it. And people who do not quite see a general
statement lean towards approving it: of sixty-two who were asked whether a formal text kept a robot safe, 45% of the answers were right, and
the errors leaned towards yes ([Siu and others](https://arxiv.org/abs/2305.17258)). Four habits of the tool come from this:

- **You are asked with a case, not with a rule.**
  Not "may a paid order be reopened?", but Monday's eggs, the milk that you add on Tuesday, and the two lists that you might see on
  Wednesday. In one experiment, on the tasks where the two ways of asking differed most, those who judged cases were right about 70% of the time, and those who chose between
  texts 22 to 40% ([Prasad and others](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2026.22), the authors of the tool
  that was tried).

- **You may refuse both endings.** `neither` is an answer, and so is `not yet`.

- **The recommendation comes after your answer.**
  A suggestion that is shown first tends to be followed, good or bad. People who had to form their own view first, or to ask or wait for the suggestion, accepted 48% of the wrong
  ones, against 64% ([Buçinca and others](https://arxiv.org/abs/2102.09692)). The question's file holds it in clear, since nothing in your own repository is
  hidden from you: answer first, then read the file.

- **You are shown exactly what you accept**, and what you were shown is what is recorded.

An answer is not yet an acceptance. It chooses between two endings; an agent then writes the sentence, and might write it badly. The second step
shows you the text itself.

**To type `yes`, you must have understood the sentences of the entry, and nothing else on the screen.** Claims are shown too, in Alloy, for a program
to try to break: you need not read them. If a sentence of the entry escapes you, type nothing, and ask the agent for a smaller case.

## Why waiting is not failing

**What awaits you never fails `four-loops check`.** Were it to fail, a sentence proposed at two in the morning would stop all work until you wake, and
you would type `yes` to set it going again, which is the worst reason for a yes.

- The check says at every run that something waits, and its last line gives the command that answers it.
- **con:** work that needs the new meaning waits, or is done on a guess that you may refuse.
- **con:** nothing but your attention shortens the list. A list that grows week after week says that the entries hold too much, or that you
  are asked too early.

What needs no decision of yours does fail: an entry that does not read, a page out of step, an import that crosses a wall, and a claim that breaks,
until somebody has asked you about it.

## What stops an agent, and what does not

This is so once `four-loops init` has set the project up. With [the words alone](../how-to/take-the-words-alone.md#know-what-is-not-there) nothing refuses an edit, and the last row holds for all of them.

| An agent tries to | What happens |
|---|---|
| edit an entry or its claims with Claude Code's own tools | Refused by the deny rules of the project's `.claude/settings.json`, even where four-loops is not installed. They cover the folders right below that of the concepts; a deeper entry, such as `src/groceries/basket/CONCEPT.md` where the concepts are in `src/`, is guarded by [the hook](../reference/hook.md#beside-the-deny-rules) alone. |
| write one from the shell, by `sed -i`, `>`, `mv` or `git restore` | Refused by [the hook](../reference/hook.md), which reads the command and tells the agent to propose. |
| run `four-loops accept` or `four-loops decline` | Refused by the hook, and by the command itself, which wants a terminal and finds none. |
| write the entry from a script of its own, in a session that was not started at the project's root, or as another agent than Claude Code | **Not stopped.** The entry is changed. |

- **A change that was not stopped is found.**
  `.four-loops/accepted/` keeps a digest of the text to which you said yes, and `check` compares it each time:

  ```console
  awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
  ```

- **It is found, and not undone.** Until you look, agents may read the changed text. `git diff` shows the change.

- **An agent that set out to deceive could forge your yes.**
  It can do on your machine whatever you can, such as run `accept` inside a program that imitates a terminal. Git is what is left: an acceptance is a
  change to a file, in a commit, signed if you sign yours. One that you do not remember was not yours.

The protection is made for drift, not for malice. Agents are asked for something, find a sentence in the way, and are obliging. Against that, a
refusal that says what to do instead is nearly always enough.

## What it does not protect

- **Your own haste.** You may type `yes` nine times without reading, and nine acceptances are recorded.
- **The code.** You accept what a word means, and not that the program keeps to it. For that you have tests, reviews and the walls.
- **What nobody proposed.** If an idea has come into the code without any entry, nothing awaits you.

The commands stand in the reference: [acceptance](../reference/acceptance.md) and [questions](../reference/questions.md).
