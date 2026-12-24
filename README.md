# four-loops

Say what the ideas of your project are, and keep them while coding agents write its code.

## What goes wrong without it

A small program keeps pictures. It already knows how a piece of work ends: it is recorded as a *run*, which ends *done*,
*failed* or *interrupted*. You ask an agent to show the last import of pictures, with what went wrong. The agent opens the
folder of imports, finds nothing there about how work ends, and writes a type of its own:

```python
@dataclass
class ImportResult:
    finished_at: datetime
    status: Literal["success", "error"]
    errors: list[str]
```

The code is tidy and its tests pass. But one idea now has two names, and they disagree: an import that was interrupted
leaves no `ImportResult` at all, so the program shows you the import before it, a success. The next agent finds two ways
to say how work ends, and may well add a third. No test, linter or review of the change is likely to tell you, because what is
missing was never written anywhere: *in this program, a piece of work that ends says so in one way, and here it is.*
[Concepts first](docs/explanation/concepts-first.md) tells the whole story.

## What it does

You write that sentence down, once, in a file of plain Markdown beside the code: the *entry* of a concept, `CONCEPT.md`.
From the entries, four-loops:

- **tells every agent your words before it writes**, in a page of `AGENTS.md` with one line for each concept:

  ```markdown
  - **Run** (`src/photos/run/`): carry out a piece of work and say how it ended, so that nobody has to guess whether it was done. Avoid: result (say outcome), job (say run), status (say outcome, once the run has ended). Done only there: deciding how a piece of work ended.
  ```

- **finds the code that strays**: one folder for each concept, and no folder imports another's;
- **looks for a case that breaks what you said**, where a sentence of an entry is also stated in
  [Alloy](https://alloytools.org);
- **leaves the meaning to you**: an agent proposes, and you alone accept, at a terminal. When it is unsure, it asks you with one
  small case and two endings.

One command says how things stand. An agent runs it before each commit, and what awaits you never fails it:

```console
$ four-loops check
awaiting the owner: acceptance: Importing has a proposal: src/photos/importing/CONCEPT.proposed.md
claims: 11 of 11 checks passed in 253 ms, minisat with optimised natives, Alloy 6.2.0.202501090817, ran
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/photos/__init__.py
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

It reads the imports of Python and of Rust, and refuses an agent's edit of your entries in Claude Code. The page in `AGENTS.md`
serves any agent that reads that file. It does not check that the code does what an entry says: that is for your tests.

## What is shown, and what is not

Agents of one model, Claude Opus 5.6, were given twenty tasks of one project, kb-mcp, at which an agent had once left a second
type or rule for one idea.

- **Shown there**: agents with [a page and its rules](docs/explanation/does-it-help.md) left fewer: 16 of 40 left one again, and 27 of 40 with nothing.
- **Not shown**, and these tasks could hardly have shown it: that the words of the concepts add to [those five rules](docs/explanation/does-it-help.md#the-page-its-rules-and-nothing), which anybody can copy.
- **Not shown**: that the rest of the tool does. With all of it agents did no better than with the page alone. By the rule written beforehand they did [worse](docs/explanation/does-it-help.md#what-the-rule-says), which two pairs of 32 put in doubt.
- **Not shown**, by other trials there: that a remark on a name, [right 19 times in 192](docs/explanation/what-reaches-agents.md), [does good or harm](docs/explanation/what-an-agent-does-with-a-hint.md); nor that a second place [makes the next change go wrong](docs/explanation/what-a-second-place-costs.md).
- **Open**: whether it is to say one sentence more, [on its page or when an agent commits](docs/explanation/a-line-or-a-pause.md), or to [have a fresh agent read each finished branch](docs/explanation/once-for-a-branch.md), and [who would get its list](docs/explanation/an-author-and-a-list.md). And what it gives to you, no trial has looked at.

## How to begin

[Install it](docs/how-to/install-four-loops.md) from a clone of this repository, with [Nix](https://nixos.org):

```console
$ nix develop
$ make natives    # optional, on Linux: a faster solver for Alloy
$ make install
```

This replaces the `four-loops` that you have. If that is version 0.1, [read first what becomes of the projects that it
guards](docs/how-to/install-four-loops.md#if-you-have-the-former-version).

Then learn it on an example, in less than an hour:

- [A new project in Python](docs/tutorials/a-new-project-in-python.md), from an empty folder;
- [An existing project in Rust](docs/tutorials/an-existing-project-in-rust.md), in which one idea already has two names.

In a project of your own, run this at its root, with `rust` or `python`:

```console
$ four-loops init python
```

In an empty folder it gives a project that builds, with one example concept. In a project that has code it adds
[what is missing](docs/reference/template.md), and replaces nothing. Then start Claude Code there and type
`/concept-design`: [it leads you to the project's own concepts](docs/how-to/find-a-projects-concepts.md).

## What it is made of

four-loops is built as it asks you to build: eight concepts, each in a folder of `src/` with its own entry.

| Concept | What it is for |
|---|---|
| [Concept](src/concept/CONCEPT.md) | state, in your words, what each idea of a project is for |
| [Page](src/page/CONCEPT.md) | give every agent the project's words before it writes |
| [Wall](src/wall/CONCEPT.md) | give each concept one place in the code |
| [Claim](src/claim/CONCEPT.md) | find where a definition is at odds with itself, before code is built on it |
| [Question](src/question/CONCEPT.md) | bring you a decision in the form in which you decide best, and keep your answer |
| [Acceptance](src/acceptance/CONCEPT.md) | keep the meaning yours: a text counts as you last accepted it |
| [Advice](src/advice/CONCEPT.md) | tell an agent what a word means here, at the moment it names something |
| [Journal](src/journal/CONCEPT.md) | let you know whether the tool helps, from what happened |

[How the parts work together](docs/explanation/how-the-parts-work-together.md) follows them through one edit of the code
and one change of meaning. [Every page of the documentation](docs/index.md) is listed in one place; `make book` makes a book of
them, `docs/_book/index.html`, which opens without a server.

## Build and test it

`nix develop` brings Rust, a JDK, Alloy and every tool of the checks:

```console
$ nix develop -c make check
```

It runs the formatter, clippy, every test, and four-loops on its own concepts. [`AGENTS.md`](AGENTS.md) says how the code is
organised and how a change is made.
