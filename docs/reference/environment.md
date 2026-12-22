# Environment

four-loops reads these variables. `nix develop` in this repository sets the first three,
and `FOUR_LOOPS_ALLOY_NATIVE` once `make natives` has built the solvers for its sources.

| Variable | Needed by | Meaning |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, `freeze`, `diff`, `migrate`, `restore --accepted`, `adopt` and `write` of the specification or of an entry that translates it, and `decision accept` when it shows a change | The Alloy 6.2 jar, such as `.../share/alloy/alloy6.jar` of nixpkgs' `alloy6`. |
| `JAVA_HOME` | the same | A JDK 17 or later: four-loops compiles its runner with its `javac`. Without it, `java` and `javac` are taken from the `PATH`. |
| `LD_LIBRARY_PATH` | the native solvers, on some JDKs | Alloy's JNI solvers link `libstdc++`. nixpkgs' JDK 21 finds it by itself; others, such as Temurin on NixOS, need its folder here. |
| `FOUR_LOOPS_ALLOY_NATIVE` | faster solving | A folder holding `libminisat.so`, `libglucose.so` and `libminisatprover.so` built with optimisation, as `scripts/build-native-solvers.sh` builds them; its MiniSat also runs variable elimination, MiniSat's preprocessing, on a problem that a plain search does not decide within a budget. Each file that exists replaces the jar's own build, which is compiled without optimisation and never preprocesses. In four-loops' repository, `make natives` builds them into the folder of their sources in the user's cache, `~/.cache/four-loops/natives/<key>`, and `nix develop` sets this variable to it ([speed up Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_WORDNET` | `wordnet` | A wordnet in WN-LMF, plain or gzipped, such as Open English WordNet's release ([find words to avoid](../research/the-tool-at-0.1/how-to/find-words-to-avoid.md)). No other command reads it, the hook included. |
| `FOUR_LOOPS_CACHE` | every command that runs Alloy, the hook and `wordnet` | The folder of the compiled runner and of cached results, the hook's bearers among them, instead of `.concepts/.cache/`. |

The hook, `four-loops hook claude`, reads `FOUR_LOOPS_CACHE` alone, for the folder of its
cache of bearers: it finds the store from the edited file's path, or from the `cwd` of its
input for a shell command, and never starts a JVM.

Alloy's home and temporary files go to a folder that each runner creates under the cache and
removes when it ends; nothing is written to the user's home.
