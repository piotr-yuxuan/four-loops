# four-loops

Keep a project's concepts clean while coding agents write its code.

four-loops keeps the concepts of a project in a committed folder, `.concepts/`: a formal
specification in Alloy 6, the source of truth for what the project's words mean, beside an English
translation that people can read, decision records and a ledger of the known differences between
code and specification. It checks the specification with Alloy, changes the store only through its
commands, and guards every edit of a coding agent through a Claude Code hook. It never compares the
code with the specification: the code is the source of truth for behaviour, the specification for
meaning, and names connect them.

## What it does in each loop

The design behind it works in four loops, by cadence; four-loops serves each:

| Loop | Cadence | four-loops |
|---|---|---|
| Concepts | per target state | `check`: Alloy finds contradictions, vacuous concepts, concepts defined twice and concepts that others fix; the owner accepts every change of meaning, in their own words; translations stay in step |
| Outlines and chain close | per chain of plans | `diff <revision>`: the change by meaning; `sweep`: the whole tree against the vocabulary |
| Review | per plan | `diff` in the review, `check` and `sweep` in CI |
| The edit hook | the start of each session, then every edit, in milliseconds | `hook claude`: gives the agent the page of the project's words, tells it of homeless types, retired names and rejected words, or refuses them once the project raises the rule, refuses edits of the store, and shows the concept a file serves |

## Quick start

In `nix develop` here, which provides Rust, a JDK 21 and the Alloy 6.2 jar ([without
Nix](docs/how-to/install-four-loops.md)):

```console
$ make install
$ make natives            # optional: optimised Alloy solvers, several times faster
$ cd ~/my-project && four-loops init --locale en-GB
```

Then write each concept in `.concepts/`, its Alloy, `<concept>.als`, beside its entry,
`<concept>.en-GB.md`; follow [the tutorial](docs/tutorials/getting-started.md), and [install the
hook](docs/how-to/install-the-hook.md), which gives each session of Claude Code the project's words.
It judges the names of Rust code alone, for now. For any other agent, one line in the project's
`AGENTS.md` does it: "Before you name or change anything, run `four-loops concepts <path>`."

## Alloy 6.2, made fast and kept sound

Out of the box, Alloy 6.2 checked a synthetic kernel of 100 concepts 38 times more slowly than Alloy
5.1. four-loops switches off Pardinus's symbolic bounds at translation time, after parsing with
every Alloy 6 syntax on; loads optimised native solvers when `make natives` has built them; keeps
partial-instance inference off for temporal modules, where switching the bounds off would otherwise
give wrong answers; asks each specification all its questions in one JVM; reuses each instance it
finds to tell candidate pairs apart; and caches results, so that a check of an unchanged store
starts no JVM. On a store as small as static-sql-lineage's, the gain comes from the optimised
solvers, not from switching the bounds off. [Running Alloy
fast](docs/explanation/running-alloy-fast.md) gives the reasons, and [the
measurements](docs/explanation/alloy-measurements.md) the figures and their sources.

## Documentation

[docs/index.md](docs/index.md) lists every page, after [Diátaxis](https://diataxis.fr/): tutorials
to learn, how-to guides for a task, reference to look up, explanation to understand. `make docs`
makes a book of them, `docs/_book/index.html`, which opens without a server. four-loops keeps its
own concepts with itself, in [.concepts/](.concepts/README.md).
[examples/static-sql-lineage/](examples/static-sql-lineage/README.md) holds the concept store of a
real Rust project, which the tests check.

## Building and testing

```console
$ make check    # fmt, clippy, the dash check, every test (in nix develop)
$ make bench    # the measurements, against a clone of static-sql-lineage
```
