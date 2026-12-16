# Point the docs at the concepts

This guide gives a project's own documentation the few lines that send people and agents to
its concepts, rather than a copy of them that would drift. The concepts live in the stores;
the documentation says where, how to read them, and how they change.

## The lines to keep

Put a short section like this one in the project's `AGENTS.md`, `CONTRIBUTING.md` or
`docs/README.md`, with the project's own folders:

```markdown
## Concepts

The project's concepts live in `.concepts/`, and each domain's in a `.concepts/` beside its
code, such as `src/lending/.concepts/`. Each concept is a pair: its entry,
`<concept>.en-GB.md`, written for people, and its part of the specification in Alloy,
`<concept>.als`, which is the source of truth.

- Before working on a file, run `four-loops concepts <path>`: it lists the entries of the
  stores that the file reads, the root's first. Read those entries first.
- Read the Alloy to settle a doubt that an entry leaves.
- For what follows from the concepts, run `four-loops check` rather than reasoning from the
  Alloy: it checks every store's specification with Alloy.
- Change the concepts through four-loops, never by hand: `four-loops write <path> < file`,
  citing an accepted ruling with `--decision <id>` for the specification, and
  `four-loops difference new` where the code finds a concept wrong.
```

## What not to keep

- No copy of an entry's text, of a concept's list or of a diagram derived from them: each
  drifts from the store at its next change, and the store's check never sees it.
- No rule that a check enforces: the hook and `four-loops check` say it where it applies, at
  the moment it applies.

The root store's `README.md`, which `four-loops init` writes, says the same for whoever opens
the folder.
