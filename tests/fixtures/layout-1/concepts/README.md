# Concepts

This folder holds the project's concepts, managed by four-loops: a formal specification in
Alloy 6 (`spec/`), its English translation (`en/`), decision records (`decisions/`), the
known differences between code and specification (`differences/`), how the code renders
the concepts (`code.toml`) and a lock (`concepts.lock`).

Change it through four-loops, which validates and records every change:

- `four-loops check` checks the store, and the specification with Alloy;
- `four-loops adopt <path>` validates and records an edit made by hand;
- `four-loops write <path> < file` writes a file and records it, for agents;
- `four-loops restore <path>` returns a file to its recorded version;
- `four-loops decision new`, `four-loops difference new` and `four-loops home add`;
- `four-loops decision settle`, `four-loops difference close` and `four-loops ack` settle records;
- `four-loops freeze` and `four-loops open` set the state.
