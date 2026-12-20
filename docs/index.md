---
toc: false
---

# Where to begin

four-loops keeps the words of a project clean while coding agents write its code. The meaning of each
word is stated in Alloy, where a program can check it, and in plain language beside it, where people
can. The owner accepts every change of meaning. The agents are given the words at the start of each
session and at each edit.

**You own a project, and wonder whether this is for you.** Read
[Concepts first](explanation/concepts-first.md), then
[what the first exercise showed](explanation/first-exercise.md), which says plainly what is not yet
proved. If you go on, the one thing that you will have to do yourself is to
[accept a meaning](how-to/have-a-meaning-accepted.md).

**You write the concepts**, or you are an agent who does. Do
[the tutorial](tutorials/getting-started.md), a quarter of an hour on a lending library. Keep
[Change the specification](how-to/change-the-specification.md) at hand, and
[Checks](reference/checks.md) for what Alloy's answers mean.

**You set it up for others.** [Install four-loops](how-to/install-four-loops.md),
[adopt it in an existing project](how-to/adopt-in-an-existing-project.md) one step at a time,
[install the hook](how-to/install-the-hook.md), and [run it in CI](how-to/run-in-ci.md).

A word that you do not know is probably in [the words of four-loops](reference/words.md).

The pages are of four kinds, after [Diátaxis](https://diataxis.fr/): to learn by doing, to do one
thing, to look something up, and to understand why.

## Learn by doing

- [Your first concept store](tutorials/getting-started.md): from an empty folder to a checked store, a
  concept defined twice and found, and an edit advised on.

## Do one thing

Begin:

- [Install four-loops](how-to/install-four-loops.md)
- [Adopt four-loops in an existing project](how-to/adopt-in-an-existing-project.md)
- [Install the hook in Claude Code](how-to/install-the-hook.md)
- [Point the docs at the concepts](how-to/point-the-docs-at-the-concepts.md)

Settle what a word means:

- [Have a meaning accepted](how-to/have-a-meaning-accepted.md)
- [Change the specification](how-to/change-the-specification.md)
- [Find words to avoid](how-to/find-words-to-avoid.md)
- [Retire a name](how-to/retire-a-name.md)
- [Add a domain](how-to/add-a-domain.md)
- [Tie domains together](how-to/tie-domains.md)

Build, and review:

- [Freeze the store while plans are executed](how-to/freeze-the-store.md)
- [Record a difference between code and specification](how-to/record-a-difference.md)
- [Review a plan with the kernel diff](how-to/review-with-the-diff.md)

Keep it running:

- [Run four-loops in CI](how-to/run-in-ci.md)
- [Speed up Alloy](how-to/speed-up-alloy.md)
- [Migrate a store to pairs](how-to/migrate-to-pairs.md)

## Look something up

- [The words of four-loops](reference/words.md): what these pages mean by each of their own words.
- [Commands](reference/commands.md): every command, its options and exit statuses.
- [The concept store](reference/store.md): the files of `.concepts/`, their formats, and what each
  state allows.
- [Checks](reference/checks.md): what Alloy checks, how, and its settings.
- [The hook](reference/hook.md): what it reads, what it answers, and every rule.
- [Environment](reference/environment.md): the variables that four-loops reads.

## Understand why

- [Concepts first](explanation/concepts-first.md): what goes wrong without it, and where meaning and
  behaviour live.
- [The four loops](explanation/the-four-loops.md): one change of meaning, followed from a conversation
  to an edit.
- [Words and names](explanation/words-and-names.md): what a program can tell from a name, and why most
  of its answers are advice.
- [Pairs and domains](explanation/pairs-and-domains.md): why a store is cut into small files, and into
  several stores.
- [Integrity](explanation/integrity.md): what stops an agent from changing the words, and what does not.
- [Formal checks](explanation/formal-checks.md): what Alloy is asked, and what its answers are worth.
- [Running Alloy fast](explanation/running-alloy-fast.md): where the time went, and what was done.

## Records

They are dated. A correction says that it is one.

- [What the first exercise showed](explanation/first-exercise.md), 20 December 2026.
- [The measurements behind running Alloy fast](explanation/alloy-measurements.md), from 26 November 2026.
- [Decisions about the tool](decisions/0001-keep-decisions-about-the-tool-in-madr.md), one page for each
  choice whose reasons will be asked for again:
  [behaviour in a second file of Alloy](decisions/0002-behaviour-in-a-second-alloy-file.md), which is
  proposed and waits for its answer.
- [The example store](../examples/static-sql-lineage/README.md): the concepts of a real project in Rust,
  which the tests check.

For the ideas behind all this, with their evidence and their critics, there is a longer book,
[Concepts that hold](research/monograph/index.md). It was written from
[the idea's record](research/README.md), the notes and sessions of October to December 2026, kept as
they were.
