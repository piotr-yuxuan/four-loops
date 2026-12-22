# Working in this repository

`four-loops` is a command-line tool in Rust that keeps the code of coding agents cohesive in a
project's concepts: one idea, one name, one place. Its own code follows the same rules.

When `docs/work/brief.md` exists, it is the owner's brief for the work in hand: read it first, and
again after every compaction.

## How the code is organised

By concept, not by layer:

- Each concept has one folder, `src/<concept>/`: its entry `CONCEPT.md`, which says what the concept
  means; a `CLAUDE.md` that imports the entry; its code with its unit tests; and its claims in Alloy,
  `CONCEPT.als`, where it has some.
- No concept's folder imports another's.
- A reaction between concepts lives in `src/syncs/`, which may import them all. `src/main.rs` only
  calls it.
- A name, a path, a digest or another value without meaning lives in `src/shared/`, which any
  concept may import.
- A value with meaning stays in the concept whose actions produce it. Another concept reaches it
  only through `src/syncs/`.

The folders are filled one plan after another: *Layout*, at the end, gives the tree as it is. A folder
that holds its entry alone still waits for its code.

## Before you write

1. Read the entry of the folder that you work in.
2. Before adding a type or a function, look for the concept and the code that already hold the
   idea: the entries first, then the tools below. Extend what you find. A rule that several places
   must agree on lives in one function or type.
3. Name things with the entries' words, never with a word that an entry avoids.
4. What an entry says is done in its concept is done there and nowhere else.
5. When a meaning has to change, propose the new text of the entry and its reason to the owner.
   Never change a meaning silently in code.

## Workflow

Every change follows the skill `workflow:plans`: load it before the first edit. Its parameters here:

- Plans are `docs/work/plans/NNN-slug.md`, not tracked. Each names the concepts that it touches, the
  entries that it read and, in its *Decisions*, any new dependency.
- Plans make no move on a concept, by the owner's word of 19 December 2026: what `workflow:plans`
  says of such a move, in its steps 1, 2, 4 and 5, and the skill `principles:concept-design` do not
  apply.
- The check is `nix develop -c make check`, from the root of the worktree. The shell brings the JDK,
  the Alloy jar and every tool named here but `codegraph` and the LSP tool.
- A change that alters what a command prints updates `docs/reference/` and the tutorial in the same
  commit.
- A decision about the tool whose reasons will be asked for again is a page of `docs/decisions/`, in
  MADR's short form.
- Do not run `make install` until the tree has the command `hook` again, which plan 033 brings. The hook
  of `.claude/settings.json` runs the `four-loops` on `PATH`; one without that command blocks every
  edit. Version 0.1.0, already installed, serves this repository meanwhile. If the hook blocks every
  edit, put the kept copy back: `cp ~/.local/bin/four-loops-0.1.0 ~/.local/bin/four-loops`.

Write en-US in code, comments and entries. clippy's `cognitive_complexity` at 10 stands for the
owner's McCabe limit of 10; a flat dispatch of the command line's verbs is the one exception.

Try a command of four-loops in a scratch project under `/var/tmp`, never by `cargo run -- <command>`
here, which would act on this repository. `check` alone writes nothing: `make concepts` runs it here.

## Tools, and when to use each

To find code, before you add or change a symbol:

- **codegraph**: run `codegraph init` once in each new worktree; without it, an index of the primary
  checkout answers in its place, without a word. Then `codegraph query <name>` finds a symbol,
  `codegraph callers <name>` who calls it, `codegraph impact <name>` what a change of it reaches. Run
  `codegraph sync` after your edits.
- **ast-grep**, for a search or a rewrite by structure: `ast-grep run -l rust -p 'Runner::start($$$)' src`.
- **The LSP tool**, for the exact definition and references of a Rust symbol. It indexes the folder
  where the session started: from the primary checkout it answers on that checkout's files, and on a
  worktree's file gives only the symbols of the file. There, rely on codegraph and the compiler. Ask
  again after a minute if a new session finds nothing.

To measure, on the release build, `cargo build --release --locked`; give the command and its result on
a dated page of `docs/explanation/`:

- **hyperfine**, for time.
- **heaptrack**, for memory: `heaptrack --record-only -o target/heaptrack <command>`, then
  `heaptrack_print target/heaptrack.zst`. Without `--record-only` it opens a window and waits.
  Valgrind's **massif** does the same more slowly: `--massif-out-file=target/massif.out`. Linux only.

To judge the tests of a concept:

- **cargo-mutants**: `TMPDIR=/var/tmp cargo mutants --test-tool nextest -o target -f 'src/<concept>/**'`.
  Use **nextest** for this alone: it runs each test in a process of its own, and each one that needs
  Alloy then compiles the Java runner again.

## Tests

- Take expectations from `docs/reference/` and the design, never from the code.
- Unit tests stand in the concept's folder; integration tests, in `tests/`, run the binary.
- Kill a surviving mutant with a test, or list it with the reason why it may live.

## Alloy's speed

- Alloy is fast only with the optimised solvers. `make natives` builds them, once per machine for
  these sources; `nix develop` exports them, or says that they are missing. Enter the shell again
  after building them.
- Measure Alloy only when the line `claims:` of `four-loops check --fresh` reads "with optimised
  natives".
- After a change to `scripts/minisat/`, run `make natives`, which checks it before installing it. A
  change of its budget, 16 propagations per literal, which no test checks, comes with new
  measurements in `docs/explanation/alloy-measurements.md`.

## Its own concepts

four-loops' own concepts are the entries of `src/<concept>/CONCEPT.md`, which `four-loops.toml` names
and `make check` checks with the binary under development. Only the owner settles a meaning, and only
the owner accepts an entry.

Their claims, `CONCEPT.als` beside the entry, are checked with them. `tests/own_claims.rs` plants one fault
at a time in the actions of these claims, and names every claim that then breaks. Give a claim that you add
its fault there: one that no fault breaks says nothing.

`.concepts/` is the old store of the same concepts, as the code was before it was organised by concept.
Leave it alone until it is retired: the hook of the installed `four-loops` guards it and speaks of it, and
nothing in the tree reads it, so that its advice on homes says nothing of the code below. Never run
`four-loops decision accept` or `four-loops open` in the owner's place: give them the command.

## Layout

```
four-loops.toml      where four-loops finds the concepts of this repository
.concepts/           the old store, which waits to be retired
src/main.rs          the entry point, which only calls `syncs`
src/concept/         Concept: the format of an entry, read, with all that is wrong with one
src/claim/           Claim: all that runs Alloy, an item's claims checked, the report cached
src/claim/checks.rs  the checks: static, consistent, not vacuous, distinct, independent, asserted;
                     instances reused, failures confirmed, deadlines
src/claim/sentence.rs
                     the sentence that a claim quotes in the comment above it
src/claim/counterexample.rs
                     the case that breaks a claim, and the lines that tell it
src/claim/alloy.rs   the Java runner: finding Java and the jar, compiling, the protocol
src/claim/description.rs
                     a file of claims as the runner describes it
src/claim/settings.rs
                     the table `[claims]` of `four-loops.toml`
src/claim/java/      the runner, one Java file embedded in the binary, and Kodkod's
                     MiniSat prover as upstream fixed it
src/acceptance/      Acceptance: the record of what the owner accepted, how an item stands against it,
                     the lines that a proposal changes
src/question/        Question: a case with its two endings, the recommendation held back, the answer
src/page/            Page, Wall, Advice and Journal: their entries, without code yet
src/wall/
src/advice/
src/journal/
src/syncs/           the synchronizations, one file per reaction: `check.rs`, all that is wrong
                     with a project's concepts and what awaits the owner; `project.rs`, its
                     settings, its concepts as proposed and as accepted, and its questions, read
                     once; `entry_accepted.rs`, `accept` and `decline`, and `after`, all that
                     follows from an acceptance; `question_answered.rs`, `question`;
                     `terminal.rs`, the owner's prompt; `command_line.rs`, the verbs
src/shared/          values without meaning: days, digests, paths, lines typed, files read,
                     found and written
docs/                tutorials, how-to guides, reference, explanation (Diátaxis), and the
                     decisions about the tool; `book/` is the design of the two books
tests/               integration tests, and the claims of a real project as a fixture
scripts/             the build of optimised native solvers
scripts/minisat/     the JNI wrapper of MiniSat that the build compiles, which runs
                     variable elimination past a budget, and its check
```
