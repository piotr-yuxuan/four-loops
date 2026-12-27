---
status: accepted
date: 2026-12-27
decision-makers: the owner
---
# Claim what several concepts keep beside the code that joins them

## Context and Problem Statement

Each concept's claims, `CONCEPT.als`, are tried alone. A sentence of an entry may depend on more than its concept: whether
a restored picture is as it was depends on what the code that joins the trash to the albums does with them. No claim of one
concept can break when that code is wrong. In a project of the owner's, a tool that traces the columns of SQL queries, such a
fault stood until a reader found it: each concept kept its word, and the code between two of them left out a write that it
should have handed over. Where can such a sentence be claimed, and who may write the claim?

## Considered Options

* nothing: leave the code that joins concepts to tests and to readers
* a script that each project copies, which gives Alloy the claims of the concepts and one file more
* one file, `TIES.als`, in the folder of the synchronizations, which opens the claims of the concepts and which
  `four-loops check` tries

And for the writing of that file:

* agents write it, as they write tests
* the owner accepts it, as they accept the claims of a concept

## Decision Outcome

Chosen option: "one file, `TIES.als`", written by agents.

The file was tried first with a script, on two of the owner's projects. It found three faults in one, whose own
tests, some 500, all passed; and in the other a sentence that says too much. Against the script, four-loops shows the case so that it can be
read, makes on the file the checks that it makes on any claims, keeps the verdicts until a text changes, and records a
break in the journal; and no project copies a script that knows where four-loops keeps Alloy.

Agents write it because it says what the code does, so that it changes with the code. Only the sentences that it quotes are
the owner's, and each must stand in an entry. A claim that breaks there is no question to the owner, for the two endings of
such a question, that the claims lack something or that the sentence says too much, are both false where the code is
wrong.

### How it differs from a second file of Alloy for behaviour

[That page](0002-behaviour-in-a-second-alloy-file.md) proposes a model of one act through time, beside the concepts, and holds against
it that no check ties the two: a word renamed in a concept keeps its old name in the model. This file states nothing of a concept
again. It opens the claims themselves, so that a word renamed there fails the check here. And it knows no time, as no claim
does. That proposal stays open, and nothing here answers it.

### Consequences

* Good, because a sentence of the owner's can be tried where it is kept, between the concepts too.
* Good, because writing the file has somebody read each place where one concept hands something to another. Most of what the
  trial found was seen then, before Alloy ran.
* Bad, because the file is written by hand from the code, and nothing compares the two. When the code changes and the file does not, the
  claim holds and the program may not.
* Bad, because an agent who wants a check to pass can weaken the file, and only the diff shows it.
* Bad, because it is easy to write wrong. All three false alarms of the trial were slips of the file. This is why the guide asks, for
  each thing handed over, for a command that leaves it out and finds a promise broken.
* Bad, because `four-loops accept` tries the claims of the concept alone: that a proposal breaks a claim across concepts is told by
  `four-loops check`, before the owner is asked.
