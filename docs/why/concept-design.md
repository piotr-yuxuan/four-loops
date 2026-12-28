# Concept design, the idea beneath four-loops

**A concept is one thing that a program does for somebody, told so that it can be understood by itself.** Daniel Jackson, who teaches
software design at MIT, proposes to design a program as a set of concepts, and to settle what each one means before its code is written.
four-loops takes that idea to where coding agents work.

This page shows what a concept is, what Jackson and his colleagues have lately made of the idea, how to use it, and where four-loops
follows them or departs from them.

## A concept you know already

You delete a file by mistake, open the trash, and take it back. The trash is a concept, and in Jackson's book a concept has four parts:

| Part | For the trash |
|---|---|
| **Purpose**: why it is there | let people take back a deletion |
| **Operational principle**: the short story in which it does its work | after you delete an item, you can restore it from the trash, until the trash is emptied |
| **State**: what it keeps in mind | which items are in the trash |
| **Actions**: what can happen | delete, restore, empty |

You learnt it once, for files, and knew it again in your mail and in your photographs. Nothing in the four parts speaks of a screen, a class or a
table, so a designer, a programmer, a user and an agent can all read them, and disagree about them before there is any code.

## What follows from it

### A concept is something done, not something stored

A *user* is not one concept. The same person signs in, which is one, and shows a name to others, which is a second. Each keeps what it
needs to know of that person, and neither needs the rest.

This is where a concept parts from a class, or from an entity of domain-driven design. These gather what is true of one kind of thing; a concept
gathers what serves one purpose. So do not ask *what things do we have?* but *what do we do for somebody?* A concept may still bear the name of
a thing, as the trash does, provided that it is there for what one does with it.

### One concept, one purpose

A concept serves one purpose, and a purpose has one concept. See what happens otherwise. For some years, a click on Facebook's angry face
said two things. To whoever clicked, it said *this made me angry*. To the program, it counted five times as much as a like, as a sign that the
post was worth showing ([*Making Software Meaningful*](https://arxiv.org/abs/2606.11051), section 5.1). These are two concepts, to say what
one feels and to rank posts, and the second hid behind the first. Once each has a name, somebody can object.

### No concept knows another

*When an item is missing at the door, pay it back* belongs to no single concept of a shop: the delivery, the order and the refund all take part.
Put it in one of them, and you can no longer change or understand that one alone. It belongs outside, in a rule that Jackson calls a
**synchronization**, or lately a *reaction*, told by its *when*, *where* and *then* (same paper, section 4.5):

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-synchronization-dark.svg">
  <img alt="Delivery, Order and Refund, of which none names another. A rule outside them ties the three: when Delivery says that an item is missing, and Order says what was paid for it, Refund pays it back." src="../diagrams/a-synchronization-light.svg">
</picture>

The program is then its concepts and these rules, and each rule can be read, added or taken out by itself.

## Why it matters more with agents

An agent works from what it has in view. Where no concept depends on another, it can write one without having the others in view. And where
agents write most of the code, what the program means is what is left for you to hold.

Jackson's book, [*The Essence of Software*](https://essenceofsoftware.com), dates from 2021. Four papers of 2025 and 2026 carry the idea further:

- **The code can have the same shape as the meaning.**
  In [*What You See Is What It Does*](https://arxiv.org/abs/2508.14511) (2025), Eagon Meng and Jackson give each concept a module that depends
  on no other, and each synchronization a small rule of its own. What the program does can then be read in its code, and a model can write one
  part at a time.

- **One meaning can serve everybody.**
  [*Making Software Meaningful*](https://arxiv.org/abs/2606.11051) (June 2026), by Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha and
  Jackson, asks that the actions which a user sees be those of the code and of the log, under the same names. It reports on a course at MIT, with
  about 80 individual projects and 20 by teams. Given the written text of one concept, a model wrote its code reliably. Students who left much to
  coding agents lost hold of their own programs, which the authors call *agentic debt*.

- **The things in a program are the wrong parts to cut it into.**
  When somebody marks an article as a favourite, does that belong to the user or to the article? In [*Beyond
  Objects*](https://arxiv.org/abs/2606.27258) (June 2026), Jackson argues that to share out what a program does among its objects scatters one act over
  several of them, and mixes several purposes in one. His answer is a concept of its own.

- **Rules between concepts can be checked.**
  In [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718) (July 2026), Cunha has a model propose the
  synchronizations, and a solver look for a case in which the program would then break a sentence that must always hold. Of twelve variants, one model found
  the intended design in 10 from his scenarios, 8 from prose, 5 from ten scenarios of its own that a person judged, and 9 from twenty.

These are arguments, a course and small studies, and none of them tried four-loops. What was measured of four-loops itself is in [What it brings](what-it-brings.md).

## Use it on your own project

Take one idea, and a sheet of paper rather than the code, which has its own opinion.

1. **Pick a word for something that your program does for somebody.**
   In a program that does your shopping, take *basket*: not a list that is stored, but a way to choose before you pay.

2. **Say what nobody could do any more without it.**
   *Manage baskets* says nothing, since it would suit any program. *Pay for what one sees and for nothing else* is a purpose.

3. **Tell the shortest story that shows the purpose served.**
   *After you put items in the basket, it shows them all, and what it shows is what you pay for.* If your story ends at *the record
   is updated*, nobody has been served yet.

4. **List what it must keep in mind, and what can happen to it.**
   It keeps how many of each item are in it; somebody puts an item in, takes one out, empties it. Leave out whatever no action
   needs.

5. **Put three questions to it.**

   | Ask | If not |
   |---|---|
   | Does it serve one purpose? | Split it. |
   | Can it be understood without another concept? | Take out what belongs to the other, and tie the two from outside. |
   | Is it the only one for that purpose? | Merge the two, or retire one of the names. |

6. **Say what ties it to the others**, each time in one sentence: *when an order is paid, the basket is emptied.*

Then try your text on a case. Somebody asks for a basket that fills itself each Friday with the usual things. Your text says that an item may be
taken out, and this basket would put it back. Either a basket must also remember what was taken out, or this is another concept, a standing order
that fills it. Whichever you choose, you will have decided what *basket* means before any code is written.

From there, [Your first word](../tutorials/your-first-word.md) gives one idea to your agents in ten minutes, and [Find a project's
concepts](../how-to/find-a-projects-concepts.md) has an agent lead you to all of them, one small case at a time.

## What four-loops takes, adds and leaves

| | In concept design | In four-loops |
|---|---|---|
| **Takes** | purpose, operational principle, state, actions | four of the sections of [an entry](../reference/entry.md), the text of a concept |
| | no concept refers to another | [a wall](../reference/walls.md) between their folders, in Rust, Python and Clojure |
| | synchronizations stand outside | a folder of their own, which may import every concept |
| **Adds** | | what the concept is not, and what is done there and nowhere else: two more sections, which every entry has |
| | | words to avoid, which agents read on [the page](../reference/page.md) before they write |
| | | [your yes](why-only-you-accept.md), without which no meaning is accepted |
| | | [a question](../reference/questions.md) in the form of a small case, where a meaning is undecided. Cunha's tool has a person judge cases too; here the answer becomes a sentence of the entry |
| | | [claims](what-a-claim-is-worth.md): sentences of an entry, stated also in [Alloy](https://alloytools.org), an earlier language of Jackson's, so that a solver looks for a case that breaks one, as Cunha's does for the rules between concepts |
| **Leaves** | an engine that runs the synchronizations | they are ordinary code of yours |
| | a log of every action of the program | your program keeps the logs that it has |
| | code generated from the text of a concept | your agents write it as they do now |

You need not take all of it either: [Take only a part](../how-to/take-only-a-part.md) begins with the words, and no file moves. four-loops
is one reading of these ideas, made for coding agents. Where it is mistaken, the mistake is not Jackson's.

## Read further

- Daniel Jackson, [*The Essence of Software: Why Concepts Matter for Great Design*](https://essenceofsoftware.com), Princeton University Press, 2021:
  the idea itself, with many programs that you know taken apart.
- Eagon Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha and Daniel Jackson, [*Making Software
  Meaningful*](https://arxiv.org/abs/2606.11051), arXiv, June 2026: begin here, if you work with agents. It speaks of *facts* where this page says
  state, and leaves the purpose and the story to the book.
- Eagon Meng and Daniel Jackson, [*What You See Is What It Does: A Structural Pattern for Legible Software*](https://arxiv.org/abs/2508.14511),
  Onward! 2025.
- Daniel Jackson, [*Beyond Objects*](https://arxiv.org/abs/2606.27258), arXiv, June 2026.
- Alcino Cunha, [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718), arXiv, July 2026.
- In these pages, [How the parts work together](how-the-parts-work-together.md) shows four-loops' own eight concepts and what ties them.
