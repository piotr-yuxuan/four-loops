# Run four-loops in CI

This guide runs `four-loops check` and `four-loops sweep` on every change in continuous
integration, with Alloy's results cached between runs, and the same two commands before each
commit. It ends with what turns these checks into a guarantee.

You need a project with a committed store, and a runner with `four-loops` on its `PATH`
([install it](install-four-loops.md)).

## Provide Java and the Alloy jar

`check` runs Alloy on the JVM; `sweep` needs neither. On the runner, provide:

- a JDK 17 or later, as `JAVA_HOME` or as `java` and `javac` on the `PATH`: four-loops compiles
  its runner with `javac` on first use;
- the Alloy 6.2 jar, named by `FOUR_LOOPS_ALLOY_JAR`, at the same path from one run to the next.
  It is the jar of Alloy's release 6.2.0, which nixpkgs' `alloy6` packages too:

```console
$ curl -fsSL -o "$HOME/alloy6.jar" https://github.com/AlloyTools/org.alloytools.alloy/releases/download/v6.2.0/org.alloytools.alloy.dist.jar
$ echo "6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d  $HOME/alloy6.jar" | sha256sum -c
.../alloy6.jar: OK
$ export FOUR_LOOPS_ALLOY_JAR="$HOME/alloy6.jar"
```

## Add the optimised solvers, if you wish

They are optional: without them the verdicts are the same, only slower. Build them as
[Speed up Alloy](speed-up-alloy.md) shows, keep their folder in the CI's cache, and name it by
`FOUR_LOOPS_ALLOY_NATIVE`. If the line `alloy:` of `check` names `sat4j`, the native solver did
not load and Alloy fell back to SAT4J, its solver written in Java: give `LD_LIBRARY_PATH` the
folder of a `libstdc++` that suits the solvers ([environment](../reference/environment.md)).

## Cache the results

Point `FOUR_LOOPS_CACHE` at a folder outside the checkout:

```console
$ export FOUR_LOOPS_CACHE="$HOME/.cache/four-loops"
```

Have the CI save that folder after each run and restore the most recent copy before the next,
for instance keyed on the commit with a fallback to the latest key. The folder holds the compiled
runner and the results of earlier checks, each filed under a key made of the specification's
files, the settings, the runner, the jar, the native solvers and the version of four-loops. Any
restored copy is therefore safe: a result whose key is missing runs Alloy again, and a check of
an unchanged store reads the cache and starts no JVM. An undecided result is never cached.

## Run the check and the sweep

A step for any CI:

```sh
#!/bin/sh
set -eu
export FOUR_LOOPS_ALLOY_JAR="$HOME/alloy6.jar"
export FOUR_LOOPS_CACHE="$HOME/.cache/four-loops"
four-loops check
four-loops sweep
```

`sweep` fails on the rules about names that the project has raised, `[rules] refuse`, and prints the
others as advice ([its settings](../reference/store.md#four-loopstoml)).

The step fails with the first non-zero status:

| Status | Meaning | What to do |
|---|---|---|
| 0 | the store passes; a warning, such as a record awaiting the owner's acknowledgement, does not fail it | nothing |
| 1 | a problem found, which the lines `error:` name | fix it, or record it as a difference ([Record a difference](record-a-difference.md)); but a line `error: specification:` about Java, such as `cannot run .../javac`, is the runner's: give it a JDK 17 or later |
| 2 | the command could not run, for the reason it prints: no store, no lock, `FOUR_LOOPS_ALLOY_JAR` naming no jar, or `FOUR_LOOPS_ALLOY_NATIVE` naming no folder | fix the runner, or check out the whole store |
| 3 | `check` only: undecided, a command of Alloy passed its deadline | mend what any line `error:` names, since 3 hides a 1; then raise `[alloy] timeout` or lower a scope ([Speed up Alloy](speed-up-alloy.md)) |
| 4 | `check` only: awaiting the owner, who has not accepted the specification as it is | have them run `four-loops decision accept` and commit its record ([Have a meaning accepted](have-a-meaning-accepted.md)) |

Undecided is neither a pass nor a defect: keep it failing the job, and read it as a runner too
slow for the deadline rather than as a defect of the concepts. Keep a store that awaits the owner
failing the job too: work goes on along the branch, and the merge waits for their answer.

## Run the same before each commit

Save this as `.git/hooks/pre-commit`:

```sh
#!/bin/sh
# Status 4 awaits the owner: the draft is committed, and they accept it later.
four-loops check || [ $? -eq 4 ] || exit 1
four-loops sweep
```

```console
$ chmod +x .git/hooks/pre-commit
```

- It checks the work tree as it is, changes not staged included.
- With the cache warm, the check of an unchanged specification takes milliseconds; a changed
  specification runs Alloy.
- Git does not share `.git/hooks/`. To share the hook, commit it in a folder such as
  `.githooks/`, and run `git config core.hooksPath .githooks` in each clone.

## Where the guarantee lies

The edit hook, the pre-commit hook and the store's integrity check run on someone's machine:
they give evidence of tampering, not prevention. An agent with a shell can do whatever you can,
and `git commit --no-verify` skips the pre-commit hook. The guarantee lies in the two shared
layers that nobody can skip:

- **CI**: make the job required, so that no change merges while `check` or `sweep` fails;
- **approval at merge**: have the owner approve every change to `.concepts/`, for instance as
  its code owner, with a line `/.concepts/ @your-handle` in GitHub's `CODEOWNERS` and branch
  protection that requires code owners' review, and commits signed by allowed signers if you
  want them. The owner reads the change by meaning
  ([Review a plan with the kernel diff](review-with-the-diff.md)).

See [integrity](../explanation/integrity.md) for why the guarantee comes at merge,
[environment](../reference/environment.md) for every variable, and
[commands](../reference/commands.md) for the exit statuses.
