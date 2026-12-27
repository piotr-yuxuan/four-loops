# Add a concept to a project that has some

At the end of this guide your project has one more [entry](../reference/entry.md), which you accepted, and every agent finds its
line on the page in `AGENTS.md`. You need it when the project has concepts and one of its ideas has no entry. For a project that has
none, [find its concepts](find-a-projects-concepts.md); to change one that is there, [change what a concept
means](change-what-a-concept-means.md).

The example is `photos`, which has the entries of *Importing* and *Run*. You accepted them some time ago, and now
want to keep pictures in albums.

## Name the idea

Start Claude Code at the project's root, and name the idea as you type the command, with what it is for:

> /concept-design Album: pictures that go together, to find them again

The project needs no `four-loops init` again. The agent finds the entries that are there, so it does not ask you for the
words of the whole project. It reads them, and the code that touches albums.

## Judge the cases

Pick the ending that you mean in [each case that the agent puts to you](find-a-projects-concepts.md#judge-one-case-at-a-time). They
come one at a time, and first those on the edge between the new idea and the others: when a picture is taken out of its
last album, does the collection still hold it?

The agent writes a proposal in a new folder, `src/photos/album/`: `CONCEPT.proposed.md` and, where a sentence can be put to
the test, `CONCEPT.proposed.als`. It writes one more beside each entry that your answers change. None of the entries
that you accepted changes until you say so.

## Accept it at a terminal

Run the command that the last line of the check gives, as [at the end of the first
sitting](find-a-projects-concepts.md#finish-at-a-terminal):

```console
$ four-loops check
awaiting the owner: acceptance: Album has a proposal: src/photos/album/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

Then run the `git` line that it prints. The line of *Album* on the page in `AGENTS.md`, which gave its name alone, now says what
it is for, and the agent may begin on its code.

## Or write the entry yourself

Write a `CONCEPT.md` in a new folder, then run `four-loops page`, then `four-loops accept`. [The entry of a
concept](../reference/entry.md) gives a whole one to begin from, and its required sections.

## See also

- [Bring existing code under its concepts](bring-existing-code-under-its-concepts.md), if the project holds code of the new idea
  already.
- [What will cross a wall](../reference/walls.md#what-will-cross-a-wall): the imports to mend before your yes.
