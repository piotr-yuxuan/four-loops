---
status: accepted
date: 2026-12-20
---
# Keep decisions about the tool in MADR pages

## Context and Problem Statement

four-loops records rulings on a project's concepts in its store. The reasons behind four-loops
itself, such as why a store's files are assembled into one module, are in plans that git does
not track, and in comments. Whoever clones the repository does not find them. Where should
they be kept?

## Considered Options

* plans alone, as before
* rulings in four-loops' own concept store
* pages in the form of MADR, tracked by git

## Decision Outcome

Chosen option: "pages in the form of MADR", because what a reader wants of such a decision a year
later is what else was considered and what it cost, for which a ruling has no place, and because
nothing that a ruling does, such as authorising a change or retiring a name, is needed here.

The pages follow the short form of [MADR](https://adr.github.io/madr/), version 4. A decision on
which a program acts is a *ruling*, and stays in a concept store
([its records](../research/the-tool-at-0.1/reference/store.md#decisions)). The status is `proposed`, `accepted`, `rejected`
or `superseded by <page>`. A page that would undo something that the owner decided stays `proposed`
until they answer it. An accepted page is not rewritten: another takes its place, and its status
says which.

### Consequences

* Good, because the reasons travel with the code.
* Bad, because there are two places for decisions. The line between them is whether a program acts
  on the decision.
* Bad, because no command checks a page. A status that nobody brings up to date misleads, so
  there are few pages.

The plans written before this page stay where they are. A reason is moved here when it is needed
again.
