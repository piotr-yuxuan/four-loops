---
status: proposed
date: 2026-12-20
decision-makers: the owner, whose earlier ruling it would change
---
# Model behaviour in a second file of Alloy, and TLA+ only after it

## Context and Problem Statement

A concept store says what the project's words mean, in Alloy, without time. The owner ruled on 19
December 2026 that four-loops checks no temporal property, and set TLA+ aside for later. On 20
December they asked whether using both Alloy and TLA+ would be "helpful, well-contained,
consistent, powerful", having seen that [Grace
Commons](https://github.com/scottromack/grace-commons/blob/main/evidence/verify.md) does so: there,
an Alloy file checks one state of the records, and a TLA+ file what happens across steps.

## Considered Options

* concepts alone, with no model of behaviour anywhere
* a second file of Alloy, beside the store, for one act at a time
* TLA+ beside Alloy, as part of four-loops

## Decision Outcome

Chosen option: "a second file of Alloy", in this order:

1. The concept store stays as it is. Nothing in it says `var`, and `four-loops check` asks nothing
   of time.
2. When one act of a project is worth checking, such as a withdrawal, a merge or an acceptance,
   write a small model of that act with Alloy's own `var`, in a file *beside* the store and not in
   it, using the store's words.
3. Take TLA+, or Quint, for the act whose history is long or whose parties are many, as when a
   copy is synchronised with a source that changes meanwhile. The prohibition is lifted, and
   nothing is built in four-loops for it until a project has such an act.

The owner's four words, weighed for TLA+ inside four-loops today:

| | |
|---|---|
| Helpful | For protocols, yes. Of the owner's projects one may have one: kb-mcp, which follows a remote source. |
| Well-contained | Yes, as a file that only reads the store's words. |
| Consistent | No, by itself. In Grace Commons each language declares its own types, and the two share the labels of the English rules. Nothing that its pages describe checks one file against the other. One idea defined twice, with nothing to keep the two in step, is what four-loops exists to prevent. |
| Powerful | More than is needed so far, at the price of a second language that the owner would have to trust without reading it. |

### What a trial showed

This page was tried on an act of four-loops itself: how a change of the specification waits for
the owner to accept its ruling ([acceptance.als](acceptance.als)). An agent proposes a ruling and
changes the specification under it; the owner accepts, or does not. The question is whether the
store can pass its check with a specification that the owner never read.

| Design | Can it? | Tried up to |
|---|---|---|
| The check asks whether the lock names a ruling that the owner accepted | **yes** | 3 rulings, 8 steps |
| The check asks whether the owner accepted the specification as it is, by its digest | no | 5 rulings, 12 steps |
| The same, but the digest is kept even when the owner was not shown the text | **yes** | 3 rulings, 8 steps |

Every answer came in less than three seconds. The second row was run by hand at that size: the file asks
for 4 rulings and 10 steps, to stay quick. The trial taught two things. The first design was
wrong before a line of it was written, and no test would have said so, since each of its steps was
right by itself. And a model answers the question that it is asked: its first version asked whether
each change *cited* an accepted ruling, and said that all was well, with two mends. Two readers
then asked whether the owner had *read* each change, and it found the hole at once. The second file
is worth its price, and it does not replace the readers.

### Consequences

* Good, because there is one language and one set of words, and nothing to translate.
* Good, because the concept store stays small and every one of its checks still applies.
* Bad, because the two files are not tied by any check: a concept renamed in the store keeps its old
  name in the model. Such a model is dated evidence for a decision, and not a guard.
* Bad, because Alloy answers for a bounded number of things and of steps, and grows slow with both: the first
  version of the trial took 95 seconds at twelve steps.

### Confirmation

In `nix develop`, from the repository's root, this prints for each question whether Alloy found a
story (`SAT`) or none (`UNSAT`):

```console
$ java -jar "$FOUR_LOOPS_ALLOY_JAR" exec -f -o /tmp/acceptance docs/decisions/acceptance.als
```

## Pros and Cons of the Options

### Concepts alone

* Good, because it is the least to keep.
* Bad, because four of the faults found in one of the owner's projects showed only through time.

### TLA+ beside Alloy, as part of four-loops

* Good, because it explores long histories, and can be compared with recorded runs of a program.
* Bad, because every concept that a behaviour needs is stated again in another language.
* Bad, because its tools would join Java, Alloy and its solvers among what a user installs.
