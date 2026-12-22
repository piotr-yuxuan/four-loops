# Install four-loops

This guide puts `four-loops` on your `PATH`, with the Java and the Alloy that it needs to check
claims in any folder of your machine. It supposes a clone of this repository.

## If you have the former version

Ask the `four-loops` that you have, if there is one:

```console
$ four-loops --version
four-loops 0.1.0
```

If it says 0.1.0, know what you are about to replace. Version 0.2 reads nothing of what 0.1 kept in a project. In each
project that 0.1 set up, from the moment when 0.2 is installed:

- **nothing guards the old concepts any more, and nothing says so**: the hook of 0.2 lets an agent change their files,
  without a word;
- `four-loops check` ends with `error: no four-loops.toml`, and most of the commands that the project's instructions
  name are gone.

So keep a copy of the old one first:

```console
$ cp "$(command -v four-loops)" "$(command -v four-loops)-0.1.0"
```

Install the new one as below. Then, for each of these projects, either bring it over or go back:

- **To bring it over**, run `four-loops init rust` or `four-loops init python` there, and [find its
  concepts](find-a-projects-concepts.md) again, with the old ones to begin from. The guard holds for each entry, `CONCEPT.md`,
  as soon as `init` has run; for the old files, never again.
- **To go on with 0.1 until you have the time**, put the copy back, for every project at once. `make install` brings 0.2
  again on the day when you want it:

  ```console
  $ cp "$(command -v four-loops)-0.1.0" "$(command -v four-loops)"
  ```

## Build and install it

With [Nix](https://nixos.org), the repository's shell brings Rust, a JDK and Alloy:

```console
$ nix develop
$ make natives
$ make install
...
linked: /home/me/.local/share/four-loops
checked without a development shell: claims: 5 of 5 checks passed in 165 ms, minisat with optimised natives, ...
```

`make natives` may be left out. It builds optimised solvers for Alloy, on Linux, in several minutes,
once for each machine; with them, a check of a few claims is several times faster ([speed up
Alloy](speed-up-alloy.md)).

`make install` does two things:

1. It replaces the `four-loops` that is first on your `PATH`, if there is one. Otherwise cargo puts it
   in `~/.cargo/bin`, which must then be on your `PATH`.
2. It links Alloy, a JDK and the optimised solvers in your data folder, `~/.local/share/four-loops/`,
   where `four-loops` finds them. The links to Alloy and to the JDK also keep Nix from collecting the two as
   garbage. It then checks the claim of a small project, kept in the folder `check/` beside them, with
   nothing set in the environment, and fails if that does not pass.

Where the solvers are not built, it says so, and Alloy runs with its own: run `make natives`, then
`make install` again.

Without Nix, you need Rust, a C compiler for tree-sitter, and the same `make install`. It then links
nothing and says so, and the next section is yours to do. With Nix, go on to [see that it
works](#see-that-it-works).

## Without Nix, tell it where Alloy is

`four-loops check` asks Alloy about the concepts that have claims. Nothing else needs Java or Alloy. Set two
variables, in your shell's configuration or in your project's own development shell:

```bash
export FOUR_LOOPS_ALLOY_JAR=/path/to/alloy6.jar
export JAVA_HOME=/path/to/a/jdk
```

The jar is that of Alloy 6.2, from [its
releases](https://github.com/AlloyTools/org.alloytools.alloy/releases) or from nixpkgs' `alloy6`.
The JDK is version 17 or later, and must have `javac`. A variable comes before the link that `make
install` made, so with Nix these two serve to try another Alloy or another JDK.
[Environment](../reference/environment.md) lists every variable.

## See that it works

```console
$ four-loops --version
four-loops 0.2.0
```

Then follow a tutorial, whose checks run Alloy: [a new project in Python](../tutorials/a-new-project-in-python.md) or [an
existing project in Rust](../tutorials/an-existing-project-in-rust.md). If a check says `undecided`, because the jar or
a JDK is missing, run `make install` again or, without Nix, set the variable that it names where you run the check.

## Next

In your own project, run `four-loops init rust` or `four-loops init python`: it gives [all that four-loops
needs](../reference/template.md) there, [the hook](../reference/hook.md) of Claude Code included, and replaces nothing. Then
[find the project's concepts](find-a-projects-concepts.md).

After each update of your clone, run `make install` again, then [update what `init` gave](update-what-init-gave.md) each
project.
