# Update what `init` gave a project

At the end of this guide a project works with a new version of four-loops, and nothing that you wrote is lost. Some files of your
project were written by four-loops itself, and a new version may bring new texts for them. So you need this guide after each new
version, in each project: where `four-loops check` fails although nobody has changed anything, since it compares the page with what
the new version would write, and also where it passes.

What `four-loops init` does to each when you run it again:

| What | `init` | So you |
|---|---|---|
| the page in `AGENTS.md`, the `CLAUDE.md` of each concept's folder, the walls' configuration | writes them again | have nothing to do |
| `.claude/settings.json` | adds what it lacks | look at what was added |
| the skills and their agents, in `.claude/` | leaves those that are there | remove them first |
| your entries, your claims, your code | does not touch them | have nothing to do |

The example is `groceries`, a project in Python that `four-loops init python` set up some months ago.

## Install the new four-loops

Run again [the command by which you got it](install-four-loops.md#update-it-or-remove-it). In a clone:

```console
$ git pull
$ make natives
$ make install
```

Leave `make natives` out where you never built [the optimised solver](speed-up-alloy.md#build-the-optimised-native-solver).
It builds it again only when its sources have changed, and without that `make install` would then go back to the jar's own.

## Remove the skills, and run `init` again

See first that git holds every change that you made to the skills and their agents. What was never committed is lost when they are
removed:

```console
$ git status --short --ignored .claude
```

If that prints anything, commit it. A line that begins with `!!` is a file that git ignores: keep a copy of it yourself.

Then remove them, and run `init` with the language that you gave the first time. `rm` says of what your project never had, as
`open-questions` or `careful-reader.md` may be, that there is no such file, and removes the others:

```console
$ rm -r .claude/skills/concept-design .claude/skills/cold-reader .claude/skills/open-questions .claude/skills/reader-of-meaning .claude/agents/careful-reader.md .claude/agents/cold-reader.md .claude/agents/question-reader.md
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
completed: .claude/settings.json
created: .claude/skills/cold-reader/SKILL.md
created: .claude/skills/concept-design/SKILL.md
...
created: .claude/skills/open-questions/SKILL.md
created: .claude/skills/reader-of-meaning/SKILL.md
completed: AGENTS.md
left as it is: CLAUDE.md
...
This line stages what is new here, for you to commit:

git add ...
```

<details><summary><code>init</code> stops before the page, since an entry no longer reads</summary>

A new version may refuse what an older one lost without a word, such as two words in one bullet, `- rack, stand: say shelf`.
`check` names the line, and the mending is a change like any other, which an agent proposes and you
[accept](change-what-a-concept-means.md). Then run `init` again.

</details>

## Look at what changed

Read `git diff`:

- **In a skill that you had changed**, your words show as removed. Put back those that you want to keep.
- **In `AGENTS.md`**, what the page says of your concepts is what it was. What it tells every agent to do with them may have changed.
- **In `.claude/settings.json`**, `init` added what the new version needs and your file lacked, after what you had. It cannot tell
  a rule that is new from one that you took out on purpose, so it brings that one back too. Take it out again if you do not want it,
  but take care with those under `deny`: they are what keeps an
  agent from changing [your entries](../why/why-only-you-accept.md#what-stops-an-agent-and-what-does-not).
- **Where it added an entry for `AskUserQuestion`**, a question now reaches you in Claude's own dialog, by the skill `open-questions`; until
  then you [answered](answer-a-question.md) at a terminal or in conversation.

<details><summary>The first 0.2.0 set your project up</summary>

`init` only adds, so it also leaves what an earlier version wrote and the new one does without. Take these out by hand:

- under `deny`, the two rules with `/**/` before the file, `Edit(**/src/groceries/**/CONCEPT.md)` and
  `Edit(**/src/groceries/**/CONCEPT.als)` here. They refuse the copy, `cp CONCEPT.md CONCEPT.proposed.md`, by which an agent
  begins a proposal. The two that `init` added, with `/*/`, stay;
- under `PreToolUse`, the entry whose `matcher` is `Edit|Write|MultiEdit|NotebookEdit|Bash`. The one that `init` added names
  every tool that the hook answers, and this one serves no more.

From this update on, an agent is told what its names mean once it has made an edit.

</details>

## Commit

Run the line for git that `init` printed, check once more, and commit:

```console
$ four-loops check
...
passed; nothing awaits the owner
$ git commit -m "Bring the project up to date with four-loops"
```

Then start a new session of Claude Code, for the hook to take effect.

## See also

- [The template](../reference/template.md): every file that `init` gives, and what it does to one that is there.
