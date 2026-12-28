# Environment

four-loops reads these variables. `nix develop` in this repository sets the first two,
and `FOUR_LOOPS_ALLOY_NATIVE` once `make natives` has built the solver for its sources. Outside it,
none is needed where Alloy lies [beside the binary](#where-alloy-is-looked-for), put there by the install guide or linked by `make install`.

| Variable | Needed by | Meaning |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, `accept` and `question ask --claim`, where there are [claims](claims.md) | The Alloy 6.2 jar, such as `.../share/alloy/alloy6.jar` of nixpkgs' `alloy6`. |
| `JAVA_HOME` | the same three | A JDK 17 or later: four-loops compiles its runner with its `javac`. |
| `LD_LIBRARY_PATH` | the native solvers, on some JDKs | Alloy's JNI solvers link `libstdc++`. nixpkgs' JDK 21 finds it by itself; others, such as Temurin on NixOS, need its folder here. |
| `FOUR_LOOPS_ALLOY_NATIVE` | faster solving | A folder holding `libminisat.so` built with optimisation, as `scripts/build-native-solvers.sh` builds it. Where it exists, it replaces the jar's own build, which is compiled without optimisation. In four-loops' repository, `make natives` builds it into the folder of its sources in the user's cache, `~/.cache/four-loops/natives/<key>`, and `nix develop` sets this variable to it ([speed up Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_CACHE` | the same three | The folder of the compiled runner and of the verdicts on claims, which every project and worktree shares. Without it, `four-loops/` in `XDG_CACHE_HOME`, or else in `~/.cache/`. |
| `XDG_DATA_HOME` | the same three | The user's data folder, which holds the links below. What it does not hold is looked for in `~/.local/share/`. |
| `CLAUDE_CODE_SESSION_ID` | every command but `hook` that adds a line to [the journal](journal.md#a-line); `hook` is told the session by Claude Code, and reads this where it is not | The session of Claude Code that the line names. Claude Code sets it in its shell. |

`XDG_DATA_HOME` and `XDG_CACHE_HOME` count only when they are absolute paths. A variable that is empty counts as one that is not set.

## Where Alloy is looked for

Each of the three is looked for by itself, in this order:

1. what its variable names;
2. the file or the link that the [install guide](../how-to/install-four-loops.md) or `make install` put in `four-loops/`, in the folder that `XDG_DATA_HOME` names;
3. where that folder holds no such link, or one that leads nowhere, the link in `~/.local/share/four-loops/`. So Alloy is found in a
   project whose own shell sets `XDG_DATA_HOME` to a folder of the project, while `make install` made its links at home.

| What | Variable | Link |
|---|---|---|
| the Alloy jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`, whose `share/alloy/alloy6.jar` is the jar |
| the JDK | `JAVA_HOME` | `jdk` |
| the optimised solver | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`; with neither, the jar's own runs, more slowly |

`java` is never taken from the `PATH`: the solvers need a JDK that can load them. A variable that names
something that is not there is said, and its link is not tried in its place. The verdicts kept in the
cache are those of the jar and the solver that the links lead to, so that a new `make install` never answers
with the verdicts of another Alloy.

Without an Alloy to ask, claims have no verdict, and `check` says `undecided`
([exit statuses](commands.md#exit-statuses)); a `FOUR_LOOPS_ALLOY_NATIVE` that names no folder counts as that, and so do a
jar that is not Alloy 6.2's and a JDK older than 17. The reason is said once, whatever the number of concepts. It names
the variable and each folder that was looked in or, when the runner does not compile, both the JDK and the jar, with the
first error of `javac`:

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

Entries are checked all the same, and a project without claims needs none of this.

Where the native solver does not load, for want of `LD_LIBRARY_PATH` for instance, SAT4J runs in its place and a
note says so. Its verdicts are not kept, so that the solver runs as soon as it can load: until then, each check of
claims asks Alloy again. `solver = "sat4j"` in [the settings](settings.md) asks for SAT4J itself, whose verdicts are
kept, and there is no note.

Alloy's home and temporary files, and the report of a Java that crashes, go to a folder `runner-...` that each
check creates under the cache and removes when it ends. A check that is killed leaves it there: it may be deleted.
