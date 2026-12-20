# Checks

`four-loops check` runs the checks of this page on the store's specification, after the
store's own checks (integrity, records, translations; see [the concept store](store.md)). Each check
is derived from the specification's structure: none is written by hand. A failing check
prints `error: <check>: <subject>: <detail>`; the summary line `alloy:` gives the counts.

## Assemblies

Each store's specification is checked in an assembly of its own
([domain stores](store.md#domain-stores)):

- the root's: the root store's files, but its files of ties;
- a domain's: the files of each of its stores, the root's and those on its path, but files of
  ties; each file of ties that names one of those stores; and, for each such file, the files
  of each other domain that it ties, with that domain's stores. Ties are not taken
  transitively: a tie of a tied domain is not.

An entry is stamped and checked in its own store's assembly, so that a domain's fact that
names a root's signature leaves the root's entries in step. Every check and every command of
the specification runs in every assembly that holds it: a domain's facts may make a root's
signature vacuous or a root's field derivable, and a domain's signature that extends a root's,
such as `sig Rows extends Edge {}`, may refute a root's assertion, such as
`Edge = Copy + Derive`, that held with the root's files alone. A store with no file of its own,
but files of ties, has no assembly.

When there are several assemblies, each gets its summary line, `alloy: the root: ...` or
`alloy: src/engine: ...`, and each failure names the assemblies that found it, once:
`error: not vacuous: B: no instance has it non-empty, up to scope 5 (in the root, src/engine)`.
With the root's alone, nothing is named.

Alloy's errors that the stores explain are followed by why:

- a name that a root's file uses and a domain declares cannot be found in the root's
  assembly: a domain may use the root's concepts, never the reverse;
- a name of a sibling domain that a domain's file uses cannot be found without a file of ties;
  with one, `check` still reports the use, `error: domains:`, since a domain uses its own
  concepts and those of the stores above it, and a fact of ties names both;
- a name that two domains declare, which a file of ties assembles into one module, is
  declared twice: the error names the file of ties, and the remedy.

## Settings

In `.concepts/four-loops.toml`:

| Key | Default | Meaning |
|---|---|---|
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
- A **specification that declares `var`**, in any of its files or in a module of the library
  that they open, gets the consistency and assertion checks only; the others are reported as not applicable.
  Keep the kernel static, so that every check applies to it.
- **Instances are reused**: every satisfiable run evaluates every candidate of the
  distinctness check, so a pair that the consistency or non-vacuity instance already told
  apart costs no run. The summary counts them as pairs told apart by earlier instances.
- **Annotations**: a comment line `--@ four-loops/decision: <id>` right above a fact or an
  assertion cites a decision, which must exist; `--@ four-loops/aux` above a signature or a
  parameterless function exempts it from needing an entry; `--@ four-loops/domains: <folder>,
  ...` above a fact or an assertion makes its file a file of ties
  ([the concept store](store.md#files-of-ties)). Another name in the namespace `four-loops/` is an
  error; the short forms, without it, are read with a warning per file
  ([the concept store](store.md)).

## Alloy's configuration

- The runner parses with `Version.experimental` true, so that every Alloy 6 syntax parses,
  and translates with it set to `symbolic_bounds`.
- Partial-instance inference stays on for static modules and is off for any module that
  declares `var`, and for the run that asks for an unsat core.
- The unsat core comes from the MiniSat prover, with the upstream fix of commit `3fa0476`
  compiled ahead of the jar.
- Optimised native solvers load from `FOUR_LOOPS_ALLOY_NATIVE` (see
  [environment](environment.md)). Their MiniSat searches as the jar's does for up to
  16 propagations per literal of the problem, then preprocesses by variable elimination and
  searches on: the same verdicts, but on such a problem an instance, and so a
  counterexample or a count of runs, may differ from the jar's MiniSat's.

## Exit statuses

`check` exits with the statuses that [commands](commands.md) gives. A specification that
does not parse, and Java that does not run, such as a `JAVA_HOME` that names no JDK, are
findings of the check, status 1: each prints a line `error: specification: <reason>`. A
folder named by `FOUR_LOOPS_ALLOY_NATIVE` that is not one stops the check with status 2, as a
missing jar does ([environment](environment.md)). An undecided result, status 3, is never
cached.

## Cache

Results are cached in the root store's `.cache/` (or `FOUR_LOOPS_CACHE`), each assembly's
apart, keyed by a digest of its files (by path and text), the settings, the runner and the code
of four-loops that phrases its requests, the jar, the native solvers and the version of
four-loops. A check of an unchanged assembly reads
the cache and starts no JVM, while a changed one runs; `check --fresh` runs Alloy again.
