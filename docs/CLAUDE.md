# Writing in `docs/`

These pages are for people: the owner reads them to understand, not to skim.

- Put a page where [Diátaxis](https://diataxis.fr/) puts it, and give it that one job:
  - `tutorials/`: a lesson that the reader follows from start to end, and that always works;
  - `how-to/`: the steps to one goal, for a reader who knows the tool;
  - `reference/`: what each command, file and variable is, complete and dry;
  - `explanation/`: why it is so, and what was measured.
- List a new page in `index.md` and in `_quarto.yml`; take a removed one out of both.
- Write British English, linearly: each idea where it is first needed, with a worked example.
- Call a thing by what it is, never by a number, such as a plan's or a decision's.
- State only what the tool does today. `reference/` is the contract that the tests hold it to, so be
  exact there.
- A dated measurement, and an accepted page of `decisions/`, is a record: never rewrite one, add
  another.
- In the output that a page shows, `...` stands for what varies or is left out, and a line `> ...` is
  typed by the owner at a terminal.
- `tests/tutorials.rs` runs every command of the two tutorials, `tutorials/a-new-project-in-python.md` and
  `tutorials/an-existing-project-in-rust.md`, and compares what they print.
- See the result with `make book`.
