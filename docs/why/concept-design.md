# Concept design, the idea beneath four-loops

**A concept is one thing that a program does for somebody, told so that it can be understood by itself.** Daniel Jackson, who teaches
software design at MIT, proposes to design a program as a small set of concepts, and to settle what each one means before its code is written.
four-loops takes that idea to where coding agents work.

This page shows what a concept is, what Jackson and his colleagues have lately made of the idea for agents, how to use it, and where four-loops
follows them or departs from them.

## A concept you know already

You delete a file by mistake, open the trash, and take it back. The trash is a concept, and it has four parts:

| Part | For the trash |
|---|---|
| **Purpose**: why it is there | let people take back a deletion |
| **Operational principle**: the short story in which it does its work | after you delete an item, you can restore it from the trash, until you empty the trash |
| **State**: what it keeps in mind | which items are in the trash |
| **Actions**: what can happen | delete, restore, empty |

You learnt it once, for files, and knew it again in your mail and in your photographs. Nothing in the four parts speaks of a screen, a class or a
table, so a designer, a programmer, a user and an agent can all read them, and disagree about them before there is any code.

## What follows from it

### A concept is something done, not something stored

A *user* is no concept. The same person signs in, which is one concept, and shows a name to others, which is a second one. Each keeps what it
needs to know of that person, and neither needs the rest.

This is where a concept parts from a class, or from an entity of domain-driven design. These gather what is true of one kind of thing; a concept
gathers what serves one purpose. So do not ask *what things do we have?* but *what do we do for somebody?*

### One concept, one purpose

For some years, a click on Facebook's angry face said two things. To whoever clicked, it said *this made me angry*. To the program, it
counted five times as much as a like towards showing the post to others
([*Making Software Meaningful*](https://arxiv.org/abs/2606.11051), section 5.1). One gesture served two purposes, and nothing on the screen told
them apart. Once each purpose has a name, somebody can ask whether the two belong together.

### No concept knows another

*When somebody comments, tell the author of the post* is a sentence of neither comments nor messages. Put it in either, and you can no longer
change or understand that one alone. It belongs outside, in a rule that Jackson calls a **synchronization**:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-synchronization-dark.svg">
  <img alt="Commenting, Posting and Notifying, of which none names another. A rule outside them ties the three: when Commenting says that somebody commented, and Posting says who wrote the post, Notifying tells that author." src="../diagrams/a-synchronization-light.svg">
</picture>

The program is then its concepts and these rules, and each rule can be read, added or taken out by itself.

## Why it matters more with agents

Jackson's book, [*The Essence of Software*](https://essenceofsoftware.com), came out in 2021, before agents wrote much code. Four papers of 2025
and 2026 carry the idea further:

- **The code can have the same shape as the meaning.**
  In [*What You See Is What It Does*](https://arxiv.org/abs/2508.14511) (2025), Eagon Meng and Jackson give each concept a module that depends
  on no other, and each synchronization a small rule of its own. What the program does can then be read in its code, and a model can write one
  part at a time.

- **One meaning can serve everybody.**
  [*Making Software Meaningful*](https://arxiv.org/abs/2606.11051) (June 2026), by Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha and
  Jackson, asks that the actions which a user sees be those of the code and of the log, under the same names. Its authors taught this at MIT, in a
  course of about 80 individual projects and 20 by teams. They saw models write single concepts reliably. They also saw students who left
  much to coding agents lose hold of their own programs, and call this *agentic debt*.

- **Classes are the wrong seam.**
  In [*Beyond Objects*](https://arxiv.org/abs/2606.27258) (June 2026), Jackson argues that to divide what a program does among its objects is
  itself what scatters one function over many of them, and mixes many in one.

- **Rules between concepts can be checked, and small cases say what you want.**
  In [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718) (July 2026), Cunha has a model propose the
  synchronizations and a solver look for what breaks them. On three applications, scenarios to allow or to forbid led the model to the
  intended design more consistently than a description in prose did.

These are arguments, a course and small studies, and none of them tried four-loops. What was measured of four-loops itself is in [What it brings](what-it-brings.md).

## Use it on your own project

Take one idea, and a sheet of paper rather than the code, which has its own opinion.

1. **Pick a word for something that your program does for somebody.**
   In a program that keeps photographs, take *album*.

2. **Say what nobody could do any more without it.**
   *Manage albums* says nothing, since it would suit any program. *Find again the pictures that belong together* is a purpose.

3. **Tell the shortest story that shows the purpose served.**
   *After you put pictures in an album, you open the album later and find them all, wherever their files lie.* If your story ends at *the record
   is updated*, nobody has been served yet.

4. **List what it must keep in mind, and what can happen to it.**
   It keeps which pictures are in which album; somebody makes an album, adds a picture, takes one out. Leave out whatever no action
   needs.

5. **Put three questions to it.**

   | Ask | If not |
   |---|---|
   | Does it serve one purpose? | Split it. |
   | Can it be understood without another concept? | Take out what belongs to the other, and tie the two from outside. |
   | Is it the only one for that purpose? | Merge the two, or retire one of the names. |

6. **Say what ties it to the others**, each time in one sentence: *when a picture is deleted, it leaves its albums.*

An album made of the pictures of one summer, which fills itself, will soon test your text: may somebody take a picture out of it? A case like this one
tells you more about what you mean than another hour on the wording.

From there, [Your first word](../tutorials/your-first-word.md) gives one idea to your agents in ten minutes, and [Find a project's
concepts](../how-to/find-a-projects-concepts.md) has an agent lead you to all of them, one small case at a time.

## What four-loops takes, adds and leaves

| | In concept design | In four-loops |
|---|---|---|
| **Takes** | purpose, operational principle, state, actions | the first four sections of [an entry](../reference/entry.md) |
| | no concept refers to another | [a wall](../reference/walls.md) between their folders, in Rust and in Python |
| | synchronizations stand outside | a folder of their own, which may import every concept |
| | [Alloy](https://alloytools.org), whose design Jackson led | [claims](what-a-claim-is-worth.md): the solver looks for a case that breaks a sentence |
| **Adds** | | words to avoid, which every agent is told before it writes |
| | | [your yes](why-only-you-accept.md), without which no meaning is accepted |
| | | [a question](../reference/questions.md) in the form of a small case, where a meaning is undecided |
| **Leaves** | an engine that runs the synchronizations | they are ordinary code of yours |
| | a log of every action of the program | your program keeps the logs that it has |
| | code generated from the text of a concept | your agents write it as they do now |

You need not take all of it either: [Take only a part](../how-to/take-only-a-part.md) begins with the words, and no file moves. four-loops
is one reading of these ideas, made for coding agents. Where it is mistaken, the mistake is not Jackson's.

## Read further

- Daniel Jackson, [*The Essence of Software: Why Concepts Matter for Great Design*](https://essenceofsoftware.com), Princeton University Press, 2021:
  the idea itself, with many programs that you know taken apart.
- Eagon Meng and Daniel Jackson, [*What You See Is What It Does: A Structural Pattern for Legible Software*](https://arxiv.org/abs/2508.14511),
  Onward! 2025.
- Eagon Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha and Daniel Jackson, [*Making Software
  Meaningful*](https://arxiv.org/abs/2606.11051), arXiv, June 2026: begin here, if you work with agents.
- Daniel Jackson, [*Beyond Objects*](https://arxiv.org/abs/2606.27258), arXiv, June 2026.
- Alcino Cunha, [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718), arXiv, July 2026.
- In these pages, [How the parts work together](how-the-parts-work-together.md) shows four-loops' own eight concepts and what ties them.
