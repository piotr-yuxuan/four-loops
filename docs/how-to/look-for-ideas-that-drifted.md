# Look for ideas that drifted

The page of concepts, the walls and the advice on names keep watch over words and over imports. None of them knows what a
name means. When an agent writes `Photo` where the project already says *picture*, no word is wrong and no wall is crossed,
yet one idea now has two names. This guide has your project read for such things, and brings you at most five questions.

The example is `photos`, a program that keeps pictures in albums. It has just learnt to keep films too.

## Choose the occasion

Ask for this reading when something has happened that names cannot tell:

- a second kind of thing has arrived beside the first, as films beside pictures;
- a migration has ended, and old and new code have lived side by side;
- you read the code or its messages, and no longer recognise the ideas of your entries.

Do not make a habit of it. As a routine, such a reading finds little but helpers and repeated lines. To know who holds
one word, `four-loops ask <word>` answers at once.

The project needs entries, since the code is compared with them. If it has none, [find its
concepts](find-a-projects-concepts.md) first.

## Start it

Commit your work, start Claude Code at the project's root, and type:

```text
/reader-of-meaning
```

If Claude Code does not know the skill, `four-loops init` [gives it](update-what-init-gave.md) to a project that was set up
before it existed.

The session starts two agents, one after the other. The first reads your entries, then the list of every top-level name, which
you may print yourself:

```console
$ four-loops ask
...
src/photos/album/__init__.py:12 class Album Album
src/photos/importing/session.py:9 class Photo Importing
...
```

It opens the code only where a name makes it doubt, and looks for three faults: one idea under two names, two ideas under
one name, and an idea that no entry states. The second agent is given these findings, and argues against each from the
code. What does not hold is dropped before you hear of it.

## What it costs

The two agents read all your entries, all the names, and part of the code. That is work for them and none for you: you
may leave them to it. The cost grows with the size of the project, and has not been measured yet.

Your own part is five questions at most, each a small case with two endings. Often there are fewer. There may be none,
and that is a good answer.

## Answer

The session ends by naming the questions. Take them when you like, at a terminal:

```console
$ four-loops question show
...
$ four-loops question answer film-in-an-album
```

[Answer a question](answer-a-question.md) says how. An answer may change an entry, which then awaits your acceptance, or
the code alone, which an agent then brings to what you said.

The session also tells you what it mended without asking. It does so only where one of your entries already says which is
right, and `git diff` shows it. Read that before you commit.

## See also

- [Advice on names](../reference/advice.md): what an agent is told of a word, and the list of every name.
- [Change what a concept means](change-what-a-concept-means.md): when an answer changes an entry.
