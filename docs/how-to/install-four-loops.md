# Install four-loops

This guide builds `four-loops`, puts it on your `PATH`, and tells it where Java and Alloy are. It
supposes a clone of this repository.

four-loops is being rebuilt, and has no hook for the edits of a coding agent yet. **Where Claude Code
runs `four-loops hook claude`, as it does in this repository, keep the version 0.1 that you have**: put
in its place, today's build would fail at each edit, and the edit would be refused. Build today's beside
it, as below, and call it by its path.

## Build it

With [Nix](https://nixos.org), the repository's shell brings Rust, a JDK and Alloy:

```console
$ nix develop
$ cargo build --release --locked
```

The binary is `target/release/four-loops`. Without Nix, you need Rust and a C compiler, for
tree-sitter, and the same `cargo build`.

Where no hook calls `four-loops`, `make install` puts it on your `PATH`. It replaces the `four-loops`
that is first there, if there is one. Otherwise cargo puts it in `~/.cargo/bin`, which must then be on
your `PATH`.

## Tell it where Alloy is

`four-loops check` asks Alloy about each concept that has [claims](../reference/claims.md). A project
whose concepts have entries alone needs neither Java nor Alloy.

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

In this repository, whose own concepts are in `src/`:

```console
$ target/release/four-loops check
...
passed
```

In a project whose concepts have claims, `undecided:` in place of `passed`, with a note that names the
jar or Java, says that one of the two variables is not set where you run it.

## Make it faster, if you like

`make natives`, in the repository's shell, builds optimised solvers for Alloy, on Linux. It takes
several minutes, once for each machine, and makes a check several times faster
([speed up Alloy](speed-up-alloy.md)).

## Next

In your own project, write a [`four-loops.toml`](../reference/settings.md) that says where its
concepts are, then the [entry](../reference/entry.md) of a first one, and run `four-loops check`
there. After each update of your clone, build again.
