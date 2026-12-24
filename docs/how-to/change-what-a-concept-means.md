# Change what a concept means

This guide changes an [entry](../reference/entry.md) that you have accepted. An agent proposes the new
text, and you accept or decline it at a terminal. The last section is for when you would rather edit
the entry yourself.

The example is the concept *Importing* of a small program, `photos`: it brings the pictures of a
folder into a collection. Your camera copies slowly, and an import has just stumbled on a file that
was only half written.

## Have the change proposed

Tell the agent what should be true, in your own words:

> A file that is still being written is not an error. Leave it out, and let the next import take it.

An agent may not edit `CONCEPT.md`: Claude Code refuses it, by the settings and [the hook](../reference/hook.md) that
`four-loops init` gave the project. It writes the whole new text beside it, in
`src/photos/importing/CONCEPT.proposed.md`. If the concept has [claims](../reference/claims.md) and the
change touches them, it writes `CONCEPT.proposed.als` too. Then it runs the check:

```console
$ four-loops check
awaiting the owner: acceptance: Importing has a proposal: src/photos/importing/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

The check passes: a proposal counts for nothing yet, and every other agent goes on with the entry as
it was.

## Read what would change

Run the command that the last line gives, in a terminal of your own. It shows the lines that change,
each under its section:

```console
$ cd '/home/me/photos' && four-loops accept

Importing, in src/photos/importing/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Operational principle
- nothing. A file that cannot be read is left out, and named with the reason.
+ nothing. A file that cannot be read is left out, and named with the reason. A file that is still being written is left
+ out too, and the next import brings it in.

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
>
```

Is this what you meant, and is it all that changes? Those are the two questions. Where the concept has
claims, the command also says whether they hold.

## Accept it, or decline it

**To accept**, type `yes`, with your reason if you like. Your words are kept with the acceptance:

```console
> yes, my camera is slow
Accepted: Importing.
```

The proposal takes the place of the entry, and the page in `AGENTS.md` is written again if the
concept's line has changed.

**To decline**, type `no`. Say why, and tell the agent too: your reason is kept in [the
journal](find-out-whether-it-helps.md) alone, which it does not read.

```console
> no, say it without speaking of the camera
Declined: the proposal of Importing is removed, and it stands as you last accepted it. Your reason: say it without speaking of the camera
```

Without reading it again, `four-loops decline importing` does the same.

**If you do not know yet**, press Enter. Nothing changes, and the proposal waits.

## Commit it

An acceptance is a change to files, and no other worktree has it until it is committed. The command
ends with the line that commits what it wrote, with the new concepts that the page names, and nothing else that you may
have staged:

```console
This line keeps it in git, without which no other worktree has it:

git -C '/home/me/photos' add -- '.four-loops/accepted/importing.toml' 'src/photos/importing/CONCEPT.md' && git -C '/home/me/photos' commit -m 'Accept Importing' -- '.four-loops/accepted/importing.toml' 'src/photos/importing/CONCEPT.md'
```

Copy it and run it. Then ask the agent to bring the code to the new meaning: nothing has changed there
yet.

## Edit the entry yourself, instead

You may write in `CONCEPT.md` directly, since it is yours. Suppose that you are tired of reading
*task* in the code, and add one line to the words that *Run* avoids:

```markdown
- task: say run
```

The check sees that the text is no longer the one that you accepted. It cannot know who changed it, so
it asks:

```console
$ four-loops check
awaiting the owner: acceptance: Run changed since 2026-12-22: src/photos/run/CONCEPT.md
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

`four-loops accept run` now shows the whole text, because only the digest of the former one was kept;
`git diff` shows what changed. Type `yes`, and commit with the line that it prints. If you did not make
the edit, press Enter, and put the former text back with git.

## See also

- [Answer a question](answer-a-question.md), when the agent is unsure which of two meanings you want.
- [Acceptance](../reference/acceptance.md): every case, and what is recorded.
- [Why only you accept a meaning](../explanation/why-only-you-accept.md).
