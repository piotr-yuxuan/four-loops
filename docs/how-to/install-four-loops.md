# Install four-loops

This guide puts `four-loops` on your `PATH`, and tells it where Java and Alloy are. It supposes a
clone of this repository.

## Build and install it

With [Nix](https://nixos.org), the repository's shell brings Rust, a JDK and Alloy:

```console
$ nix develop
$ make install
```

`make install` replaces the `four-loops` that is first on your `PATH`, if there is one. Otherwise
cargo puts it in `~/.cargo/bin`, which must then be on your `PATH`.

Without Nix, you need Rust, a C compiler for tree-sitter, and the same `make install`.

## Tell it where Alloy is

The commands that ask Alloy something need this: `check`, `freeze`, `diff`, and those that change or
accept the specification. The hook, the sweep and the page of concepts need neither Java nor Alloy.

Inside `nix develop` there is nothing to do. Elsewhere, set two variables, in your shell's
configuration or in your project's own development shell:

```bash
export FOUR_LOOPS_ALLOY_JAR=/path/to/alloy6.jar
export JAVA_HOME=/path/to/a/jdk
```

The jar is that of Alloy 6.2, from [its
releases](https://github.com/AlloyTools/org.alloytools.alloy/releases) or from nixpkgs' `alloy6`.
The JDK is version 17 or later, and must have `javac`. [Environment](../reference/environment.md)
lists every variable.

## See that it works

```console
$ four-loops --version
```

Then follow [the tutorial](../research/the-tool-at-0.1/tutorials/getting-started.md), whose first checks run Alloy. If a
check says that the jar or Java is missing, one of the two variables is not set where you run it.

## Make it faster, if you like

`make natives`, in the repository's shell, builds optimised solvers for Alloy, on Linux. It takes
several minutes, once for each machine. On a small store it makes a check several times faster
([speed up Alloy](speed-up-alloy.md)).

## Next

[Adopt four-loops in an existing project](../research/the-tool-at-0.1/how-to/adopt-in-an-existing-project.md), then [install the hook
in Claude Code](../research/the-tool-at-0.1/how-to/install-the-hook.md). After each update of your clone, run `make install` again.
