# Environment

four-loops reads these variables. `nix develop` in this repository sets the first three,
and `FOUR_LOOPS_ALLOY_NATIVE` once `make natives` has built the solvers for its sources. Outside it,
none is needed where `make install` has linked [Alloy beside the binary](#where-alloy-is-looked-for).

| Variable | Needed by | Meaning |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, for a concept that has [claims](claims.md) | The Alloy 6.2 jar, such as `.../share/alloy/alloy6.jar` of nixpkgs' `alloy6`. |
| `JAVA_HOME` | the same | A JDK 17 or later: four-loops compiles its runner with its `javac`. |
| `LD_LIBRARY_PATH` | the native solvers, on some JDKs | Alloy's JNI solvers link `libstdc++`. nixpkgs' JDK 21 finds it by itself; others, such as Temurin on NixOS, need its folder here. |
| `FOUR_LOOPS_ALLOY_NATIVE` | faster solving | A folder holding `libminisat.so`, `libglucose.so` and `libminisatprover.so` built with optimisation, as `scripts/build-native-solvers.sh` builds them; its MiniSat also runs variable elimination, MiniSat's preprocessing, on a problem that a plain search does not decide within a budget. Each file that exists replaces the jar's own build, which is compiled without optimisation and never preprocesses. In four-loops' repository, `make natives` builds them into the folder of their sources in the user's cache, `~/.cache/four-loops/natives/<key>`, and `nix develop` sets this variable to it ([speed up Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_CACHE` | `check`, for a concept that has claims | The folder of the compiled runner and of the verdicts on claims, which every project and worktree shares. Without it, `four-loops/` in `XDG_CACHE_HOME`, or else in `~/.cache/`. |
| `XDG_DATA_HOME` | `check`, for a concept that has claims | The user's data folder, which holds the links below. Without it, `~/.local/share/`. |

`XDG_DATA_HOME` and `XDG_CACHE_HOME` count only when they are absolute paths. A variable that is empty counts as one that is not set.

## Where Alloy is looked for

Each of the three is looked for by itself: first the variable, then the link that `make install` made
in `four-loops/` in the user's data folder.

| What | Variable | Link |
|---|---|---|
| the Alloy jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`, whose `share/alloy/alloy6.jar` is the jar |
| the JDK | `JAVA_HOME` | `jdk` |
| the optimised solvers | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`; with neither, the jar's own solvers run, more slowly |

`java` is never taken from the `PATH`: the solvers need a JDK that can load them. A variable that names
something that is not there is said, and its link is not tried in its place. The verdicts kept in the
cache are those of the jar and the solvers that the links lead to, so that a new `make install` never answers
with the verdicts of another Alloy.

Without an Alloy to ask, a concept's claims have no verdict, and `check` says `undecided`
([exit statuses](commands.md#exit-statuses)); a `FOUR_LOOPS_ALLOY_NATIVE` that names no folder counts as that. Entries are
checked all the same, and a project without claims needs none of this.

Alloy's home and temporary files go to a folder that each runner creates under the cache and
removes when it ends.
