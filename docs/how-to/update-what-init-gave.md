# Update what `init` gave a project

Some files of your project were written by four-loops itself: the page in `AGENTS.md`, the walls' configuration, the
skills, the settings of Claude Code. A new four-loops may bring new texts for them. This guide installs it, then brings a
project up to date with it. Your entries, your claims and your code are not touched.

The example is `photos`, a project in Python that `four-loops init python` set up some months ago.

## Install the new four-loops

In your clone of four-loops:

```console
$ git pull
$ make natives
$ make install
```

Leave `make natives` out where you never built [the optimised solver](speed-up-alloy.md#build-the-optimised-native-solver).
It builds it again only when its sources have changed, and without that `make install` would then go back to the jar's own.

## Run `init` again

Back in your project, `four-loops check` may now fail although nobody has changed anything, since it compares the page with
what the new version would write. `four-loops init` puts that right: it writes the page, the file of each concept's folder
and the walls' configuration again, and completes the settings.

Do so in each project, even where `check` passes. The new version tells an agent what its names mean once an edit is made,
which the settings of the first 0.2.0 do not ask for: until `init` has completed them, agents there are told nothing of the
names that they add. It also asks you its questions in Claude's own dialog, by the skill `open-questions`, which `init` brings with the
settings that the dialog needs: until then, you [answer them](answer-a-question.md) at a terminal or in conversation.

One thing `init` cannot put right: an entry that no longer reads. A new version may refuse what an older one lost without a
word, such as two words in one bullet, `- rack, stand: say shelf`. `check` names the line, and the mending is a change like any
other, which an agent proposes and you [accept](change-what-a-concept-means.md). Until then `init` stops before the page: run it again
afterwards.

`init` never writes over any other file that is there, since you may have changed it. So to have the new text of the skills and
of their agents, remove those that you have, then run `init` with the language that you gave the first time.

First see that git holds every change that you made to these files. What was never committed is lost when they are removed:

```console
$ git status --short --ignored .claude
```

If that prints anything, commit it. A line that begins with `!!` is a file that git ignores: keep a copy of it yourself. Then
remove them. `rm` says of what your project never had, as `open-questions` or `careful-reader.md` may be, that there is no such file, and
removes the others:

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

If you had changed a skill, `git diff` now shows your words as removed. Put back those that you want to keep. In
`AGENTS.md`, what the page says of your concepts is what it was; what it tells every agent to do with them may have changed,
and `git diff` shows how.

## Look at the settings

`init` completed `.claude/settings.json`: it added what the new version needs and your file lacked, after what you had. It
cannot tell a rule that is new from one that you took out on purpose, so it brings that one back too:

```console
$ git diff .claude/settings.json
```

If you see there a rule that you do not want, take it out again. Take care with those under `deny`: they are what keeps an
agent from changing [your entries](../explanation/why-only-you-accept.md#what-stops-an-agent-and-what-does-not).

`init` only adds, so it also leaves what an earlier version wrote and the new one does without. In a project that the first
0.2.0 set up, take these out by hand:

- under `deny`, the two rules with `/**/` before the file, `Edit(**/src/photos/**/CONCEPT.md)` and
  `Edit(**/src/photos/**/CONCEPT.als)` here. They refuse the copy, `cp CONCEPT.md CONCEPT.proposed.md`, by which an agent
  begins a proposal. The two that `init` added, with `/*/`, stay;
- under `PreToolUse`, the entry whose `matcher` is `Edit|Write|MultiEdit|NotebookEdit|Bash`. The one that `init` added names
  every tool that the hook answers, and this one serves no more.

## Commit

Run the line for git that `init` printed, check once more, and commit:

```console
$ four-loops check
...
passed; nothing awaits the owner
$ git commit -m "Bring the project up to date with four-loops"
```

## See also

- [The template](../reference/template.md): every file that `init` gives, and what it does to one that is there.
