# The claims of a concept

A claim states a sentence of an entry in Alloy, so that a solver can try to break it. The claims of
a concept are the file `CONCEPT.als` of its folder, beside its [entry](entry.md); a concept may have
none. [`four-loops check`](commands.md#check) checks them.

```alloy
sig Shelf { holds: set Book }
sig Book {}
fact OnePlace { all b: Book | lone holds.b }

-- "A book stands on one shelf at most."
assert Placed { all disj s, t: Shelf | no s.holds & t.holds }
check Placed for 4
```

## The file

- The file is written for Alloy 6.2, one module per concept. It opens no other file of the project:
  Alloy reads it alone, so that only the modules of Alloy's own library, such as `util/ordering`,
  can be opened.
- A line ends at `\n` or `\r\n`. A carriage return alone is an error, for which Alloy is not needed: it ends a line,
  and so a comment, for Alloy, but not for whoever reads the file.
- Each `run` and each `check` of the file is a claim. A `run` expects an instance, a `check` no
  counterexample; `expect 0` and `expect 1` say otherwise.
- Where a `CONCEPT.proposed.als` waits for the owner's [acceptance](acceptance.md), its claims are the ones checked.

## The checks

Beside the file's own claims, four-loops derives four checks from its declarations. Nobody writes
them.

| Check | Subject | Passes when | Runs |
|---|---|---|---|
| consistent | the claims as a whole | an instance satisfies every fact | one; when none fits the scope, one more at `confirm_scope`, which names the facts that conflict when there is no instance there either |
| not vacuous | each signature that may be empty, each field, each function without parameters | some instance has it non-empty | one for all; one per subject only when that one finds nothing |
| distinct | each pair of fields, functions without parameters or subset signatures of the same type | some instance gives them different values | none for a pair that an earlier instance told apart; then one per round, until no instance separates any pair that is left |
| independent | each field, and the extent of each subset signature | it can change while every other stays | one per subject |
| asserted | each `run` and each `check` of the file | it finds what it expects | one each, at its own scope |

- The derived checks run at the scope that [the settings](settings.md) give, 3 by default. One that
  fails there is tried again at `confirm_scope`, 5 by default, and fails only if it still does,
  since a small scope may lack the atoms that would let it pass.
- A **consistency check that fails stops the rest**: with no instance at all, every other verdict
  would be empty.
- A failure of *distinct* means that one idea is declared twice: keep one of the two declarations.
- A pass of *independent* means **not shown derivable**: a subject that a fact fixes only beyond the
  scopes may still pass. A failure means that the other declarations fix the subject: it belongs in
  a function, or needs a fact of its own.
- Claims that declare `var` get *consistent* and *asserted* only. Keep the claims static, so that
  every check applies.

## How a finding is written

A check that fails is an error, and one without a verdict a note. The file above passes; without its
fact, its claim breaks:

```console
error: claim: src/shelf/CONCEPT.als: asserted: Placed: a counterexample exists: Shelf={Shelf$0, Shelf$1} ...
```

After the path come the check, its subject and what was found. Claims that Alloy refuses, because
they do not parse or because a command asks for what Alloy cannot run, are one error, which holds
the line and the column that Alloy gives; no check of that file then has a verdict:

```console
error: claim: src/shelf/CONCEPT.als:1:24: The name "Bok" cannot be found.
```

A carriage return alone is one too, at the line and the column where a reader finds it:

```console
error: claim: src/shelf/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
```

A command without a verdict reads so:

```console
note: claim: src/shelf/CONCEPT.als: asserted: Placed: undecided: a command passed its deadline of 60 s
```

## No verdict

Some claims are neither kept nor broken: the check then says `undecided`, and [its exit
status](commands.md#exit-statuses) is 3 when it finds no error.

- A command passed its deadline, `timeout` in [the settings](settings.md). The other commands still
  run; after the fourth that passes it, four-loops gives up on the file, and says so in place of its
  verdicts.
- There is no Alloy to ask: no jar, no Java, or a folder of solvers that is none
  ([environment](environment.md)).

## The solver

- Alloy runs in one JVM for each file that must be checked. The line `claims:` of the check names
  the solver that ran, and whether its native library was optimised ([speed up
  Alloy](../how-to/speed-up-alloy.md)). When the solver of the settings does not load, SAT4J,
  slower, runs in its place, and a note says so.
- Pardinus's symbolic bounds, which Alloy 6.2 adds to every field and which make it quadratic in the
  number of relations, are off. Partial-instance inference is off for claims that declare `var`.
- The optimised MiniSat of `make natives` preprocesses a problem that a plain search does not decide
  soon. The verdicts are the same, but a counterexample may differ.

## The cache

The verdicts on a file are kept in [the user's cache](environment.md), under a digest of all that
decides them: the text of the claims and their path from the project's root, the settings, the code
of the checks, the jar and the solvers. A check in which nothing of this changed starts no JVM, in
any worktree or clone. `four-loops check --fresh` asks Alloy again. The verdicts on a file of which
a command passed its deadline are never kept.
