# Your first word

In this lesson you take a small program in which one idea has two names, write down what that idea is, and see what every agent will
read before it next touches the code. It is the first of the [three ways](../../README.md#choose-your-way) to use four-loops, the words alone: no code
moves, and nothing but the `four-loops` binary is needed.

It takes about ten minutes. You need `git` and [`four-loops`](../how-to/install-four-loops.md), neither Java nor Python, and no agent today.

```mermaid
flowchart LR
  a["1. A program with<br/>two names for one idea"] --> b["2. Tell four-loops<br/>where the words are"]
  b --> c["3. Say what<br/>the idea is"] --> d["4. Make it yours:<br/><b>accept</b>"]
  d --> e["5. See what<br/>agents read"] --> f["6. Find the other name:<br/><b>ask</b>"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for what is left out or differs on your machine.
Where a file is shown, save it whole, under the path that stands above it.

## 1. Meet the program

`billing` asks customers for what they owe. Two agents wrote it, some weeks apart. Make its folder:

```console
$ git init -q billing
$ cd billing
```

The first agent wrote this:

`src/billing/invoices.py`:

```python
"""What a customer owes."""

from dataclasses import dataclass


@dataclass
class Invoice:
    customer: str
    amount: int
```

The second was asked to remind the customers who have not paid:

`src/billing/reminders.py`:

```python
"""Reminders to customers who have not paid."""

from dataclasses import dataclass


@dataclass
class Bill:
    client: str
    total: int


def reminder(bill: Bill) -> str:
    return f"Dear {bill.client}, {bill.total} is still due."
```

```console
$ git add -A
$ git commit -q -m "Bill the customers"
```

**Question 1.** Nothing here is broken. Which question can this program answer in two ways, and what will go wrong the day somebody adds a currency to
`Invoice`?

<details><summary>Answer</summary>

*What does a customer owe?* An `Invoice` says so, and so does a `Bill`: one idea under two names, with `customer` and `client`, `amount` and `total` in its wake.
The day `Invoice` gets a currency, reminders go on without one. Every test passes, since each type does what its author meant.

</details>

## 2. Tell four-loops where the words are

The words of the project need a place. One line of settings names it:

`four-loops.toml`:

```toml
concepts = "docs/words"
```

It names nothing else, so the project has words, and no rule on where its code goes. Somebody must answer for the words. Say who, in the file that agents are sent to:

`docs/words/README.md`:

```markdown
# The words of billing

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

For this lesson, you are Ada.

## 3. Say what the idea is

four-loops calls the idea a **concept**, and the file that says what it means its **entry**. Read this one as you save it. There is no code in it, and nothing
that only a programmer could judge:

`docs/words/invoice/CONCEPT.md`:

```markdown
# Invoice

## Purpose

Ask a customer for what they owe, so that nobody pays twice.

## Operational principle

After an invoice is sent, the customer pays it once. A second payment of it is given back.

## State

- For each invoice: its customer, its amount and, once it is paid, the day.

## Actions

- send (invoice): the customer is asked for its amount.
- pay (invoice): it is paid, once.

## Words to use

- invoice
- customer: whoever owes the amount

## Words to avoid

- bill: say invoice
- client: say customer

## What it is not

A receipt, which says that something was paid.

## Done here and nowhere else

Deciding what a customer owes.
```

- **The purpose** says what the idea is for, to somebody who has never seen the program.
- **The operational principle** is a short story in which it does its work.
- **The words to avoid** are the ones that an agent would reach for.

**Question 2.** Which sentence of this entry decides something that neither type of the program says anywhere?

<details><summary>Answer</summary>

*A second payment of it is given back.* An agent asked to record payments would have had to guess, and might have added the second payment to the next invoice. The entry is the place where you
say it before anybody guesses.

</details>

The entry is written, and it is not yours yet: four-loops cannot know that it was you who wrote it.

## 4. Make it yours

`four-loops accept` shows you the whole text, then waits at a `>`. By typing `yes` you say that these sentences are what you mean. Words after the *yes* are kept with it:

```console
$ four-loops accept

Invoice, in docs/words/invoice/ (1 of 1)
...
> yes, a customer is asked once
Accepted: Invoice.
...
```

Keep it in git, with what was written along with it:

```console
$ git add -A
$ git commit -q -m "Say what an invoice is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

The last line is the one to look at. *Claims* and *walls* belong to the two other ways, and this project has neither.

**Question 3.** Next month an agent changes *A second payment of it is given back* to *is kept for the next invoice*, and commits it with a clear message. What will tell you?

<details><summary>Answer</summary>

`four-loops check` will, at its next run. Your acceptance holds a digest of the text to which you said yes, so that any other text shows as `Invoice changed since` that day, and awaits you. The check
passes all the same, since only you can say whether the change is right. [Why only you accept a meaning](../why/why-only-you-accept.md) tells the rest.

</details>

## 5. See what agents read

Your yes also wrote a line in `AGENTS.md`, the file that coding agents read when they start:

```console
$ grep "Invoice" AGENTS.md
- **Invoice** (`docs/words/invoice/`): ask a customer for what they owe, so that nobody pays twice. Avoid: bill (say invoice), client (say customer). Done by it alone: deciding what a customer owes.
```

Above that line stand a few rules, the same in every project that takes the words alone. One of them might have stopped the second agent:

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

Nobody edits this page by hand: it is written from the entries, and the check says when it is out of step.

Where a `CLAUDE.md`, a `.claude/CLAUDE.md` or a `CLAUDE.local.md` stands in the project or in a folder above it, Claude Code reads that and not `AGENTS.md`, unless a line of it says
`@AGENTS.md`. `billing` has none of its own.

## 6. Find the other name

The words are right, and the code is not yet. Ask where it still says the other one:

```console
$ four-loops ask bill
*Invoice* (docs/words/invoice/) avoids *bill*, says *invoice*: ask a customer for what they owe, so that nobody pays twice
names that hold it (methods and constants are not read):
src/billing/reminders.py:7: Bill (class)
```

It gives the meaning, then each place in the code. An agent may ask the same, before it names something.

**Question 4.** You could rename `Bill` to `Invoice` in `reminders.py`. Why would that not be enough?

<details><summary>Answer</summary>

There would still be two types for one idea, now under one name, which is harder to see. The reminder has to use the `Invoice` that is there.

</details>

So the second type goes, and the reminder takes the first:

`src/billing/reminders.py`:

```python
"""Reminders to customers who have not paid."""

from billing.invoices import Invoice


def reminder(invoice: Invoice) -> str:
    return f"Dear {invoice.customer}, {invoice.amount} is still due."
```

```console
$ git commit -q -a -m "Remind customers of their invoices"
```

A currency added to `Invoice` now reaches the reminders too.

## What you can do now

- **Give any project its first word**: a line of settings, an entry, your yes.
- **Read what your agents read**, and find where the code says something else.
- **Take it all out again**: `four-loops.toml`, `docs/words/`, `.four-loops/`, the page in `AGENTS.md` from one marker to the other, and the journal, `.git/four-loops/`. Nothing else was written.

In a project of your own, take the one word that your agents get wrong today, and no more. Then:

- [Take the words alone](../how-to/take-the-words-alone.md) says how to keep them to yourself, outside git, where the project belongs to others too.
- [A new project in Python](a-new-project-in-python.md) goes on to the second way, in which each idea also has one place in the code.
- [What it brings](../why/what-it-brings.md) says what was measured of all this, and what was not.
