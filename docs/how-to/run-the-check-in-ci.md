# Run the check in CI and before each commit

This guide makes `four-loops check` a part of your project's own checks: on your machine before each
commit, and in continuous integration (CI), where four-loops may not be installed.

## Know what the check answers

A script reads the exit status, not the text:

| Status | Meaning | The build |
|---|---|---|
| 0 | It passed, even if something awaits the owner | goes on |
| 1 | There is an error to mend | fails |
| 2 | The check could not run: no `four-loops.toml` above this folder, or settings that do not read | fails |
| 3 | Undecided: there are claims, and no Alloy to check them, or not enough time | your choice |

An entry that waits for a yes never fails a build. An agent can therefore finish its work while the
owner sleeps.

## Add it to the project's own check

`four-loops init` gives a new project a `Makefile` that does this already. In a project that has code, it prints the line
to add. Where the project has one command that checks everything, add that line to it. With `make`:

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

On your machine, `make check` now ends with the verdict on the concepts:

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder
passed
```

On a machine without four-loops, such as that of CI or of somebody who only sends you a patch, it says
so and passes:

```console
$ make check
four-loops is not installed: entries and walls not checked
```

If you install four-loops in CI but not Java and Alloy, the claims are undecided and the status is 3.
To let that pass there, and nothing else, write `four-loops check || [ $? -eq 3 ]`.

## Where every file must carry a licence line

Some projects check that each file opens with a line on its licence. In `four-loops.toml`, put it at the top, as a
comment: `# SPDX-License-Identifier: MIT`. Leave `.four-loops/` out of that check: four-loops alone writes there, and
would not keep the line.

## Check the walls in CI without four-loops

`four-loops page` writes the walls a second time, for a tool that CI can install in seconds. The files
are in `.four-loops/walls/` and are committed like the rest.

In Python the tool is [import-linter](https://import-linter.readthedocs.io), here for packages that lie
in `src/`:

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

In Rust it is [ast-grep](https://ast-grep.github.io), run from the project's root:

```console
$ ast-grep scan --rule .four-loops/walls/ast-grep.yml
```

It prints nothing when no import crosses. When one does, it shows the line and exits with status 1:

```console
error[wall-src-importing]: This crosses the wall of importing. A reaction between concepts belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
  ┌─ src/importing/mod.rs:5:27
  │
5 │ use crate::run::{Outcome, Run};
  │     ----------------------^^^-
```

Both see [a little less](../reference/walls.md#the-walls-in-an-editor-and-in-ci) than `four-loops
check`, which remains the judge on your machine.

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
$ git commit -am "Bring Run to Importing"
error: wall: src/importing/mod.rs:5: `crate::run::Run` crosses the wall between importing and run. If this is a reaction of one to the other, it belongs in src/syncs/; if it is a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

The hook costs little. When no claim has changed, Alloy is not started, and the check takes a fraction
of a second. It reads the files as they lie in the folder, and not as they are staged: an error in a
file that you left out of the commit stops it too.

## See also

- [Commands](../reference/commands.md#exit-statuses): the exit statuses, in full.
- [Mend an import that crosses a wall](mend-an-import-that-crosses-a-wall.md).
- [Speed up Alloy](speed-up-alloy.md), if the check of changed claims is slow.
