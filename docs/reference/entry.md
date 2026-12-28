# The entry of a concept

An entry says what one idea of a project is for, in the owner's words. It is the file `CONCEPT.md`
of the concept's folder, which lies anywhere below the folder that [the settings](settings.md) name
in `concepts`. It is plain Markdown under fixed headings, so that a person writes it by hand and a
program reads it. There is no front matter.

Anyone may [propose](acceptance.md) an entry or a change of one; only the owner accepts it. What four-loops makes from it for the agents
is drawn in [the page of concepts](page.md), and [One idea, one name](../why/one-idea-one-name.md) says what it is for.

This is a whole entry:

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when.
An order is paid once.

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

## The name and the sections

The title, the first line that holds something, is the concept's name. Two concepts of one project
never bear the same name, whatever its case.

| Section | Holds | |
|---|---|---|
| Purpose | what the concept is for | required |
| Operational principle | the story that shows it working | required |
| State | what it keeps in mind | required |
| Actions | what can happen to it | required |
| Words to use | one word or phrase per bullet, with what it means here where that helps | may be left out |
| Words to avoid | one word or phrase per bullet, with what to say instead | may be left out |
| What it is not | what a reader could take it for | required |
| Done here and nowhere else | what no other concept does | required |
| Generic over | on what items the concept acts, when it acts on any | may be left out |

The sections come in any order. Each is there once and holds something. Their headings are written
as above, after `##`, capitals included. No other heading is read, of whatever level: a section has
no section of its own. A line that holds the name of a section and nothing else is no text of the section above it, but a
heading written wrong, such as `**State**` or `##State`. In a bullet, such as `* state`, and inside a fenced block, it is
text.

## The words

A bullet begins with `- ` or `* ` at the start of its line, and goes on over the indented lines that
follow it. Emphasis and code marks in it are dropped. A bullet has no bullet of its own.

Each bullet gives one word or one phrase, up to its first colon: letters, digits and spaces, and inside a word a hyphen, an
apostrophe, a dot or an underscore. It may stand between double quotation marks. Any other sign is refused, since
no name would ever be found to hold it, and the finding names the first one. A word such as *I/O* is written as a name
would write it, `- io`; two words, such as *result, status*, are two bullets:

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

A **word to use** has one of these forms:

| Bullet | Meaning |
|---|---|
| `- order` | use *order* |
| `- payment: what was paid for an order, which is final` | use *payment*, which means this here: all that follows the first colon |

A **word to avoid** has one of these forms:

| Bullet | Meaning |
|---|---|
| `- purchase: say order` | say *order* instead |
| `- status: say payment, once the order is paid` | say *payment* instead, with a note: what follows the first comma |
| `- rule: a claim is to be broken, not obeyed` | nothing replaces it, and this is why it is avoided |
| `- layer` | nothing replaces it, and there is nothing to add |

## The sentences

A sentence stands in an entry when its words do, one after the other and whole, in the same case.
Line breaks, emphasis and code marks count for nothing. So `An order is paid once` stands in the entry
above, and so does `After an order is placed`, while `paid once on` does not.

## What is wrong with an entry

[`four-loops check`](commands.md#check) reads every entry, and gives all that is wrong with one at
once, each with its line:

| Problem | Its line |
|---|---|
| The text has no title, or its title is empty | the first |
| Text stands before the first section | that text's |
| A heading is none of those above | the heading's |
| A section is there twice | the second one's |
| A section holds nothing | its heading's |
| A required section is missing | the title's |
| A line holds the name of a section, and is no heading | that line's |
| A line of a section of words is in no bullet, or begins a bullet inside another | that line's |
| A bullet does not read: no word, a sign that no name holds, or nothing after the colon or the comma | the bullet's |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## A concept proposed for the first time

A folder that holds a `CONCEPT.proposed.md` and no `CONCEPT.md` is a concept's too. Its entry is
checked as proposed, and so are its claims, `CONCEPT.proposed.als`. It becomes the entry once the owner
[accepts](acceptance.md) it.
