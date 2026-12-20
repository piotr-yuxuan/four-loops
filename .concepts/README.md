# Concepts

This folder holds the project's concepts, managed by four-loops. Each concept is a pair:
its part of the specification in Alloy 6, `<concept>.als`, and its entry, a translation in
the store's locale written for people first, `<concept>.<locale>.md`. Beside them: decision
records (`decisions/`), the known differences between code and specification
(`differences/`), how the code renders the concepts (`code.toml`), the settings
(`four-loops.toml`) and a lock (`concepts.lock`).

Read the entries first: `four-loops concepts <path>` lists those of the stores that a file
reads, this one and each domain's `.concepts/` on its path. The Alloy is the source of
truth: read it to settle a doubt, and run `four-loops check` for what follows from it,
rather than relying on your own reading.

Change it through four-loops, which validates and records every change:

- `four-loops check` checks the store, and the specification with Alloy;
- `four-loops adopt <path>` validates and records an edit made by hand;
- `four-loops write <path> < file` writes a file and records it, for agents;
- `four-loops restore <path>` returns a file to its recorded version;
- `four-loops decision new`, `four-loops difference new` and `four-loops home add`;
- `four-loops decision settle`, `four-loops difference close` and `four-loops ack` settle records;
- `four-loops freeze` and `four-loops open` set the state.
