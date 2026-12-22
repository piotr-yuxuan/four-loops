# Speed up Alloy

This guide makes an uncached `four-loops check` faster: optimised native solvers first, then
settings that keep the derived checks small, a longer deadline for heavy assertions, and smaller
scopes in the specification's own commands. A check of an unchanged store reads the cache and
needs none of this.

You need a project that `four-loops check` can run, with [Alloy and a JDK](install-four-loops.md)
linked by `make install` or named by variables. Building the solvers needs a clone of
four-loops, Linux, nix and network access.

## Measure where you stand

Run Alloy again, past the cache:

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

The line `claims:` gives the milliseconds that Alloy took and the solver that ran. `sat4j` there
means that the native solver did not load and Alloy fell back to SAT4J, its solver written in
Java: see the last step of the next section.
[The measurements](../explanation/alloy-measurements.md#the-example-store-26-november-2026)
give the times of the example store of static-sql-lineage with each solver.

## Build the optimised native solvers

The jar's MiniSat, Glucose and MiniSat prover are compiled without optimisation, and the jar's
MiniSat never runs its preprocessing. The build gives you all three optimised, and a MiniSat
that turns to variable elimination, its preprocessing, on the problems that a plain search does
not decide quickly, such as the assertions of a temporal specification at a long trace.

1. In a clone of four-loops, build optimised copies:

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   They go to the folder of their sources in your cache, which every clone and worktree of
   four-loops with the same sources shares, and which `scripts/build-native-solvers.sh --where`
   names. A second run prints `up to date` and builds nothing; a change to MiniSat's wrapper, its
   check or the script builds into a folder of its own. To build them anywhere else, such as on a
   CI runner, name the folder: `scripts/build-native-solvers.sh <folder>`. Alloy run outside
   four-loops, such as `alloy6 exec`, loads them when its JVM is given
   `-Dalloy.native.lib.minisat=<folder>/libminisat.so`, and likewise `glucose` and
   `minisatprover`; a file that does not exist falls back to the jar's copy without an error.

2. In the same clone, link them beside the installed `four-loops`, which then finds them in any
   folder of your machine, with no variable set:

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 5 of 5 checks passed in 165 ms, minisat with optimised natives, ...
   ```

   In the clone itself, enter `nix develop` again: it sets `FOUR_LOOPS_ALLOY_NATIVE` to the folder of
   the solvers, and says in one line when those of its sources are missing. If you built the
   solvers into a folder of your choice, set that variable to it yourself.

3. Check that they load: run `four-loops check --fresh` again. The line `claims:` reads `minisat
   with optimised natives`, not `sat4j` nor `the jar's natives`, and its time drops. The solvers
   link the glibc and `libstdc++` of the nixpkgs that four-loops pins: on another JDK, such as
   Temurin on NixOS, give `LD_LIBRARY_PATH` the folder of that `libstdc++`
   ([environment](../reference/environment.md)).

The solvers are part of the cache's key, so the first check after a change of solvers runs Alloy.

## Keep symbolic bounds off

Leave `symbolic_bounds` under `[alloy]` at its default, `false`. Alloy 6.2 adds Pardinus's
symbolic bounds to every field and signature, which makes it quadratic in the number of
relations; `true` restores that behaviour, for comparison only. Leave `shortcuts` under `[spec]`
at `true` too: `false` runs every item alone, with the same verdicts, more slowly.

## Choose scope and confirm_scope

Both are set in `.concepts/four-loops.toml`:

```toml
[spec]
scope = 3
confirm_scope = 5
```

- `scope` is the number of atoms per signature in every derived check, and their main cost. Keep
  the default, 3, unless a concept needs more atoms to show what it is.
- `confirm_scope` costs time only when a verdict would fail: an inconsistent, vacuous, identical
  or derivable verdict at `scope` runs again at `confirm_scope`, and fails only if it still holds
  there. Lowering it, down to `scope`, saves that time at the risk of a failure that a larger
  scope would refute.

The settings are a file of the store: edit it on an open store, then run
`four-loops adopt .concepts/four-loops.toml`. A change of settings misses the cache.

## Raise the deadline for heavy assertions

Every command that Alloy runs has `timeout` seconds, 60 by default. Past it the command is
undecided: `check` exits with status 3 and caches nothing. The specification's own assertions,
which must exhaust their scope to pass, are the likeliest to run out on a slow or loaded machine,
such as a shared CI runner:

```toml
[alloy]
timeout = 180
```

## Lower a specification's own scopes

`[spec] scope` does not apply to the specification's own commands: each runs at the scope it
states, as `check RefusalSpreads for 5` does. Give each command the smallest scope that still
tests what it states, and a larger one only to the signatures that need it:

```alloy
check LentOnce for 3 but 5 Loan
```

A command is part of the specification, so changing its scope cites a ruling
([Change the specification](../research/the-tool-at-0.1/how-to/change-the-specification.md)).

See [checks](../research/the-tool-at-0.1/reference/checks.md) for every setting, and
[running Alloy fast](../explanation/running-alloy-fast.md) for why Alloy 6.2 is slow out of the
box and what four-loops does about it.
