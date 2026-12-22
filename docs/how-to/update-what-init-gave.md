# Update what `init` gave a project

Some files of your project were written by four-loops itself: the page in `AGENTS.md`, the walls' configuration, the
skills, the settings of Claude Code. A new four-loops may bring new texts for them. This guide installs it, then brings a
project up to date with it. Your entries, your claims and your code are not touched.

The example is `photos`, a project in Python that `four-loops init python` set up some months ago.

## Install the new four-loops

In your clone of four-loops:

```console
$ git pull
$ make install
```

## Write again what is made from the entries

Back in your project, run the check. It compares the page with what the new version would write, so it may now fail in a
project where nobody has changed anything:

```console
$ four-loops check
error: page: AGENTS.md is out of step with the entries: `four-loops page` writes it again
...
failed: 1 error
$ four-loops page
written: AGENTS.md
```

What the page says of your concepts is what it was. What it tells every agent to do with them may have changed, and `git
diff` shows how.

## Take the new skills

`four-loops init` never writes over a file that is there, since you may have changed it. It gives only what is missing. So
to have the new text of a skill, remove the one that you have, then run `init` again with the language that you gave the
first time.

First see that git holds every change that you made to these files. What was never committed is lost when they are removed:

```console
$ git status --short --ignored .claude
```

If that prints anything, commit it. A line that begins with `!!` is a file that git ignores: keep a copy of it yourself. Then:

```console
$ rm -r .claude/skills/concept-design .claude/skills/cold-reader .claude/agents/cold-reader.md
$ four-loops init python
created: .claude/agents/cold-reader.md
completed: .claude/settings.json
created: .claude/skills/cold-reader/SKILL.md
created: .claude/skills/concept-design/SKILL.md
...
created: .claude/skills/reader-of-meaning/SKILL.md
left as it is: AGENTS.md
left as it is: CLAUDE.md
...
```

If you had changed a skill, `git diff` now shows your words as removed. Put back those that you want to keep.

## Look at the settings

`init` completed `.claude/settings.json`: it added what the new version needs and your file lacked, after what you had. It
cannot tell a rule that is new from one that you took out on purpose, so it brings that one back too:

```console
$ git diff .claude/settings.json
```

If you see there a rule that you do not want, take it out again. Take care with those under `deny`: they are what keeps an
agent from changing [your entries](../explanation/why-only-you-accept.md#what-stops-an-agent-and-what-does-not).

## Commit

`init` ends with a line that adds to git what it created or completed. Add `AGENTS.md` and `.four-loops/walls/` to it if
`four-loops page` wrote them, check once more, and commit:

```console
$ four-loops check
...
passed
$ git commit -m "Bring the project up to date with four-loops"
```

## See also

- [The template](../reference/template.md): every file that `init` gives, and what it does to one that is there.
