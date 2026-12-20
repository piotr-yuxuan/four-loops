# Documentation

four-loops keeps a project's concepts as a formal specification in Alloy 6, beside an English
translation, decision records and a ledger of differences, checks them with Alloy, and guards
a coding agent's edits through a hook. These pages are arranged after
[Diátaxis](https://diataxis.fr/): learn by doing, do a task, look something up, understand why.

## Tutorials

- [Your first concept store](tutorials/getting-started.md): a lending library, from an empty
  folder to a checked store, a concept defined twice found, and an edit advised on.

## How-to guides

- [Install the hook in Claude Code](how-to/install-the-hook.md)
- [Adopt four-loops in an existing project](how-to/adopt-in-an-existing-project.md)
- [Point the docs at the concepts](how-to/point-the-docs-at-the-concepts.md)
- [Add a domain](how-to/add-a-domain.md)
- [Tie domains together](how-to/tie-domains.md)
- [Have a meaning accepted](how-to/have-a-meaning-accepted.md)
- [Change the specification](how-to/change-the-specification.md)
- [Migrate a store to pairs](how-to/migrate-to-pairs.md)
- [Retire a name](how-to/retire-a-name.md)
- [Find words to avoid](how-to/find-words-to-avoid.md)
- [Record a difference between code and specification](how-to/record-a-difference.md)
- [Freeze the store while plans are executed](how-to/freeze-the-store.md)
- [Run four-loops in CI](how-to/run-in-ci.md)
- [Speed up Alloy](how-to/speed-up-alloy.md)
- [Review a plan with the kernel diff](how-to/review-with-the-diff.md)

## Reference

- [Commands](reference/commands.md): every command, its options and exit statuses.
- [The concept store](reference/store.md): the files of `.concepts/`, the root's and the
  domains', their formats, and what each state allows.
- [Checks](reference/checks.md): what Alloy checks, how, and its settings.
- [The hook](reference/hook.md): Claude Code's contract, and every rule.
- [Environment](reference/environment.md): the variables four-loops reads.

## Explanation

- [Concepts first](explanation/concepts-first.md): the problem, and two sources of truth.
- [The four loops](explanation/the-four-loops.md): what each cadence protects, and why the
  edit hook is the one that pushes.
- [Formal checks](explanation/formal-checks.md): what each check means, and what bounded
  analysis can and cannot say.
- [Running Alloy fast](explanation/running-alloy-fast.md): why Alloy 6.2 is slow out of the box,
  and what four-loops does about it.
- [What the first exercise showed](explanation/first-exercise.md): four-loops tried on one project,
  and what that does not prove.
- [Integrity](explanation/integrity.md): why only the tool writes the store, and where the
  guarantee comes from.
- [Words and names](explanation/words-and-names.md): the vocabulary, and why most rejected
  words only advise.

## Decisions

Why the tool is as it is, one page per decision, in the short form of
[MADR](https://adr.github.io/madr/):

- [Keep decisions about the tool in MADR pages](decisions/0001-keep-decisions-about-the-tool-in-madr.md):
  accepted.
- [Model behaviour in a second file of Alloy, and TLA+ only after
  it](decisions/0002-behaviour-in-a-second-alloy-file.md): proposed, for the owner to answer.

## Research

- [The idea's record](research/README.md): every document, note and session that recorded
  the idea behind four-loops, from October 2026, each with its dates and history; how each
  project used it; the owner's dated positions. Kept as written, not kept up to date.

## Example

- [static-sql-lineage](../examples/static-sql-lineage/README.md): the concept store of a real
  Rust project, which the tests check.
