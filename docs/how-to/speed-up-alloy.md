# Speed up Alloy

At the end of this guide `four-loops check` takes less time where it asks Alloy to try your claims. You need it when the check is
slow after a claim has changed, or when it says `undecided: a command passed its deadline`. A check of claims that have not changed
reads the cache and needs none of this.

You need a project that `four-loops check` can run, with [Alloy and a JDK](install-four-loops.md#give-it-alloy-if-you-will-state-claims)
in place. Building the solver needs a clone of
four-loops, Linux, nix and network access.

## Measure where you stand

Run Alloy again, past the cache:

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

With `--fresh` the line `claims:` gives the solver that ran beside the milliseconds that Alloy took. Begin with the solver, then go on
to what is slow in your own claims:

```mermaid
flowchart TD
  S{"Which solver ran?"}
  S -->|"minisat with the jar's natives"| B["Build the optimised one"]
  S -->|"sat4j"| L["The native one did not load: help it find its libraries"]
  S -->|"minisat with optimised natives"| W{"What takes the time?"}
  W -->|"a command that the claims hold"| O["Lower its own scope"]
  W -->|"a derived check that is tried twice"| C["Lower confirm_scope"]
  W -->|"a command that passes its deadline"| T["Raise the deadline"]
```

[Why Alloy is slow or fast](../why/why-alloy-is-slow-or-fast.md) gives the times of one project's claims with each solver.

## Build the optimised native solver

The jar's MiniSat is compiled without optimisation. The build gives you the same one, optimised.

1. In a clone of four-loops, build it once:

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   A second run prints `up to date` and builds nothing.

2. In the same clone, link it beside the installed `four-loops`, which then finds it in any
   folder of your machine, with no variable set:

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   In the clone itself, enter `nix develop` again: it sets `FOUR_LOOPS_ALLOY_NATIVE` to the folder of
   the solver, and says in one line when that of its sources is missing.

3. Check that it loads: run `four-loops check --fresh` again. The line `claims:` reads `minisat
   with optimised natives`, and its time drops.

The solver is part of the cache's key, so the first check after a change of solver runs Alloy.

<details><summary>The line still says <code>sat4j</code></summary>

The native solver did not load, and Alloy fell back to SAT4J, its solver written in Java. The solver
links the glibc and `libstdc++` of the nixpkgs that four-loops pins: on another JDK, such as
Temurin on NixOS, give `LD_LIBRARY_PATH` the folder of that `libstdc++`
([environment](../reference/environment.md)). `solver = "sat4j"` in [the settings](../reference/settings.md) asks for SAT4J itself:
take it out.

</details>

<details><summary>Build it into another folder, or use it outside four-loops</summary>

`make natives` builds into the folder of its sources in your cache, which every clone and worktree of
four-loops with the same sources shares, and which `scripts/build-native-solvers.sh --where`
names. A change to the script builds into a folder of its own.

To build it anywhere else, such as on a CI runner, name the
folder: `scripts/build-native-solvers.sh <folder>`, then set `FOUR_LOOPS_ALLOY_NATIVE` to it yourself.

Alloy run outside four-loops, such as `alloy6 exec`, loads it when its JVM is given
`-Dalloy.native.lib.minisat=<folder>/libminisat.so`; a file that does not exist falls back to the
jar's copy without an error.

</details>

## Choose scope and confirm_scope

Set both in the table `[claims]` of the project's [`four-loops.toml`](../reference/settings.md):

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **`scope` is the main cost of every derived check**: the number of atoms per signature. Keep
  the default, 3, unless a concept's claims need more atoms to show what they say.
- **`confirm_scope` costs time only when a derived check would fail**: one that fails at `scope` runs
  again at `confirm_scope`, and fails only if it still does there. Lowering it, down to `scope`,
  saves that time at the risk of a failure that a larger scope would refute.

A change of settings misses the cache: the next check runs Alloy.

## Raise the deadline for heavy claims

Give each command more than its 60 seconds:

```toml
[claims]
timeout = 180
```

Past `timeout` a command is undecided: `check` exits with status 3, unless it found an error too, and does not keep the verdicts
on that file. The claims' own `check` commands, which must exhaust their scope to pass, are the
likeliest to run out on a slow or loaded machine, such as a shared CI runner.

## Lower a claim's own scope

Give each command the smallest scope that still tests what it states, and a larger one only to the signatures that need it.
`scope` in the settings does not apply to the commands that the claims hold: each runs at the scope it states, as
`check Placed for 4` does.

```alloy
check Placed for 3 but 5 Book
```

A smaller scope tries fewer cases, so that a claim kept at 3 says less than one kept at 4.

## See also

- [The claims of a concept](../reference/claims.md): what each check asks.
- [Why Alloy is slow or fast](../why/why-alloy-is-slow-or-fast.md): why Alloy 6.2 is slow out of the
  box, and what four-loops does about it.
