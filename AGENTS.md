# Working in this repository

`four-loops` is a command-line tool in Rust that keeps the code of coding agents cohesive in a
project's concepts: one idea, one name, one place. Its own code follows the same rules.

When `docs/work/brief.md` exists, it is the owner's brief for the work in hand: read it first, and
again after every compaction.

## How the code is organised

By concept, not by layer. A concept's folder, `src/<concept>/`, holds its entry `CONCEPT.md`; its claims in
Alloy, `CONCEPT.als`, where it has some; its code with its unit tests; and a `CLAUDE.md`, which `four-loops
page` writes and which imports the entry. `src/syncs/` alone may import every concept, and `src/main.rs` only
calls it. A sentence that several concepts keep together is claimed in `src/syncs/TIES.als`, which opens their
claims; there is none yet. Agents write it, as they write tests.

The folders are filled one plan after another: *Layout*, at the end, gives the tree as it is. A folder
that holds its entry alone still waits for its code.

Before you write in `docs/` or in `tests/`, read the `CLAUDE.md` of that folder.

<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
## The words of this project

Each concept of this project is one idea, with one folder. Its entry, the `CONCEPT.md` of that folder, says
in the owner's words what it means: read it before you write there.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you add a type or a function, look for the concept that already holds the idea, and extend it.
- Before you name a new type or function, run `four-loops ask <word>`: it says what the word means here and
  which names hold it.
- What is done in one concept is done there and nowhere else.
- No concept's folder imports another's. A reaction between concepts lives in `src/syncs/`; a name, a path or
  another value without meaning lives in `src/shared/`.
- A value with meaning stays in the concept whose actions produce it. Others reach it through a
  synchronization, never by a copy.
- Only the owner changes an entry, or its claims, `CONCEPT.als`. To propose a change, write the whole new text
  to `CONCEPT.proposed.md`, or `CONCEPT.proposed.als`, in the same folder, and ask the owner to run
  `four-loops accept <concept>`. Where such a file is there already, go on from it: it waits for the owner too.
  When an edit is refused with "File is in a directory that is denied by your permission settings", this is why.
- Before each commit, run `four-loops check` and mend every error. What awaits the owner is no error.

The concepts, each with its folder:

- **Acceptance** (`src/acceptance/`): keep the meaning the owner's: an item counts as the owner last accepted it, and only the owner accepts. Avoid: approve (say accept), ruling (say acceptance), lock (it is retired), freeze (it is retired), open (it is retired). Done only there: deciding whether an item is as the owner accepted it.
- **Advice** (`src/advice/`): tell an agent, at the moment it names something, what a word means here. Avoid: lint, violation, refusal (advice never refuses). Done only there: speaking to an agent about its names.
- **Claim** (`src/claim/`): find where a definition is at odds with itself before code is built on it. Avoid: rule (a claim is to be broken, not obeyed), specification (say claims, since it is retired). Done only there: running Alloy.
- **Concept** (`src/concept/`): state, in the owner's words, what each idea of a project is for, so that people and agents share one definition. Avoid: model (say concept), definition file (say entry), spec (say claim, for the Alloy part). Done only there: reading and writing the format of an entry.
- **Journal** (`src/journal/`): let the owner know whether the tool helps, from what happened rather than from impressions. Avoid: log (say journal), metric. Done only there: keeping the record of what the tool did and what came of it.
- **Page** (`src/page/`): give every agent the project's words before it writes, at no cost to the owner. Avoid: summary (say page), index (say page). Done only there: writing what an agent is given before it writes.
- **Question** (`src/question/`): bring the owner a decision in the form in which they decide best, when it is needed, and keep their answer. Avoid: ticket, difference (say question, since it is retired). Done only there: putting a choice to the owner.
- **Wall** (`src/wall/`): give each concept one place in the code, so that an idea is neither scattered nor copied unseen. Avoid: layer, home (say folder, since it is retired). Done only there: deciding whether one file may import another.
<!-- /four-loops:page -->

## Workflow

Every change follows the skill `workflow:plans`: load it before the first edit. Its parameters here:

- Plans are `docs/work/plans/NNN-slug.md`, not tracked. Each names the concepts that it touches, the
  entries that it read and, in its *Decisions*, any new dependency.
- Plans make no move on a concept, by the owner's word of 19 December 2026: what `workflow:plans`
  says of such a move, in its steps 1, 2, 4 and 5, and the skill `principles:concept-design` do not
  apply.
- Each source opens with its SPDX line; `make license`, a part of `make check`, names the ones that do not.
- The check is `nix develop -c make check`, from the root of the worktree. The shell brings the JDK,
  the Alloy jar and every tool named here but `codegraph` and the LSP tool.
- A change that alters what a command prints updates `docs/reference/` and the tutorial in the same
  commit.
- A decision about the tool whose reasons will be asked for again is a page of `docs/decisions/`, in
  the short form of [MADR](https://adr.github.io/madr/); page 0001 there says how it is used here.
- The hook of `.claude/settings.json` runs the `four-loops` on `PATH`, which `make install` puts there from
  this tree. After a merge that changes the hook, or what `check` says, install it again.

Write en-US in code, comments and entries. clippy's `cognitive_complexity` at 10 stands for the
owner's McCabe limit of 10; a flat dispatch of the command line's verbs is the one exception.

Try a command of four-loops in a scratch project under `/var/tmp`, never by `cargo run -- <command>`
here, which would act on this repository. Two are for this repository: `make concepts` runs `check`, which
writes nothing in the tree, and `cargo run --locked -- page` writes again what `check` finds out of step.

## Tools, and when to use each

To find code, after the entries and before you add or change a symbol:

- **codegraph**: run `codegraph init` once in each new worktree; without it, an index of the primary
  checkout answers in its place, without a word. Then `codegraph query <name>` finds a symbol,
  `codegraph callers <name>` who calls it, `codegraph impact <name>` what a change of it reaches. Run
  `codegraph sync` after your edits.
- **ast-grep**, for a search or a rewrite by structure: `ast-grep run -l rust -p 'Runner::start($$$)' src`.
- **The LSP tool**, for the exact definition and references of a Rust symbol. It indexes the folder
  where the session started: from the primary checkout it answers on that checkout's files, and on a
  worktree's file gives only the symbols of the file. There, rely on codegraph and the compiler. Ask
  again after a minute if a new session finds nothing.

To measure, `make measure`: the hook and the check, their time and their memory beside their budgets, on the
release build. For anything else, `cargo build --release --locked`, then one of these; give the command and its
result, with the date, in `docs/why/what-it-brings.md`:

- **hyperfine**, for time.
- **heaptrack**, for memory: `heaptrack --record-only -o target/heaptrack <command>`, then
  `heaptrack_print target/heaptrack.zst`. Without `--record-only` it opens a window and waits.
  Valgrind's **massif** does the same more slowly:
  `valgrind --tool=massif --massif-out-file=target/massif.out <command>`. Linux only.

To judge the tests of a concept:

- **cargo-mutants**, in a temporary folder of its own, removed afterwards:
  `(d=$(mktemp -d /var/tmp/mutants.XXXXXX) && trap 'rm -rf "$d"' EXIT && TMPDIR="$d" CARGO_BUILD_BUILD_DIR='{workspace-root}/target' CARGO_PROFILE_DEV_DEBUG=0 cargo mutants --test-tool nextest --minimum-test-timeout 90 -o target -f 'src/<concept>/**')`.
  The build stays in that folder, not in the user's cache, and `--timeout` would bound the builds too.
  Use **nextest** for this alone: it runs each test in a process of its own, and each one that needs
  Alloy then compiles the Java runner again. So, for a concept other than Claim, leave those out: end the
  command with `-- -E 'not (binary(/claims|tutorials/) or test(/^claim::tests::/))'`.

## Tests

- Take expectations from `docs/reference/` and the design, never from the code.
- Unit tests stand in the concept's folder; integration tests, in `tests/`, run the binary.
- Kill a surviving mutant with a test, or list it with the reason why it may live.

## Alloy's speed

- Alloy is fast only with the optimised solver. `make natives` builds it, once per machine for
  these sources; `nix develop` exports it, or says that it is missing. Enter the shell again
  after building it.
- Measure Alloy only when the line `claims:` of `four-loops check --fresh` reads "with optimised
  natives".

## Its own concepts

four-loops' own concepts are the entries of `src/<concept>/CONCEPT.md`, which `four-loops.toml` names
and `make check` checks with the binary under development, their page and their walls included.

Their claims, `CONCEPT.als` beside the entry, are checked with them. `tests/own_claims.rs` plants one fault
at a time in the actions of these claims, and names every claim that then breaks. Give a claim that you add
its fault there: one that no fault breaks says nothing.

An entry and its claims are the owner's, here as in any project of four-loops: the hook refuses an agent's edit of
them, in every worktree. Write the whole new text to `CONCEPT.proposed.md` or
`CONCEPT.proposed.als` beside the file, say in the plan what it changes and why, and commit it: `check` then
reads the claims as proposed, and says that the proposal awaits the owner. Never run `four-loops accept`,
`decline`, or `question answer` without `--choice`, in their place: give them the command. A question is put to them by the
skill `open-questions`, in Claude's dialog, where the hook keeps what they pick. When a proposal changes
a text that `tests/own_claims.rs` plants a fault in, make the test hold with the text as it is and as proposed.

## Layout

```
four-loops.toml      where four-loops finds the concepts of this repository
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
src/claim/keyword.rs the words that Alloy keeps for itself, named where one stands as a name
src/claim/settings.rs
                     the table `[claims]` of `four-loops.toml`
src/claim/java/      the runner, one Java file embedded in the binary
src/acceptance/      Acceptance: the record of what the owner accepted, how an item stands against it,
                     the lines that a proposal changes
src/question/        Question: a case with its two endings, the recommendation held back, the answer
src/page/            Page: a line for each item, the page put in `AGENTS.md` or found out of step there,
                     the file of an item's folder
src/wall/            Wall: where a file lies, whether it may import another, the crossings
src/wall/rust.rs     the imports of a source in Rust; `python.rs`, of one in Python; `clojure.rs`, of one in Clojure,
                     and which file declares each namespace
src/wall/configuration.rs
                     the walls written for import-linter
src/advice/          Advice: what an item says of a word, asked or held by a name that an edit adds, the
                     items nearest to a new type, and what is asked of the remarks that still stand
src/journal/         Journal: an event a line, appended and read, the owner's marks, the remarks that have no
                     end yet, the counts by part
src/syncs/           the synchronizations, one file per reaction: `check.rs`, all that is wrong
                     with a project's concepts and what awaits the owner; `project.rs`, its
                     settings, its concepts as proposed and as accepted, the claims across them, and its
                     questions, read once, and its walls and its sources; `entry_revised.rs`, `page`, all that is
                     made from the entries, written or found out of step; `entry_accepted.rs`, `accept` and `decline`, and all that
                     follows from an acceptance; `kept_in_git.rs`, what git is asked, and the line that
                     keeps there what the owner accepted; `claim_broken.rs`, what the check says of a
                     claim that breaks, and the question that it raises; `question_answered.rs`,
                     `question`, and a question put and answered in Claude's dialog;
                     `agent_edits_entry.rs`, the edits and the commands that an agent is refused;
                     `agent_names_something.rs`, `ask`, and what an agent is told of the names that an
                     edit adds;
                     `turn_ends.rs`, the remarks that still stand at the end of a turn, and `keep`;
                     `recorded.rs`, the one way to the journal, and what a check finds changed;
                     `event_marked.rs`, `journal`, read and marked by the owner;
                     `subagent_starts.rs`, the page given to a subagent; `template.rs`, `init`, what a
                     project is given; `claude_settings.rs`, what Claude Code's settings of a
                     project lack; `hook.rs`, Claude Code's protocol alone; `shell.rs`, the
                     simple commands of a shell's line, which the hook reads; `terminal.rs`, the
                     owner's prompt; `command_line.rs`, the verbs
src/shared/          values without meaning: days, digests, paths, lines typed, sentences, files read,
                     found and written, the words of names, the syntax trees of sources and the names
                     at their top level, where git keeps a repository
src/shared/source/rust.rs
                     the names of a source in Rust; `python.rs`, of one in Python; `clojure.rs`, of one in Clojure,
                     and the forms that it holds
template/            what `four-loops init` gives a project, embedded in the binary by `build.rs` and
                     `src/syncs/template.rs`: `common/` to each; `new/`, and `rust/`, `python/` or `clojure/`, to
                     one without sources. A name ends in `.tmpl`, and `dot-` begins one that begins
                     with a dot, so that no tool here takes the file for its own. The skills and
                     their agents are those of `.claude/`, embedded too
docs/                tutorials, how-to guides, reference and `why/`, the explanation (Diátaxis), and the
                     decisions about the tool; `book/` makes a book of them, whose first page is README.md;
                     `diagrams/` makes each diagram, light and dark, from one source and one palette. `fr/`,
                     `zh-TW/` and `zh-CN/` hold the translations of all of it, and `README.<language>.md` those of the
                     README; `vocabulary.csv` says what each term is called there
tests/               integration tests, and as fixtures the claims of a real project and the names that
                     two histories added, each remark on them judged
LICENSE              the EUPL 1.2
.github/workflows/ci-cd.yml
                     the checks, the binaries, the book and the release on GitHub, told in
                     `docs/how-to/release-a-version.md`
evals/               what anybody can measure again: a trial of agents on a public project, `RULE.md` and `trial.py`;
                     `before-after/`, that project counted at three commits, and `kb-mcp/`, another at two
                     versions. `RESULTS.md` tells all that came of the first two, `README.md` how to run
                     them, and `docs/why/` what it all shows
scripts/             the build of the optimised native solver, the links to Alloy, a JDK and this
                     solver that `make install` makes beside the binary, and what `make measure` runs
```
