# The template

`four-loops init rust`, `four-loops init python` and `four-loops init clojure` give the current folder, which becomes the root of the project,
all that four-loops needs. The project may be new or have years of code.

`init` replaces nothing. It creates a file that is missing, completes four files that it knows how to complete, and
leaves every other file as it is. It can be run again: a second time, it changes nothing, and
after an update of four-loops it gives what is missing ([update a project](../how-to/update-what-init-gave.md)). The texts that it writes are
four-loops' own, under the EUPL v1.2.

## A new project, or one that has code

A project is new when it has no `four-loops.toml` and git sees no source in it, in Rust, in Python or in Clojure, and none of the
manifests `Cargo.toml`, `pyproject.toml`, `setup.py`, `deps.edn`, `bb.edn` and `shadow-cljs.edn`. A folder that holds a README, a licence or a `.git` alone is new.

- A new project gets a project that builds and whose tests pass, with one example concept, *Order*. Below a workspace of
  cargo, it builds once [the workspace lists it](#what-it-prints).
- A project that has code gets neither the example nor the files that build it: *Order* on its page of concepts would mislead
  every agent there. The skill `concept-design` finds its own concepts instead.

## The files

Paths are from the project's root. `<concepts>` is the folder of [the settings](settings.md) of that name.

| File | Given to | If it exists |
|---|---|---|
| `four-loops.toml` | every project | left, and read: what follows uses its `concepts` |
| `.claude/settings.json` | every project | [completed](#claudesettingsjson) |
| `.claude/skills/concept-design/`, `.claude/skills/cold-reader/`, `.claude/skills/open-questions/`, `.claude/skills/reader-of-meaning/` | every project | each file left |
| `.claude/agents/careful-reader.md`, `.claude/agents/cold-reader.md`, `.claude/agents/question-reader.md` | every project | each left |
| `AGENTS.md` | every project, with [the page of concepts](page.md); a new one with a few lines above it | completed: the page is written in its place or, where there is none, at the end; in a new project, the lines that call *Order* an example and say what to run before each commit come before it |
| `CLAUDE.md` | every project: the line `@AGENTS.md`; none whose settings name [another file](page.md#in-another-file) for the page, which is then given in place of `AGENTS.md` | completed: that line is added at the end, unless it is there |
| `<concepts>/<concept>/CLAUDE.md` and, in Python, `.four-loops/walls/` | as [`four-loops page`](commands.md#page) writes them | as `four-loops page` does |
| `docs/index.md`, and an `index.md` in `docs/tutorials/`, `docs/how-to/`, `docs/reference/` and `docs/explanation/` | a project without a folder `docs/` | the whole folder is left |
| `<concepts>/order/CONCEPT.md`, `<concepts>/order/CONCEPT.als` | a new project | left |
| `Makefile`, `.gitignore` | a new project | left |
| `Cargo.toml`, `src/lib.rs`, `src/order/mod.rs`, `src/syncs/mod.rs`, `src/shared/mod.rs`, `tests/order.rs` | a new project in Rust | left |
| `pyproject.toml`, `src/<package>/__init__.py`, the `__init__.py` of `order/`, `syncs/` and `shared/` there, `tests/test_order.py` | a new project in Python | left |
| `deps.edn`, `src/<package>/order/core.clj`, `test/<package>/order_test.clj`, `test/<package>/tests.clj` | a new project in Clojure | left |

The skills are left even when a later four-loops brings others: remove one, then run `init` again, to have its new text.

In Clojure, `make test` runs `clojure -M:test`: `tests.clj` loads each file below `test/` whose name ends in `_test`, `.clj` or `.cljc`, then runs
every test that it finds. It uses the `clojure` of your machine, and `deps.edn` names no version of Clojure. `init` fetches nothing. That command fetches Clojure
itself at its first run, where your machine does not have it yet.

### Names

The name of a new project is that of its folder in lower case, where each run of characters other than ASCII letters
and digits becomes one `-`, or one `_` in the name of the package. `project` comes first when a digit would:
`2026 Groceries` gives `project-2026-groceries` and `project_2026_groceries`. A name with no such letter or digit is `project`.
In Clojure, the folders bear the name with `_` and the namespaces that with `-`: `src/project_2026_groceries/order/core.clj` holds
`project-2026-groceries.order.core`.

`project` also comes before a name that the language keeps for itself, since the new project would not build, or would
hide a part of the language from its own code:

- in Rust, a keyword, or one of `alloc`, `core`, `proc_macro`, `std` and `test`: a folder `test` gives `project-test`;
- in Python, a keyword, or a module of the standard library of Python 3.14: a folder `calendar` gives `project-calendar`
  and the package `project_calendar`;
- in Clojure, one of `clojure`, `cljs` and `java`: a folder `java` gives `project-java`.

### four-loops.toml

| Project | `concepts` |
|---|---|
| in Rust | `src`; where a project that has code has no such folder, `init` says which three paths to set |
| in Python, new | `src/<package>` |
| in Python, with one package in `src/` | that package, such as `src/groceries` |
| in Python, with none there or several | `src`, and `init` says which three paths to set |
| in Clojure, new | `src/<package>` |
| in Clojure, with code in one folder of `src/` | that folder, or the one below it for as long as a folder holds one folder alone, and no source but one of that folder's name: `src/groceries`, or `src/com/groceries` |
| in Clojure, with none there or several | `src`, and `init` says which three paths to set |

`syncs` and `shared` are the folders of these names in `concepts`.

### .claude/settings.json

| Key | Holds |
|---|---|
| `permissions.allow` | the commands that an agent runs without asking and that decide nothing: `four-loops check`, `page`, `ask`, `keep`, and `question ask`, `show` and `answer` |
| `permissions.deny` | what only the owner does: `Edit(**/<concepts>/*/CONCEPT.md)`, `Edit(**/<concepts>/*/CONCEPT.als)`, `Edit(**/.four-loops/**)`, `Bash(four-loops accept*)`, `Bash(four-loops decline*)`, `Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [the hook](hook.md), `four-loops hook claude`, for `Edit`, `Write`, `Bash`, `StructuredOutput` and `SubagentHandback`; and, in an entry of its own, for `AskUserQuestion` |
| `hooks.PostToolUse` | the same command, for `Edit` and `Write`; and, in an entry of its own, for `AskUserQuestion` |
| `hooks.SubagentStart` | the same command, for `Explore` and `Plan` |
| `hooks.Stop`, `hooks.SubagentStop` | the same command, with no matcher |

What each rule costs or spares:

- **What is allowed** holds once the owner has said to Claude Code that they trust the folder.
  - Without `question ask`, Claude Code would show the owner that command, and in it the recommendation that they are to see only
    after they have answered.
  - Without `keep`, the owner would have to approve each reason that an agent gives [at the end of
    its turn](advice.md#at-the-end-of-a-turn).
- **The deny rules begin with `**/`**, so that they also cover the worktrees that lie in the project.
- **Those on an entry and its claims name one folder below `concepts`**, and not any depth. An entry that lies deeper is guarded by [the
  hook](hook.md#beside-the-deny-rules) alone. A rule for any depth would refuse `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`, by
  which an agent begins a proposal: Claude Code also asks whether `src/order/CONCEPT.proposed.md/CONCEPT.md` may be written, in
  case the target is a folder.
- **A project that has the former rules**, with `/**/` before the file, keeps them until somebody takes them out.

What is completed in a file that exists:

- **It keeps all that it holds**, its keys in their order, and gets what it lacks after that.
- **A rule is there** when its text is.
- **An entry of the hook is there** when the entries of its event that run `four-loops hook claude` name, in their
  matchers together, every tool of its own, or when one of them is for all, with no matcher, with `*` or with `.*`; otherwise one
  entry is added, and none is changed. `AskUserQuestion` has an entry of its own so that a project set up before it gets that
  entry alone, and none that overlaps with those it has.
- **The file is written again** with an indentation of two spaces; one that lacks nothing is not written at all.

## The example

*Order* is a whole concept, to be read and copied, then removed once the owner has accepted one of their own: an entry,
four claims, its code and the test of the code. The claims pass, and the owner has not accepted it, so that the first
`four-loops check` says:

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` runs the project's tests, `cargo test` or Python's `unittest`, then `four-loops check` where four-loops is
installed. Where it is not, such as in CI, it says so and passes. `AGENTS.md` tells agents to run it before each commit; in
a project that had a `Makefile`, which may hold no such target, it names the tests and `four-loops check` instead.

## What it prints

One line for each file, sorted by path:

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

Then, each when there is something to say:

- the files that git ignores, each with the rule that does it: no worktree or clone will have them;
- the line that stages each file of this list that git does not hold as it is, for the owner to commit, one that an earlier `init` made
  included: `git add -A` where nothing else in the repository waits to be added and git ignores none of these files, else
  a `git add` that names each of them but the ignored ones; it begins with `git init &&` where there is no repository;
- the first time, in a project that has code, or whose `Makefile` was left as it is, the line to add to the project's own check:

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- in a new project in Rust below a workspace of cargo, the path to add to the `members` of that workspace, unless its
  `members` or its `exclude` cover it: cargo builds no crate below a workspace that knows nothing of it. `init` changes no
  file outside its folder;
- in a project that has code, the first time, the folders that `init` chose, since the project's own rules may ask for others,
  as [a project cut into layers](../how-to/in-a-project-cut-into-layers.md) does:

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- in its place, the three paths to set in `four-loops.toml`, when it cannot be told which folder holds the code, for a folder such as
  this project may have: `src/groceries` or, where nothing is in `src/`, `crates/groceries/src` in Rust and `groceries` in Python; in Clojure, always `src/groceries`;
- the first time, the next step: a new session of Claude Code, since one that runs already has no hook, and the skill
  `concept-design`;
- in a folder that is not the root of its git repository, where to start: `Claude Code reads .claude/settings.json only
  in a session that starts in <folder>`. In another session [nothing is refused](hook.md#beside-the-deny-rules).

## What it does not do

`init` does all that it can, then names on standard error what it could not do, and exits 1:

- **a link is never written through**, nor replaced, since what it leads to may serve other projects. A file or a folder
  that is a link is left as it is, and named when it lacks something. Two cases need nothing: a `CLAUDE.md` that leads to
  `AGENTS.md`, and an `AGENTS.md` that leads to another file of the project, in which the page is written;
- a `.claude/settings.json` that is no JSON, or whose lists are none, is left as it is;
- a new project is given whole or not at all. When a file that a new project alone is given cannot be created, such as
  `tests/order.rs` where a file is named `tests`, `init` removes each file that it has just created and completes none: with
  half of them there, the next run would take the project for one that has code;
- the page is not written while an entry does not read, while its markers are no pair, or where `concepts` names no folder.

Where `four-loops.toml` exists and does not read, `init` writes nothing, and [exits 2](commands.md#exit-statuses).
