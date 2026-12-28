# A new project in Python

At the end of this lesson you can say in plain words what an idea of your program is, have every agent read those words
before it writes, and tell where a piece of code belongs when two ideas meet. You learn it on a small program that
does the shopping: you write it yourself, run into the wall between its two ideas, and join them in the right place.

four-loops keeps one short text for each idea of a program, which coding agents read before they write. There are [three
ways](../../README.md#choose-your-way) to use it, each of which holds the one before:

- **Words**: the texts alone. [Your first word](your-first-word.md) teaches this way, and is the shorter lesson.
- **Words and walls**: each idea has its folder too, and the check finds every import that leads from one into another.
  **This lesson teaches this way.**
- **Words, walls and claims**: a solver also tries to break some sentences of the texts. [An existing project in
  Rust](an-existing-project-in-rust.md) teaches it.

It takes about half an hour. You need `git`, `make`, Python 3.11 or later, and `four-loops`, with its Java and its
Alloy ([install four-loops](../how-to/install-four-loops.md)). Walls need neither of these two, but the example that
comes with a new project has claims, and the first check below does not pass without them. You need no agent today, and
no knowledge of four-loops.

This is the way through it:

```mermaid
flowchart LR
  accept["Accept the idea<br/>that comes with<br/>the project"] --> write["Write the text<br/>of a second idea"]
  write --> cross["Write its code:<br/>the check fails"]
  cross --> join["Join the ideas:<br/>the check passes"]
  join --> run["Run the<br/>program"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for something that is left
out, or that differs on your machine. Where a file is shown, save it whole, under the path that stands above it. Six
questions stand on the way: answer each of them for yourself before you open its answer, since the next step rests on it.

## Begin the project

Make a folder with a git repository in it, go there, and ask four-loops for a project in Python:

```console
$ git init -q groceries
$ cd groceries
$ four-loops init python
created: .claude/agents/careful-reader.md
...
created: tests/test_order.py
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

It names each file that it made. Three places matter today:

- `src/groceries/` is the program, with a folder for each of its ideas. There is one so far, `order/`.
- `AGENTS.md` is what a coding agent reads before anything else.
- `four-loops.toml` tells four-loops where to look:

```console
$ cat four-loops.toml
# Where four-loops finds this project's concepts; the paths are from this file.
concepts = "src/groceries"
syncs = "src/groceries/syncs"
shared = "src/groceries/shared"
```

Everything already works. Ask the project to check itself:

```console
$ make check
...
Ran 2 tests in ...

OK
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in ...
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

The tests ran first, then `four-loops check`. It passed, and it says that one thing awaits the owner. The
owner is you. The *claims* are the sentences that a solver has tried to break: they are for [another
day](../why/what-a-claim-is-worth.md). The *walls* stand between ideas, and you will run into one below.

Keep this beginning in git:

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## Read an idea, and make it yours

What awaits you is *Order*, the idea that came with the project. four-loops calls such an idea a **concept**,
and the file that says what it means its **entry**. Read this one through:

```console
$ cat src/groceries/order/CONCEPT.md
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when. An order is
paid once.

## State

- For each order: its items, when it was placed and, once it is paid, its payment.

## Actions

- place (items): a new order for these items waits to be paid.
- pay (order, payment): the order is paid, with this payment.

## Words to use

- order
- payment

## Words to avoid

- purchase: say order
- transaction: say payment
- status: say payment, once the order is paid

## What it is not

What somebody is still choosing, nor the delivery of what they bought.

## Done here and nowhere else

Deciding whether an order is paid.
```

There is no code in it, and nothing that only a programmer could judge. The purpose says what an order is for.
The *operational principle* is a short story in which it does its work. The last section says what no other
part of the program may do: decide whether an order is paid.

**Question 1.** An agent is asked to show what the last shopping cost. It is about to write a function `purchase_status`,
which returns `"paid"`, `"pending"` or `"partly paid"`. Which lines of this entry speak against it?

<details><summary>Answer</summary>

Three of them.

- **The name**: *purchase: say order*, and *status: say payment*.
- **The answers**: an order is paid, *once*, or it waits to be. There is no *partly paid*.
- **The place**: *Deciding whether an order is paid* is done in *Order* and nowhere else, so that a function elsewhere may
  ask an order for its payment, and may not make up an answer of its own.

If you want orders that are paid in two parts, it is the entry that has to change first, and that is for you to decide.

</details>

Is this an idea that your program needs? It is. To do your shopping is to place an order and pay for it, and you will want to
know what you paid. So take it as your own, with `four-loops accept`.

That command fills the screen, and what comes first is not what you have just read. It shows two files. The
first, `CONCEPT.als`, holds the claims, for the solver: you need not read them. The second is the entry itself. What the
solver found stands above both, *its claims hold*, with the number of sentences that they quote. The other sentences
nobody has tried: they are yours to judge.

Then the command waits at a `>`. By typing `yes` you say that the sentences of the entry are what you mean:

```console
$ four-loops accept

Order, in src/groceries/order/ (1 of 1)

As it stands, its claims hold: no case was found against them. They quote 2 of its sentences.
You have not accepted it yet.
This is its whole text.

---- CONCEPT.als, for the solver: you need not read it
-- Order: the sentences of CONCEPT.md, each stated so that it can break.
...
-- "An order is paid once."
assert PaidOnce {
...
---- CONCEPT.md
# Order
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes
Accepted: Order.
...
```

The last line that it prints is a command that keeps your acceptance in git. You may paste it. Nothing else
has changed since you last committed, so this does the same, and is shorter:

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

From now on *Order* means what you accepted. Each text of a project goes the same way:

```mermaid
stateDiagram-v2
  direction LR
  state "It awaits you" as awaits
  state "It is accepted" as accepted
  [*] --> awaits: you or an agent<br/>write a text
  awaits --> accepted: you read it<br/>and type yes
  accepted --> awaits: a word changes, or<br/>an agent proposes another
```

`check` passes in both states, since what awaits you is a decision and not a mistake. An agent proposes in a file beside
the entry, `CONCEPT.proposed.md`, and what you accepted holds until you have typed another `yes`. Why no agent may type it
for you is told in [why only you accept a meaning](../why/why-only-you-accept.md).

## Write an idea of your own

The program has a second idea, and this one nobody has written for you: what you are about to buy. In most shops' programs it
goes by five names. Write its entry by hand, in a new folder, so that here it has one. The headings are those that you have just
read.

`src/groceries/basket/CONCEPT.md`:

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket
- item: one thing to buy, such as milk

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket
- product: say item

## What it is not

A list of what is needed at home, nor a record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

**Question 2.** Your basket holds milk, and last week you bought milk and eggs. You buy last week's shopping again. By your entry, what
does the basket show, and what do you pay for?

<details><summary>Answer</summary>

Two cartons of milk and the eggs: last week's items *join those that are there*. You pay for just that, since what the basket shows is what you
pay for. If the second carton is one too many, you see it, and take it out.

An agent would otherwise have guessed each of these. The tests that you write below hold the program to them.

</details>

Now give the new word to the agents. `four-loops page` adds a line for it to `AGENTS.md`, and puts a file
beside the entry that brings the whole of it to any agent who opens that folder.

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

Every agent that begins here reads that line before it writes.

**Question 3.** You wrote every word of this entry yourself. When you check again, does anything await you?

<details><summary>Answer</summary>

Yes, *Basket* does. four-loops finds a text in a file and cannot know who wrote it: you, an agent or a colleague. A
text is yours once you have accepted it, whoever wrote it.

</details>

Check again:

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

Accept it, as you did before:

```console
$ four-loops accept

Basket, in src/groceries/basket/ (1 of 1)
...
> yes, and there is only one
Accepted: Basket.
...
$ git add -A
$ git commit -q -m "Say what a basket is"
```

The words after your *yes* are kept with it, for the day when you wonder why. Your program now has two ideas,
each in a file that you can read in a minute, and there is no code yet for the second.

## Write the code, and meet a wall

From here on an agent would do the work. Today, play the agent yourself, to see what it will meet. You are
asked to *let somebody pay for their shopping*. Your first thought is a new type, `CheckoutCart`, and perhaps a
`TransactionManager` to go with it. But you have read `AGENTS.md`: here one says *basket* and *payment*, and it is *Order*
that decides what is paid. So you bring the `Order` and the `Payment` of *Order* to where you are writing:

`src/groceries/basket/__init__.py`:

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable
from datetime import datetime

from groceries.order import Order, Payment


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def pay(self, pence: dict[str, int], now: datetime) -> Order:
        """Pays for what the basket shows, and empties it."""
        order = Order.place(self.shows(), now)
        order.pay(Payment(sum(pence[item] for item in order.items), now))
        self._items.clear()
        return order
```

It is tidy, and it would work.

**Question 4.** The code says *order* and *payment*, as it should. Yet one of its lines does what the entry of *Order* keeps for
*Order* alone. Which one?

<details><summary>Answer</summary>

`order.pay(Payment(...))`, in the last function: with it, a basket decides that an order is paid. To say so, the file imports two names of
*Order*, and that is what the check can see.

</details>

See what the project says of it:

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/groceries/basket/__init__.py:10: 2 imports cross the wall between basket and order: `groceries.order.Order`, `groceries.order.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 2 imports read, 1 file in no concept's folder: src/groceries/__init__.py
failed: 1 error
```

Two imports, and one mistake. Between any two concepts there is a **wall**: the code of one never imports
that of the other. With this one line, nobody could read, test or change *Basket* any more without *Order*.

The note above the error is housekeeping, and fails nothing. The folder now holds code, and a file that four-loops writes
for another tool must take that into account: you will let `four-loops page` do it in a moment.

**Question 5.** Suppose that you had followed your first thought, and written a `CheckoutCart` and a `TransactionManager` in `basket/`, without
importing anything. What would the check have said?

<details><summary>Answer</summary>

Nothing: it would have passed. No import crosses, so there is nothing for it to see, and the program would answer two
questions, *what am I about to buy?* and *what did I pay?*, in two places each.

Against that you have the words. An agent reads the lines of *Basket* and *Order* in `AGENTS.md` first and, in Claude Code, is reminded
when it adds a type whose name holds *cart* or *transaction*. Both tell it, and neither stops it. [One idea, one
name](../why/one-idea-one-name.md) shows what follows when nothing is told.

</details>

## Let the two ideas meet

The message says where such code belongs, and leaves it to you to say what it is. In plain words it is this: *when an order is
paid, the basket is emptied*.

**Question 6.** Is that sentence a part of *Basket*, a part of *Order*, or of neither? Take each idea away in turn, and
see whether the other still makes sense.

<details><summary>Answer</summary>

Of neither. *Order* makes sense in a shop where one orders by telephone, without a basket, and *Basket* in a program that never
takes any money. The sentence is what this program makes of the two together, so it needs a place of its own.

</details>

Such a reaction of one idea to another is a **synchronization**. It lives in the folder that `four-loops.toml` names
`syncs`, whose code may import both. These are the three places below `src/groceries/`, where each arrow is an import:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="The folders of Basket and Order may not import each other. A synchronization, paying_empties_it, lies in a folder of its own and may import both." src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

First, leave to *Basket* only what it alone knows: what is in it. Save this over what you wrote:

`src/groceries/basket/__init__.py`:

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def empty(self) -> None:
        self._items.clear()
```

Then write the sentence down as code, in a file named after it:

`src/groceries/syncs/paying_empties_it.py`:

```python
"""When an order is paid, the basket is emptied."""

from datetime import datetime

from groceries.basket import Basket
from groceries.order import Order, Payment


def pay_for(basket: Basket, pence: dict[str, int], now: datetime) -> Order:
    """Places an order for what the basket shows, and pays for it at these prices."""
    order = Order.place(basket.shows(), now)
    order.pay(Payment(sum(pence[item] for item in order.items), now))
    basket.empty()
    return order
```

Hold both to their word. The first two of these tests are sentences of your entry, and the third is the
synchronization:

`tests/test_basket.py`:

```python
"""The sentences of the entry of *Basket*, and the synchronization with *Order*."""

import unittest
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.order import Payment
from groceries.syncs.paying_empties_it import pay_for

MONDAY = datetime(2026, 1, 5, 12, tzinfo=UTC)
LAST_WEEK = ("milk", "eggs")


class BasketTest(unittest.TestCase):
    def setUp(self) -> None:
        self.basket = Basket()
        self.basket.put(["milk"])

    def test_last_weeks_items_join_those_that_are_there(self) -> None:
        self.basket.put(LAST_WEEK)
        self.assertEqual(self.basket.shows(), ("eggs", "milk", "milk"))

    def test_an_item_taken_out_is_one_fewer(self) -> None:
        self.basket.put(LAST_WEEK)
        self.basket.take_out("milk")
        self.assertEqual(self.basket.shows(), ("eggs", "milk"))

    def test_when_an_order_is_paid_the_basket_is_emptied(self) -> None:
        self.basket.put(LAST_WEEK)
        order = pay_for(self.basket, {"eggs": 220, "milk": 120}, MONDAY)
        self.assertEqual(order.payment, Payment(460, MONDAY))
        self.assertEqual(order.items, ("eggs", "milk", "milk"), "one pays for what the basket showed")
        self.assertEqual(self.basket.shows(), ())


if __name__ == "__main__":
    unittest.main()
```

Write again what four-loops makes from the folders, and let the project check itself:

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ make check
...
Ran 5 tests in ...

OK
claims: 14 of 14 checks passed
walls: 6 files and 3 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

It passes. Nothing awaits you either, since you wrote code and changed no meaning. Each idea now has one
place, and so has what happens between them. If you decide one day that the basket should keep what the shop had run out of,
you know which file to open.

## See it work

The program still lacks a command. This one fills a basket, pays for it and prints what was paid. It belongs to no concept,
so it stands beside their folders, from where it may import any of them:

`src/groceries/__main__.py`:

```python
"""Buys what is named, and last week's shopping again: `python3 -m groceries <item>...`."""

import sys
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.syncs.paying_empties_it import pay_for

PENCE = {"bread": 140, "eggs": 220, "milk": 120}
LAST_WEEK = ("milk", "eggs")

basket = Basket()
basket.put(sys.argv[1:])
basket.put(LAST_WEEK)
print("In the basket:", *basket.shows())
order = pay_for(basket, PENCE, datetime.now(UTC))
print("Paid for:     ", *order.items)
print(f"Together:      {order.payment.pence}p")
```

Ask for bread and milk:

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

You pay for what you saw, as the entry of *Basket* promised, and you pay once, as that of *Order* did.

Then keep your work:

```console
$ make check
...
walls: 7 files and 5 imports read, 2 files in no concept's folder: src/groceries/__init__.py, src/groceries/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Pay for what is in the basket"
$ git status --short
```

The two files *in no concept's folder* are the command that you have just written and `src/groceries/__init__.py`,
which came with the project and holds nothing but a few words. That is no error. The check names such files, as long as
they are few, because an idea without an entry could be hiding in one, and none is in these.

## What you can do now

- Say what an idea of a program is, in an entry that somebody who writes no code can judge, and accept it.
- Tell an error of `four-loops check`, which is to be mended, from what awaits you, which is to be decided.
- Read the message of an import that crosses a wall, and give a reaction between two ideas its place in `syncs/`.
- Say what the check does not see: a second type for an idea that has one already, where nothing is imported.

## Where to go from here

Before you let an agent in, open `AGENTS.md`, whose first lines are yours to write. Say there in a sentence what
the program does for somebody. Take out the lines that call *Order* an example, since you have made it your own.

- You wrote *Basket* alone, from what you know. For the idea that comes next, the delivery perhaps, sit down with
  an agent: [Add a concept to a project that has some](../how-to/add-a-concept.md) takes you through it, to your
  *yes*.
- To see a solver find the gap in a sentence, take the next lesson, [An existing project in
  Rust](an-existing-project-in-rust.md).
- What happens in a day of work with an agent, and which part of four-loops does what, is told in [How the parts work
  together](../why/how-the-parts-work-together.md).
