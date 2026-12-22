# Speed up Alloy

This guide makes `four-loops check` faster when it asks Alloy: optimised native solvers first, then
the scopes of the checks that four-loops derives, a longer deadline for heavy claims, and smaller
scopes in the claims' own commands. A check of claims that have not changed reads the cache and needs
none of this.

You need a project that `four-loops check` can run, with [Alloy and a JDK](install-four-loops.md)
linked by `make install` or named by variables. Building the solvers needs a clone of
four-loops, Linux, nix and network access.

## Measure where you stand

Run Alloy again, past the cache:

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ..., ran
...
```

The line `claims:` gives the milliseconds that Alloy took and the solver that ran. `sat4j` there
means that the native solver did not load and Alloy fell back to SAT4J, its solver written in
Java: see the last step of the next section.
[The measurements](../explanation/alloy-measurements.md#the-example-store-26-november-2026)
give the times of one real project's claims with each solver.

## Build the optimised native solvers

The jar's MiniSat and Glucose are compiled without optimisation, and the jar's MiniSat never runs
its preprocessing. The build gives you both optimised, and a MiniSat that turns to variable
elimination, its preprocessing, on the problems that a plain search does not decide quickly. It
makes the jar's MiniSat prover too, which four-loops never runs.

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
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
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

## Choose scope and confirm_scope

Both are in the table `[claims]` of the project's [`four-loops.toml`](../reference/settings.md):

```toml
[claims]
scope = 3
confirm_scope = 5
```

- `scope` is the number of atoms per signature in every derived check, and their main cost. Keep
  the default, 3, unless a concept's claims need more atoms to show what they say.
- `confirm_scope` costs time only when a derived check would fail: one that fails at `scope` runs
  again at `confirm_scope`, and fails only if it still does there. Lowering it, down to `scope`,
  saves that time at the risk of a failure that a larger scope would refute.

A change of settings misses the cache: the next check runs Alloy.

## Raise the deadline for heavy claims

Every command that Alloy runs has `timeout` seconds, 60 by default. Past it the command is
undecided: `check` exits with status 3, unless it found an error too, and does not keep the verdicts
on that file. The claims' own `check` commands, which must exhaust their scope to pass, are the
likeliest to run out on a slow or loaded machine, such as a shared CI runner:

```toml
[claims]
timeout = 180
```

## Lower a claim's own scope

`scope` does not apply to the commands that the claims hold: each runs at the scope it states, as
`check Placed for 4` does. Give each command the smallest scope that still tests what it states, and
a larger one only to the signatures that need it:

```alloy
check Placed for 3 but 5 Book
```

A smaller scope tries fewer cases, so that a claim kept at 3 says less than one kept at 4.

See [the claims of a concept](../reference/claims.md) for what each check asks, and
[running Alloy fast](../explanation/running-alloy-fast.md) for why Alloy 6.2 is slow out of the
box and what four-loops does about it.
