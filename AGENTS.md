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

The tree does not follow this yet: *Its own concepts* and *Layout*, at the end, describe it as it is.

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
- After a merge that changes the binary, run `make install`: the hook runs the `four-loops` on
  `PATH`. If the hook blocks every edit, that binary is missing or broken: `make install` mends it.

Write en-US in code, comments and entries. clippy's `cognitive_complexity` at 10 stands for the
owner's McCabe limit of 10; the flat dispatch in `src/main.rs` is the one exception.

Try a command of four-loops in a scratch project under `/var/tmp`, never by `cargo run -- <command>`
here, which would act on this repository.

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
- Measure Alloy only when the line `alloy:` of `four-loops check --fresh` reads "with optimised
  natives". `make bench` measures against a clone of static-sql-lineage.
- After a change to `scripts/minisat/`, run `make natives`, which checks it before installing it. A
  change of its budget, 16 propagations per literal, which no test checks, comes with new
  measurements in `docs/explanation/alloy-measurements.md`.

## Its own concepts

The store `.concepts/` still holds four-loops' own concepts, as the code below renders them. `make
check` checks it with the binary under development.

- Only the owner settles a meaning, opens the store or adds to the baseline. Never run `four-loops
  decision accept` or `four-loops open` in their place: give them the command.
- The store stays frozen while plans are built. A plan that changes its format, or what the sweep
  finds here, migrates it in the same commit and says so in its *Decisions*.
- Renaming or removing a type that has a home, or a file that a concept claims, fails `make check`:
  change `code.toml` in the same commit, by `four-loops write .concepts/code.toml < copy`.
- Build plans that change the store one after the other: `concepts.lock` cannot be merged.

## Layout

```
.concepts/           four-loops' own concepts: their entries, homes and baseline
src/lib.rs           the library: the modules below, public, which the command line drives
src/main.rs          the command line: subcommands, exit statuses, output
src/store.rs         the concept store: layout, settings, locale, lock, state and its policy;
                     a project's stores, the root's and the domains', and managed paths
src/change.rs        the commands that change the store: init, adopt, write, restore,
                     freeze, open, records, homes
src/check.rs         the store's check: integrity, records, translations, the cache
src/records.rs       decision records and difference records
src/translation.rs   entries, `<concept>.<locale>.md`: front matter, digests, in step
src/spec.rs          the specification as the runner describes it: declarations, spans,
                     references, annotations, fragments, coverage, citations
src/assembly.rs      each store's `.als` files, with the stores above it and its ties,
                     assembled into one module, and every place that the runner reports
                     mapped back to the file that was written
src/migrate.rs       the move of a store from `spec/` and `en/` to pairs, verified
src/alloy.rs         the Java runner: finding Java and the jar, compiling, the protocol
src/checks.rs        the Alloy checks: consistent, not vacuous, distinct, independent,
                     asserted; instances reused, failures confirmed, deadlines
src/vocabulary.rs    words: splitting names, rejected words, retired names, homes
src/adapter.rs       the Rust adapter: declarations of a source file, by tree-sitter
src/rules.rs         the rules that names follow, which the hook and the sweep apply
src/hook.rs          Claude Code's hook protocol, and its decisions
src/page.rs          the page of concepts, which `concepts` prints and a session begins with
src/guidance.rs      what the hook adds of a name: its replacement, its bearers, its twins
src/wordnet.rs       a wordnet in WN-LMF, which `wordnet` reads for authors; never the hook
src/sweep.rs         the whole tree checked against the vocabulary, and the baseline
src/diff.rs          the store's change by meaning between a revision and the work tree
java/                the runner, one Java file embedded in the binary, and Kodkod's
                     MiniSat prover as upstream fixed it
examples/            the concept store of static-sql-lineage, in pairs, which tests/demo.rs
                     checks
docs/                tutorials, how-to guides, reference, explanation (Diátaxis), and the
                     decisions about the tool; `book/` is the design of the two books
tests/               integration tests and their fixtures, a store before pairs among them
scripts/             the benchmarks and the build of optimised native solvers
scripts/minisat/     the JNI wrapper of MiniSat that the build compiles, which runs
                     variable elimination past a budget, and its check
```
