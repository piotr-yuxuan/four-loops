# Take the words alone

Your project has code that four-loops does not arrange, such as one that you share at work. You want the agents there to use
the project's words, and nothing else of four-loops: no rule on where code goes, no claim to state, no hook, no skill. This
guide gives them that, for you alone or for everybody, and says how to take it all out again.

It is the first of the [three ways](../../README.md#choose-your-way) to use four-loops. To learn it on an example first, follow [Your first word](../tutorials/your-first-word.md),
in ten minutes.

```mermaid
flowchart LR
  entry["<b>You write</b><br/>docs/words/invoice/CONCEPT.md"] -->|four-loops accept| page["<b>It writes the page</b><br/>CLAUDE.local.md or AGENTS.md"]
  page --> agent["<b>Agents read it</b><br/>when a session starts"]
  agent -->|four-loops ask bill| code["The code,<br/>where it lies today"]
```

The example is `billing`, a program in Python. Its agents call one thing *bill* in one file and *invoice* in the next.

## Know what you need

- `four-loops` on your own `PATH`: [install it](install-four-loops.md). Java and Alloy are not needed. Your colleagues need
  nothing.
- The right to do so. At work, ask whether you may run a program of your own on that machine, and write the project's words
  in a file that agents read.

## Choose who sees it

| | For yourself | For the project |
|---|---|---|
| The page stands in | `CLAUDE.local.md` | `AGENTS.md` |
| Git | ignores all of it | keeps all of it |
| Who has to agree | nobody | your colleagues |
| Whose agents know the words | yours, with Claude Code, in this folder | everybody's |
| What to mind | there is no history, no other worktree and no clone has them, and `git clean -x` deletes them | somebody who has four-loops runs `four-loops page` after each change of an entry |

If you are in doubt, begin for yourself. [Giving it to the project](#give-it-to-the-project) later takes a few minutes.

## Set it up for yourself

From the project's root, tell git to leave four places alone. The file that this writes is yours, and nobody else sees it.
Its lines begin at the root of the repository, which may lie above your project, and the empty one keeps them apart from a last
line of yours that has no end:

```bash
here="/$(git rev-parse --show-prefix | sed 's/[][*?\\]/\\&/g')"
cat >> "$(git rev-parse --git-path info/exclude)" <<END

${here}four-loops.toml
${here}CLAUDE.local.md
${here}docs/words/
${here}.four-loops/
END
```

If you write them by hand, write `docs/words/` and not `docs/words/*`. four-loops looks for entries as git sees the tree, and
with the second it would find none.

Then write `four-loops.toml`:

```toml
concepts = "docs/words"
page = "CLAUDE.local.md"
```

It names no `syncs` and no `shared`, so the project has [words and no walls](../reference/settings.md#words-without-walls).

Last, write `docs/words/README.md`, which the page sends agents to:

```markdown
# The words of billing

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

### Where the team has an `AGENTS.md`

Claude Code reads an `AGENTS.md` by itself only while no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` stands in the folder
where it starts or above it ([its documentation](https://code.claude.com/docs/en/memory.md), read on 27 December 2026). So if your
team has an `AGENTS.md` and no `CLAUDE.md`, your `CLAUDE.local.md` would silence it, unless your own settings have Claude Code
load both. Give it back with a line of your file, which keeps what you may have there already:

```bash
printf '\n@AGENTS.md\n' >> CLAUDE.local.md
```

four-loops writes the page below that line, and keeps the line. If your team writes an `AGENTS.md` later, add the line then.

When you have followed the rest of this guide, `git status` shows nothing new. Look at it before your next commit.

## Write the first word

Take one word that your agents get wrong, and no more. Copy this to `docs/words/invoice/CONCEPT.md`, and make it say what the
word means in your project. Every section but the two on words is [required](../reference/entry.md#the-name-and-the-sections):

```markdown
# Invoice

## Purpose

Ask a customer for what they owe, so that nobody pays twice.

## Operational principle

After an invoice is sent, the customer pays it once. A second payment of it is given back.

## State

- For each invoice: its customer, its amount and, once it is paid, the day.

## Actions

- send (invoice): the customer is asked for its amount.
- pay (invoice): it is paid, once.

## Words to use

- invoice

## Words to avoid

- bill: say invoice

## What it is not

A receipt, which says that something was paid.

## Done here and nowhere else

Deciding what a customer owes.
```

An agent may write it for you, as `CONCEPT.proposed.md` in the same folder. Either way, read it and accept it, which also
writes the page:

```console
$ four-loops accept
...
> yes
Accepted: Invoice.

Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md, docs/words/invoice/CONCEPT.md: no other worktree and no clone will have it.
```

## See what an agent is given

Start a new session, since an agent reads the page when its session starts. `CLAUDE.local.md` now holds
[the page](../reference/page.md#the-page-of-a-project-without-walls), whose last line is that of your word:

```markdown
- **Invoice** (`docs/words/invoice/`): ask a customer for what they owe, so that nobody pays twice. Avoid: bill (say invoice). Done by it alone: deciding what a customer owes.
```

An agent, or you, may ask where the code holds the other word:

```console
$ four-loops ask bill
*Invoice* (docs/words/invoice/) avoids *bill*, says *invoice*: ask a customer for what they owe, so that nobody pays twice
names that hold it (methods and constants are not read):
src/billing/__init__.py:2: Bill (class)
```

After you change an entry by hand, run `four-loops check`: it says that the entry awaits you, and `accept` writes the page
again.

## Know what is not there

- **Nothing keeps an agent from changing an entry** but the sentence of the page that says who answers for them. The check says
  afterwards that an entry changed since you accepted it. The hook that refuses such an edit comes with `four-loops init`, and
  here it would watch `docs/words/` alone.
- **No agent is told of a name that it adds.** Even with the hook, a project without walls is told nothing of its names.
- **Nothing says whether it helps.** After two weeks, look for the word to avoid in what your agents wrote. If it is as
  frequent as before, take the words out.

## Give it to the project

Once your colleagues agree, and the entries say who answers for them:

1. Take the page out of `CLAUDE.local.md`, from one marker to the other. The check would not tell you of a page left there. If
   the file holds nothing else of yours, remove it.
2. Take the four lines out of git's `info/exclude`, but for that of `CLAUDE.local.md` if you keep this file. Take the line
   `page` out of `four-loops.toml`.
3. Run `four-loops page`, which writes it in `AGENTS.md`.
4. Where the project has a `CLAUDE.md`, add the line `@AGENTS.md` to it, unless it is there.
5. Commit `four-loops.toml`, `AGENTS.md`, `docs/words/` and `.four-loops/`.

## Take it out

```bash
rm -r four-loops.toml docs/words .four-loops
rm -rf "$(git rev-parse --git-common-dir)/four-loops"
```

The second line removes [the journal](../reference/journal.md), which lies in git's own folder and serves the whole repository:
leave it out where another project there, or another worktree, uses four-loops. Then take the page out of `CLAUDE.local.md` or
`AGENTS.md`, from one marker to the other, with the line `@AGENTS.md` if you added it, and your four lines out of
`info/exclude`. Nothing else was written.

## Go on to the walls

If the project becomes one that you arrange by its concepts, name `syncs` and `shared` in `four-loops.toml`, move each entry to
the folder of its code, and run `four-loops init python` or `four-loops init rust`, which gives the hook and the skills. [Bring
existing code under its concepts](bring-existing-code-under-its-concepts.md) tells the rest.
