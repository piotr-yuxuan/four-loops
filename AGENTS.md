# Working in this repository

This repository holds `four-loops`, a command-line tool in Rust that keeps a project's
concepts as a formal specification in Alloy 6, beside an English translation, decision
records and a ledger of differences, and guards a coding agent's edits through a hook.
`docs/explanation/` says why; `docs/reference/` says what each command and file does.

## Workflow

Every change follows the skill `workflow:plans`; load it before the first edit. In
this repository: plans are `docs/work/plans/NNN-slug.md`, not tracked; the check is
`make check`, run in `nix develop`, whose shell provides the JDK and the Alloy jar
that the tests need. `make natives` builds the optimised solvers that the shell then
exports; `make bench` measures, against a clone of static-sql-lineage.

- Plans here make no move on a concept: the parts of `workflow:plans` on such a move (the
  last paragraph of its step 1, and what steps 2, 4 and 5 say of a move) and the skill
  `principles:concept-design` do not apply, by the owner's word of 19 December 2026. The
  rest of `workflow:plans` does.
- Tests take their expectations from the documentation in `docs/reference/` and from
  the design, never from the implementation. A test that needs a git repository or a
  home directory makes its own, through `tests/common/mod.rs`, with the identity
  `tests@example.invalid`.
- A page of `docs/` is listed in `docs/index.md` and in `docs/_quarto.yml`, from which `make book`
  makes the books of the documentation and of the monograph.
- The tutorial's commands are run by `tests/tutorial.rs`, and the example store of
  static-sql-lineage is checked by `tests/demo.rs`: a change that alters what a command
  prints updates the tutorial in the same commit.
- clippy's `cognitive_complexity` at 10 stands for the owner's McCabe limit of 10; the
  command line's flat dispatch in `src/main.rs` is the stated exception.
- A new dependency is named in its plan's *Decisions*.
- A decision about the tool whose reasons will be asked for again is a page of
  `docs/decisions/`, in MADR's short form; a decision on which a program acts is a ruling.
- A change to `scripts/minisat/` is checked by `make natives`, which runs the check on
  the library and on a variant with a budget of 0 before it installs anything. The
  budget itself, 16 propagations per literal, is checked by measurement only: a change of
  it comes with new measurements, added to `docs/explanation/alloy-measurements.md`.
- Alloy is fast only with the optimised solvers. `make natives` builds them once per
  machine for these sources, into `~/.cache/four-loops/natives/<key>`, which
  `scripts/build-native-solvers.sh --where` names; `nix develop`, in any clone or
  worktree, exports that folder as `FOUR_LOOPS_ALLOY_NATIVE`, or says in one line that it
  is missing. They are in use when the line `alloy:` of `four-loops check --fresh` reads
  "with optimised natives": measure Alloy only then. After `make natives`, enter the shell
  again.

## Its own concepts

Begin with the page that `four-loops concepts` prints, if your session did not begin with it: use
its words for what they mean here, and call the functions that it names.

four-loops keeps its own concepts in `.concepts/`, which `make check` checks and sweeps with
the binary under development; the hook runs the `four-loops` on `PATH`.

- Only the owner settles a meaning: propose a ruling, then ask them to run
  `four-loops decision accept <id>` at a terminal. Never accept one in their place.
- The owner opens the store, `four-loops open`, and adds to the baseline. The store stays
  frozen while plans are built; a plan that changes what a concept means asks the owner to
  open it.
- A plan that changes the store's format, or what the sweep finds in this tree, says in its
  *Decisions* what it does to this store: the migration in the same commit, and any addition
  to the baseline by the owner.
- A new type gets its home first, `four-loops home add <Concept> <Type>`, which a frozen
  store takes too.
- Two branches that both change the store conflict in `concepts.lock`, which four-loops
  cannot merge yet: build such plans one after the other.
- Renaming or removing a type that has a home, or a file that a concept claims, fails
  `make check`: change `code.toml` in the same commit, through
  `four-loops write .concepts/code.toml < copy`, since there is no `home remove`.
- Try commands in a scratch project, never `cargo run -- <command>` here: it acts on this
  store, and the hook does not take it for four-loops.
- After a merge that changes the binary, `make install`.
- If the hook blocks every edit, the `four-loops` on `PATH` is missing or broken: run
  `make install`, or ask the owner.

## Reuse before repetition

Before writing a function or a type, look for one with the same job in the modules
listed below. A rule that several places must agree on lives in one function or type.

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
