# Checks

`four-loops check` runs the checks of this page on the store's specification, after the
store's own checks (integrity, records, translations; see [store.md](store.md)). Each check
is derived from the specification's structure: none is written by hand. A failing check
prints `error: <check>: <subject>: <detail>`; the summary line `alloy:` gives the counts.

## Settings

In `.concepts/four-loops.toml`:

| Key | Default | Meaning |
|---|---|---|
| `[spec] root` | `spec/concepts.als` | The root module, a file under `spec/`, relative to `.concepts/`. The modules it opens live in its folder or below. |
| `[spec] scope` | `3` | Atoms per signature in every derived check. |
| `[spec] confirm_scope` | `5` | An inconsistent, vacuous, identical or derivable verdict is run again at this scope, and fails only if it still holds there. |
| `[spec] shortcuts` | `true` | Joint non-vacuity and the reuse of instances. `false` runs every item alone, for comparison; the verdicts are the same. |
| `[alloy] solver` | `minisat` | The SAT solver, by Alloy's identifier: `minisat`, `glucose`, `sat4j`. When its native library does not load, SAT4J runs and the summary says so. |
| `[alloy] symbolic_bounds` | `false` | Pardinus's symbolic bounds, which Alloy 6.2 adds by default and which make it quadratic in the number of relations. |
| `[alloy] timeout` | `60` | Seconds per command; past it the command is undecided. |

## The checks

| Check | Subject | Passes when | Runs |
|---|---|---|---|
| consistent | the specification | an instance satisfies every fact | one; when none fits the scope, one more at `confirm_scope`, which names the facts of an unsat core when none exists there either; when that run passes its deadline, the verdict is undecided, not failed |
| not vacuous | each signature that may be empty, each field, each parameterless function | some instance has it non-empty | one joint run for all; one per subject only when the joint run finds nothing |
| distinct | each pair of fields, parameterless functions or subset signatures of the same type | some instance gives them different values | none for a pair that an earlier instance told apart; then one joint run per round until no instance separates any remaining pair |
| independent | each field, and the extent of each subset signature | in two states of a copy whose fields and subset signatures are variable, it changes while every other stays | one per subject |
| asserted | each command of the specification | a `run` finds an instance, a `check` finds no counterexample; `expect 1` or `expect 0` reverses that | one per command, at its own scope |

- A **failed consistency check stops the rest**, whose verdicts would be vacuous.
- A pass of the independence check reads **not shown derivable**: a subject that some fact
  fixes beyond the bounds may still pass. A failure means that the other concepts fix the
  subject: it belongs in a function, a derived term, or needs a fact of its own.
- A **specification that declares `var`**, in its root module or in any module it opens,
  gets the consistency and assertion checks only; the others are reported as not applicable.
  Keep the kernel static, so that every check applies to it.
- **Instances are reused**: every satisfiable run evaluates every candidate of the
  distinctness check, so a pair that the consistency or non-vacuity instance already told
  apart costs no run. The summary counts them as pairs told apart by earlier instances.
- **Annotations**: a comment line `--@ four-loops/decision: <id>` right above a fact or an
  assertion cites a decision, which must exist; `--@ four-loops/aux` above a signature or a
  parameterless function exempts it from needing an English entry. Another name in the
  namespace `four-loops/` is an error; the short forms, without it, are read with a warning
  per file ([store.md](store.md)).

## Alloy's configuration

- The runner parses with `Version.experimental` true, so that every Alloy 6 syntax parses,
  and translates with it set to `symbolic_bounds`.
- Partial-instance inference stays on for static modules and is off for any module that
  declares `var`, and for the run that asks for an unsat core.
- The unsat core comes from the MiniSat prover, with the upstream fix of commit `3fa0476`
  compiled ahead of the jar.
- Optimised native solvers load from `FOUR_LOOPS_ALLOY_NATIVE` (see
  [environment.md](environment.md)). Their MiniSat searches as the jar's does for up to
  16 propagations per literal of the problem, then preprocesses by variable elimination and
  searches on: the same verdicts, but on such a problem an instance, and so a
  counterexample or a count of runs, may differ from the jar's MiniSat's.

## Exit statuses

`check` exits with the statuses that [commands.md](commands.md) gives. A specification that
does not parse, and Java that does not run, such as a `JAVA_HOME` that names no JDK, are
findings of the check, status 1: each prints a line `error: specification: <reason>`. A
folder named by `FOUR_LOOPS_ALLOY_NATIVE` that is not one stops the check with status 2, as a
missing jar does ([environment.md](environment.md)). An undecided result, status 3, is never
cached.

## Cache

Results are cached in `.concepts/.cache/` (or `FOUR_LOOPS_CACHE`), keyed by a digest of the
specification's files (the root module and every module in its folder, subfolders included,
wherever `root` puts them), the settings, the runner and the code of four-loops that phrases
its requests, the jar, the native solvers and the version of four-loops. A check of an
unchanged store reads the cache and starts no JVM; `check --fresh` runs Alloy again.
