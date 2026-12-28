# Look for ideas that drifted

At the end of this guide you know where the code of your project has left the meaning of its entries without any name that shows it:
one idea under two names, two ideas under one name, or an idea that no entry states. What an entry already decides is mended, and at
most five questions wait for you. You need it on an occasion:

- a second kind of thing has arrived beside the first, as a basket that two people share beside your own;
- a migration has ended, and old and new code have lived side by side;
- you read the code or its messages, and no longer recognise the ideas of your entries.

Do not make a habit of it: as a routine, such a reading finds little but helpers and repeated lines. To know who holds
one word, `four-loops ask <word>` answers at once. The code has to be in Rust, Python or Clojure, whose names alone
four-loops reads, and the project needs entries, since the code is compared with them. If it has none, [find its concepts](find-a-projects-concepts.md) first.

The example is `groceries`, a program with one basket. It has just learnt to let two people share one. An agent wrote `BasketV2` beside the `Basket`
that was there, so as not to break it: no word is wrong and no wall is crossed, yet one idea now has two types.

## Start it

Commit your work, start Claude Code at the project's root, and type:

```text
/reader-of-meaning
```

If Claude Code does not know the skill, `four-loops init` [gives it](update-what-init-gave.md) to a project that was set up
before it existed.

You may leave the session to its work, in which one agent looks and another argues against what the first has found:

```mermaid
flowchart TD
  L["One agent reads the entries and every name, and gives its findings"] --> A{"A second agent argues against each. Does it stand?"}
  A -->|"no"| D["Dropped"]
  A -->|"yes"| E{"Does an entry say already which is right?"}
  E -->|"yes"| M["The session mends the code"]
  E -->|"no"| Q["A question for you, five at most"]
```

<details><summary>What the two agents read, and what it costs</summary>

The first reads all your entries, then the list of every top-level name, which you may print yourself:

```console
$ four-loops ask
...
src/groceries/basket/__init__.py:12 class Basket Basket
src/groceries/order/shared_shopping.py:9 class BasketV2 Order
...
```

It opens the code only where a name makes it doubt, and for the types that decide something. The second is given the findings, and
argues from the code. The cost grows with the size of the project, and has not been measured yet.

</details>

## Read what was mended

Read `git diff` before you commit. The session tells you what it mended without asking, and does so only where one of your entries
already says which is right. Where that takes more than a few lines, it only says what is to be done.

## Answer

Take the questions that the session names when you like, one after another, in Claude's own dialog. Each is a small case with two
endings. There may be none, and that is a good answer:

```text
/open-questions
```

[Answer a question](answer-a-question.md) says how, and how to do so at a terminal. An answer may change an entry, which then awaits
your acceptance, or the code alone, which an agent then brings to what you said.

## See also

- [Advice on names](../reference/advice.md): what an agent is told of a word, and the list of every name.
- [Change what a concept means](change-what-a-concept-means.md): when an answer changes an entry.
