# Writing integration tests

These tests run the binary as its users do, one file for each command or behaviour. The comment at
the head of a file names the page of `docs/` or the design that its expectations come from.

- Read `tests/common/mod.rs` before writing a helper: what two test files need lives there.
- Start every process through its `Project`: a scratch folder with a git repository and a home of its
  own, under the identity `tests@example.invalid`. No test reads or writes this repository's store,
  the user's home or their git configuration.
- `Project` also plays the owner at a terminal, for the commands that only the owner may run.
- A test that needs Alloy calls `common::alloy()` first, which says what is missing outside
  `nix develop`.
- `tutorial.rs` runs the tutorial's own text and `demo.rs` checks `examples/static-sql-lineage`: when
  one fails, find which is wrong, the page or the program, before you change either.
