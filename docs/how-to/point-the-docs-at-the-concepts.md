# Point the docs at the concepts

This guide gives a project's own documentation the one line that sends people and agents to
its concepts, rather than a copy of them that would drift. The concepts live in the stores;
the documentation says where, how to read them, and how they change.

## The line to keep

Claude Code needs none when its sessions begin with the page
([Install the hook](install-the-hook.md)). For any other agent, and for people, one line in the
project's `AGENTS.md`, `CONTRIBUTING.md` or `docs/README.md` is enough:

```markdown
Before you name or change anything, run `four-loops concepts <path>`: it prints this project's words, what each means, what to say instead of the words to avoid, and the functions to reuse.
```

The page that it prints says how the words change, and the root store's `README.md` says the rest.

## What not to keep

- No copy of an entry's text, of a concept's list or of a diagram derived from them: each
  drifts from the store at its next change, and the store's check never sees it.
- No rule that a check enforces: the hook and `four-loops check` say it where it applies, at
  the moment it applies.

The root store's `README.md`, which `four-loops init` writes, says the same for whoever opens
the folder.
