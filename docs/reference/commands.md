# Commands

`four-loops <command> [options]`. A command works on the project of the current folder ([where the
project is](settings.md#where-the-project-is)). `four-loops --help` lists the commands, and
`four-loops --version` gives the version.

| Command | Does |
|---|---|
| `check [--fresh]` | Says what is wrong with the project's concepts ([below](#check)). `--fresh` asks Alloy again what the cache already knows. |

## Exit statuses

| Status | Meaning |
|---|---|
| 0 | Passed. |
| 1 | The check found an error. |
| 2 | The command cannot run: no `four-loops.toml`, settings that do not read, or arguments that do not. The reason is on standard error, and nothing on standard output. |
| 3 | Undecided: no error was found, but some claims have no verdict, because a command of Alloy passed its deadline or because no Alloy could be asked. |

An error comes first: with errors and claims without a verdict, the status is 1.

## check

`four-loops check` reads the [entry](entry.md) of each concept, finds the concepts that share a
name, and checks the [claims](claims.md) of each concept that has some. It writes nothing in the
project.

```console
$ four-loops check
error: entry: src/run/CONCEPT.md:29: "job:" says nothing after its colon or its comma: write "job: say <replacement>", "job: <why>" or "job" alone
error: claim: src/shelf/CONCEPT.als: not vacuous: Book: no instance has it non-empty, up to scope 5
claims: 12 of 13 checks passed in 310 ms, minisat with optimised natives, Alloy 6.2.0, ran
failed: 2 errors
```

It prints, in this order:

1. One line per finding, `<level>: <area>: <message>`. The level is `error`, which fails the check,
   or `note`, which does not. The area is `entry` or `claim`. The message names the file by its path
   from the project's root, with its line when it has one.
2. One line on the claims of all the concepts: how many checks passed, the milliseconds that Alloy
   took for them, the solver, and `ran`, or `cached` when no claim had to be checked again. It reads
   `claims: none` when no concept has claims, and `claims: not checked` when Alloy gave no verdict
   at all.
3. The verdict: `passed`, `failed:` with the number of errors, or `undecided:` with the number of
   concepts of which some claim has no verdict.
