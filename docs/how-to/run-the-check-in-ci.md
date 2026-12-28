# Run the check in CI and before each commit

At the end of this guide `four-loops check` is a part of your project's own checks: on your machine before each
commit, and in continuous integration (CI), where four-loops may not be installed. You need it once agents or people commit to a
project that has entries, so that an import across a wall, or a page out of step, stops there.

What CI can judge depends on what you install there:

```mermaid
flowchart TD
  F{"Is four-loops installed in CI?"} -->|"yes"| J{"Java and Alloy too?"}
  J -->|"yes"| A["It judges entries, walls and claims"]
  J -->|"no"| U["It judges entries and walls. Where there are claims and no error, they are undecided: status 3"]
  F -->|"no"| L{"Which language?"}
  L -->|"Python"| I["import-linter judges the walls"]
  L -->|"Rust or Clojure"| N["CI judges none of it, and your machine does"]
```

## Add it to the project's own check

Add one line to the command that checks everything in your project. `four-loops init` gives a new project a `Makefile` that has it
already, and prints it for a project that has code. With `make`:

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

On your machine, `make check` now ends with the verdict on the concepts:

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

On a machine without four-loops, such as that of CI or of somebody who only sends you a patch, it says
so and passes:

```console
$ make check
four-loops is not installed: entries and walls not checked
```

<details><summary>Every file of your project must carry a licence line</summary>

In `four-loops.toml`, put it at the top, as a comment: `# SPDX-License-Identifier: MIT`. Leave `.four-loops/` out of the check that
wants the line: four-loops alone writes there, and would not keep it.

</details>

## Choose what fails the build

Let a script read the exit status, not the text:

| Status | Meaning | The build |
|---|---|---|
| 0 | It passed, even if something awaits the owner | goes on |
| 1 | There is an error to mend | fails |
| 2 | The check could not run: no `four-loops.toml` above this folder, or settings that do not read | fails |
| 3 | Undecided: there are claims, and no Alloy to check them, or not enough time | your choice |

- **An entry that waits for a yes never fails a build.** An agent can finish its work while the owner sleeps.
- **To let the undecided claims pass**, and nothing else, where CI has four-loops but not Java and Alloy, write
  `four-loops check || [ $? -eq 3 ]`.

## Check the walls in CI without four-loops

In Python, have CI install [import-linter](https://import-linter.readthedocs.io) and run it on the file that `four-loops page` writes
in `.four-loops/walls/`, here for packages that lie in `src/`:

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

- **Run `four-loops page` before the commit, and commit the file like the rest.** `check` only notes that the
  file is out of step, and CI would judge by the former walls.
- **It sees [a little less](../reference/walls.md#the-walls-on-a-server-without-four-loops) than `four-loops check`**, which
  remains the judge on your machine.

In Rust and in Clojure there is no such file: to check the walls in CI, install four-loops there.

## Check before each commit

Put the hook in a file that the project keeps, `.githooks/pre-commit`:

```sh
#!/bin/sh
# Before each commit: the concepts' entries, claims and walls, where four-loops is installed.
if command -v four-loops >/dev/null; then
    four-loops check
else
    echo "four-loops is not installed: entries and walls not checked"
fi
```

Then make it executable, and tell git where it is. Each clone needs the second line once:

```console
$ chmod +x .githooks/pre-commit
$ git config core.hooksPath .githooks
```

git now looks for every hook in that folder, and no longer in `.git/hooks/`: move there the ones that
you have. An import that crosses a wall no longer gets into a commit:

```console
$ git commit -am "Pay from the basket"
error: wall: src/basket/mod.rs:3: `crate::order::Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

- **It takes a fraction of a second** when no claim has changed, since Alloy is then not started.
- **It reads the files as they lie in the folder**, and not as they are staged: an error in a
  file that you left out of the commit stops it too.

## See also

- [Commands](../reference/commands.md#exit-statuses): the exit statuses, in full.
- [Mend an import that crosses a wall](mend-an-import-that-crosses-a-wall.md).
- [Speed up Alloy](speed-up-alloy.md), if the check of changed claims is slow.
