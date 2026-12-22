# Environment

four-loops reads these variables. `nix develop` in this repository sets the first three,
and `FOUR_LOOPS_ALLOY_NATIVE` once `make natives` has built the solvers for its sources.

| Variable | Needed by | Meaning |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, for a concept that has [claims](claims.md) | The Alloy 6.2 jar, such as `.../share/alloy/alloy6.jar` of nixpkgs' `alloy6`. |
| `JAVA_HOME` | the same | A JDK 17 or later: four-loops compiles its runner with its `javac`. Without it, `java` and `javac` are taken from the `PATH`. |
| `LD_LIBRARY_PATH` | the native solvers, on some JDKs | Alloy's JNI solvers link `libstdc++`. nixpkgs' JDK 21 finds it by itself; others, such as Temurin on NixOS, need its folder here. |
| `FOUR_LOOPS_ALLOY_NATIVE` | faster solving | A folder holding `libminisat.so`, `libglucose.so` and `libminisatprover.so` built with optimisation, as `scripts/build-native-solvers.sh` builds them; its MiniSat also runs variable elimination, MiniSat's preprocessing, on a problem that a plain search does not decide within a budget. Each file that exists replaces the jar's own build, which is compiled without optimisation and never preprocesses. In four-loops' repository, `make natives` builds them into the folder of their sources in the user's cache, `~/.cache/four-loops/natives/<key>`, and `nix develop` sets this variable to it ([speed up Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_CACHE` | `check`, for a concept that has claims | The folder of the compiled runner and of the verdicts on claims, which every project and worktree shares. Without it, `four-loops/` in `XDG_CACHE_HOME`, or else in `~/.cache/`. |

Without an Alloy to ask, a concept's claims have no verdict, and `check` says `undecided`
([exit statuses](commands.md#exit-statuses)); a `FOUR_LOOPS_ALLOY_NATIVE` that names no folder counts as that. Entries are
checked all the same, and a project without claims needs none of these variables.

Alloy's home and temporary files go to a folder that each runner creates under the cache and
removes when it ends.
