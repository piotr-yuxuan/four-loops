# One idea, one name

**An agent may write a second type for an idea that your program has already, and nothing in the code says that the two are one.**
four-loops has you write it down first, in a few lines of plain Markdown. This page shows, on one small edit, what goes wrong without
that, why the usual remedies come too late, and what changes with it.

## One edit

A small program in Python does your shopping. What you are about to buy has a place in the code, a `Basket`, and the screen shows what is in it:

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

Some weeks later you ask an agent: *Let me buy last week's shopping again.* It opens `src/groceries/order/`, where the past orders are, finds no
type there that holds things to buy, and writes one, with what it takes to run it:

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

The code is tidy, its tests pass, and there is a button that does what you asked for. You merge it.

## What the program now says

On Monday you put milk in the basket. On Tuesday you press the new button, and go to the checkout:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="On Monday you put milk in the basket; on Tuesday you buy last week's shopping again. Asked at the checkout what you are about to pay for, Basket says milk, and Cart, which the new button filled, says eggs and bread. By next month there are more: Trolley, BasketV2, CartManager, CartItemDTO, ShoppingBagService." src="../diagrams/two-answers-light.svg">
</picture>

The screen shows the `Basket`, with milk. The button pays for the `Cart`, with eggs and bread.

- **The two answers disagree where it hurts.**
  You pay for what you did not see, and nobody can tell from the code whether the two are meant to differ, or whether the author of the second
  did not know that the first existed.

- **Nothing warned you**: each type does exactly what its tests say.

## How it spreads

- **The next agent copies it.**
  It looks for the way in which this program holds what one buys, and finds two. In one experiment, where one file of three departed from
  what a model would have written by itself, 21% of the new code departed with it; with two files of three, 49%; with all three, 96%
  ([Zhu and others](https://arxiv.org/abs/2610.38244), a preprint).

- **The names pile up.** Each of these was reasonable on its day:

  | Somebody asked for | An agent wrote |
  |---|---|
  | a page of offers | `Trolley`, in `offers/` |
  | gift wrapping | `BasketV2`, beside `Basket`, so as not to break it |
  | an app for the telephone | `CartItemDTO` and `CartResponse`, in `api/` |
  | a voucher at the checkout | `CheckoutCart`, with a `CartTransactionManager` |
  | a basket that two people share | `ShoppingBagService`, with a `BagState` of its own |

- **A change may reach one of the places.**
  You ask that nobody can order more than ten of anything. An agent finds one of these types, changes it, and tells you truthfully that it is done.

- **A word takes several meanings.**
  An *item* is now a line in the basket, a product on the shelf, and a line on the receipt. Ask that items be sorted, and an agent may take you any of three ways.

- **You lose hold of your own program.**
  You merged every one of these changes, and each was reasonable. Yet to say what somebody is about to pay for, you must now read
  its code.

The example is invented, but the fault is not: in one real project of 27 days, agents came to write eight types called `Outcome`, in eight
modules.

## Why the agent did it

- **It was not careless.**
  It read your request, which speaks of last week's shopping, and the folder of past orders, which says nothing of baskets. It wrote what the two suggested.

- **It lacked one sentence**: *in this program, what somebody is about to buy is in one place, and here it is.*

- **It could not remember it either.**
  Somebody who had worked on the program in the spring might have. An agent begins each session without that memory.

## Why the usual remedies come too late

| Remedy | What it sees | What it misses here |
|---|---|---|
| Tests | the code does what its author meant | `Cart` does |
| A finder of copies | texts and structures that repeat | `Basket` and `Cart` share no name, no field and no line |
| A review of the change | a tidy new type | the type that it repeats is not in the change |
| Renaming | names | `BasketAgain` is still a second one |

All four look at the code, and what is missing is not in the code.

## What is written first

Each idea gets an *entry*: one file, `CONCEPT.md`, beside the code of the idea, or in a folder of words where the code is not yours to
arrange. Here is a part of the one for *Basket* ([the whole format](../reference/entry.md)), with what each line answers above:

```markdown
# Basket

## Purpose
Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle
After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## Words to avoid
- cart: say basket
- trolley: say basket
- bag: say basket

## Done here and nowhere else
Deciding what somebody is about to pay for.
```

- **The purpose** speaks to an agent that has just been asked for a new way to buy.
- **The operational principle**, a short story in which the idea does its work, says what becomes of the milk.
- **The words to avoid** are those that the agents were about to use.
- **The last line** says where the deciding is done.

four-loops calls such an idea a **concept**, after [Daniel Jackson](concept-design.md): a purpose, served by something that the program keeps in mind and by some
actions. *Basket* is one, since the program does something for you with it. An item is not: it is a part of what a basket keeps.

## The same edit, with the entry

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant Page as The page in AGENTS.md
  participant Code
  Agent->>Page: reads it, as the session starts
  Page-->>Agent: Basket holds what one is about to buy. Avoid: cart
  You->>Agent: Let me buy last week's shopping again
  Agent->>Code: puts last week's items in the basket
  Code-->>You: milk, eggs, bread: on the screen, and on the bill
```

No type was added, and you pay for what you see.

## How much of it to write

- **One word is a beginning**: the one that your agents get wrong today. [Your first word](../tutorials/your-first-word.md) takes ten minutes.
- **Few projects need more than nine entries**, which is perhaps an hour of your time.
- **An agent may write the first draft**, and should. What only you can do is to recognise your own idea in it, or not
  ([why only you accept a meaning](why-only-you-accept.md)).

## What it does not do

- **It protects only what it names.** An idea without an entry is as exposed as before.
- **An agent may read a word and not keep to it.** The walls and the remarks on names are there for that. And no list of words catches `BasketV2`, which says the right
  one: [look for ideas that drifted](../how-to/look-for-ideas-that-drifted.md) now and then.
- **It helps most early in a project**, or when a second kind of something arrives.
- **It does not compare an entry with what the code does.** That is for your tests, and for a person or an agent who reads both.

[What it brings](what-it-brings.md) has what was measured of all this.
