# Your first word

In this lesson you take a small program in which one idea has five types, write down what that idea is, and see what every agent will
read before it next touches the code. It is the first of the [three ways](../../README.md#choose-your-way) to use four-loops, the words alone: no code
moves, and nothing but the `four-loops` binary is needed.

It takes about ten minutes. You need `git` and [`four-loops`](../how-to/install-four-loops.md), neither Java nor Python, and no agent today.

```mermaid
flowchart LR
  a["1. A program with<br/>five types for one idea"] --> b["2. Tell four-loops<br/>where the words are"]
  b --> c["3. Say what<br/>the idea is"] --> d["4. Make it yours:<br/><b>accept</b>"]
  d --> e["5. See what<br/>agents read"] --> f["6. Find the other names:<br/><b>ask</b>"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for what is left out or differs on your machine.
Where a file is shown, save it whole, under the path that stands above it.

## 1. Meet the program

`groceries` does your shopping. Three agents wrote it, some weeks apart. Make its folder:

```console
$ git init -q groceries
$ cd groceries
```

The first agent wrote this:

`src/groceries/basket.py`:

```python
"""What somebody is about to buy."""

from dataclasses import dataclass, field


@dataclass
class Basket:
    items: list[str] = field(default_factory=list)
```

The second was asked for a button that buys last week's shopping again:

`src/groceries/again.py`:

```python
"""Last week's shopping, bought again."""

from dataclasses import dataclass


@dataclass
class Cart:
    products: list[str]


class CartManager:
    def buy_again(self, last_week: list[str]) -> Cart:
        return Cart(products=list(last_week))
```

The third was asked what there is to pay:

`src/groceries/checkout.py`:

```python
"""What there is to pay."""

from dataclasses import dataclass


@dataclass
class CartItemDTO:
    name: str
    pence: int


@dataclass
class TrolleyV2:
    lines: list[CartItemDTO]


def to_pay(trolley: TrolleyV2) -> int:
    return sum(line.pence for line in trolley.lines)
```

```console
$ git add -A
$ git commit -q -m "Do the shopping"
```

**Question 1.** Nothing here is broken. How many of these types answer the question *what am I about to buy?* And what will you pay for, the day you put
milk in your basket and then press the new button?

<details><summary>Answer</summary>

Three of them do: `Basket`, `Cart` and `TrolleyV2`. `CartManager` and `CartItemDTO` came in their wake, and so did `items`, `products` and `lines` for the same list.

The milk is in the `Basket`, and last week's eggs are in the `Cart`. You pay for whichever of the two somebody turns into a `TrolleyV2`, and nobody has decided which. Every test passes,
since each type does what its author meant.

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
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

For this lesson, you are Ada.

## 3. Say what the idea is

four-loops calls the idea a **concept**, and the file that says what it means its **entry**. Read this one as you save it. There is no code in it, and nothing
that only a programmer could judge:

`docs/words/basket/CONCEPT.md`:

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

- **The purpose** says what the idea is for, to somebody who has never seen the program.
- **The operational principle** is a short story in which it does its work.
- **The words to avoid** are the ones that an agent would reach for.

**Question 2.** Which sentence of this entry decides something that none of the five types says anywhere?

<details><summary>Answer</summary>

*When last week's shopping is bought again, its items join those that are there.* The second agent had to guess, and its `Cart` begins anew. Another would have emptied your basket first. The entry is
the place where you say it before anybody guesses.

</details>

The entry is written, and it is not yours yet: four-loops cannot know that it was you who wrote it.

## 4. Make it yours

`four-loops accept` shows you the whole text, then waits at a `>`. By typing `yes` you say that these sentences are what you mean. Words after the *yes* are kept with it:

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

Keep it in git, with what was written along with it:

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

The last line is the one to look at. *Claims* and *walls* belong to the two other ways, and this project has neither.

**Question 3.** Next month an agent changes *its items join those that are there* to *they take the place of those that are there*, and commits it with a clear message. What will tell you?

<details><summary>Answer</summary>

`four-loops check` will, at its next run. Your acceptance holds a digest of the text to which you said yes, so that any other text shows as `Basket changed since` that day, and awaits you. The check
passes all the same, since only you can say whether the change is right. [Why only you accept a meaning](../why/why-only-you-accept.md) tells the rest.

</details>

## 5. See what agents read

Your yes also wrote a line in `AGENTS.md`, the file that coding agents read when they start:

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

Above that line stand a few rules, the same in every project that takes the words alone. One of them might have stopped the second agent, and the third:

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

Nobody edits this page by hand: it is written from the entries, and the check says when it is out of step.

Where a `CLAUDE.md`, a `.claude/CLAUDE.md` or a `CLAUDE.local.md` stands in the project or in a folder above it, Claude Code reads that and not `AGENTS.md`, unless a line of it says
`@AGENTS.md`. `groceries` has none of its own.

## 6. Find the other names

The words are right, and the code is not yet. Ask where it still says the other ones:

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/again.py:7: Cart (class)
src/groceries/again.py:11: CartManager (class)
src/groceries/checkout.py:7: CartItemDTO (class)
$ four-loops ask trolley
*Basket* (docs/words/basket/) avoids *trolley*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/checkout.py:13: TrolleyV2 (class)
```

It gives the meaning, then each place in the code. An agent may ask the same, before it names something.

**Question 4.** You could rename `Cart` and `TrolleyV2` to `Basket`, each in its file. Why would that not be enough?

<details><summary>Answer</summary>

There would still be three types for one idea, now under one name, which is harder to see. The button and the checkout have to use the `Basket` that is there.

</details>

So four of the five types go. The button puts last week's items in the basket, as the entry says:

`src/groceries/again.py`:

```python
"""Last week's shopping, bought again."""

from groceries.basket import Basket


def buy_again(basket: Basket, last_week: list[str]) -> None:
    basket.items.extend(last_week)
```

And the checkout adds up what is in it:

`src/groceries/checkout.py`:

```python
"""What there is to pay."""

from groceries.basket import Basket


def to_pay(basket: Basket, pence: dict[str, int]) -> int:
    return sum(pence[item] for item in basket.items)
```

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
$ git commit -q -a -m "Buy and pay for what is in the basket"
```

No name holds it any more. You now pay for the milk and for the eggs, which are both in the basket on your screen.

## What you can do now

- **Give any project its first word**: a line of settings, an entry, your yes.
- **Read what your agents read**, and find where the code says something else.
- **Take it all out again**: `four-loops.toml`, `docs/words/`, `.four-loops/`, the page in `AGENTS.md` from one marker to the other, and the journal, `.git/four-loops/`. Nothing else was written.

In a project of your own, take the one word that your agents get wrong today, and no more. Then:

- [Take the words alone](../how-to/take-the-words-alone.md) says how to keep them to yourself, outside git, where the project belongs to others too.
- [A new project in Python](a-new-project-in-python.md) goes on to the second way, in which each idea also has one place in the code.
- [What it brings](../why/what-it-brings.md) says what was measured of all this.
