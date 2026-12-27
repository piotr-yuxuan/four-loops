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
  as soon as `init` has run; for the old files, never again. `init` adds its page to the project's `AGENTS.md` and takes
  nothing out: remove by hand what still tells an agent to use the former commands.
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
checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
```

`make natives` may be left out. It builds an optimised solver for Alloy, on Linux, in about a minute,
once for each machine. With it, a check of small claims, such as those of the example, takes [some tenths of a second
less](../explanation/alloy-measurements.md#small-claims-22-december-2026), and one of large claims is several times
faster ([speed up Alloy](speed-up-alloy.md)).

`make install` does two things:

1. It replaces the `four-loops` that is first on your `PATH`, if there is one. Otherwise cargo puts it
   in `~/.cargo/bin`, which must then be on your `PATH`.
2. It links Alloy, a JDK and the optimised solver in your data folder, `~/.local/share/four-loops/`,
   where `four-loops` finds them. The links to Alloy and to the JDK also keep Nix from collecting the two as
   garbage, and a link beside them, `needed`, does the same for the C library that `four-loops` was built with,
   without which it would not start. It then checks the claims of a new project, which `four-loops init` makes in a temporary folder, with
   nothing set in the environment, and fails if that does not pass.

Where the solver is not built, it says so, and Alloy runs with its own: run `make natives`, then
`make install` again.

Without Nix, you need Rust, a C compiler for tree-sitter, and the same `make install`. It then links
nothing and says so, and the next section is yours to do. With Nix, go on to [see that it
works](#see-that-it-works).

## Without Nix, tell it where Alloy is

`four-loops check` asks Alloy about the claims of a project, where it has some. Nothing else needs Java or Alloy. Set two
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

Then give it a project, as below: a new one comes with an example concept, whose claims the first `four-loops check`
runs. If a check says `undecided`, because the jar or a JDK is missing, run `make install` again or, without Nix, set the
variable that it names where you run the check.

## Next, give it a project

To learn it on an example first, follow a tutorial: [a new project in
Python](../tutorials/a-new-project-in-python.md) or [an existing project in
Rust](../tutorials/an-existing-project-in-rust.md).

For a project of your own, go to the folder that is, or will be, its root, and name its language, `rust` or `python`:

```console
$ cd ~/photos
$ four-loops init rust
```

The project may be new or have years of code: `init` replaces no file. It says what became of each one, then what is
left for you to do. [The template](../reference/template.md) lists the files, among them the settings that install
[the hook](../reference/hook.md) in Claude Code, by which only you change the meaning of a concept.

Then start Claude Code in that folder and ask for the skill `concept-design`, which leads you to [the project's own
concepts](find-a-projects-concepts.md).

After each update of your clone, run `make install` again, then [update what `init` gave](update-what-init-gave.md) each
project.
