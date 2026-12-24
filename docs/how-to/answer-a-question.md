# Answer a question

An agent that finds two readings of an entry does not choose between them. It asks you, with one small
case and two endings. This guide answers such a question: in Claude's own dialog, at a terminal, or in conversation.

The example comes from a small program, `photos`, which keeps pictures in albums. Each album may have
a cover. An agent has found that the entry of *Album* does not say what becomes of the cover when its
picture is taken out.

## See what waits

The check names each open question, and passes all the same:

```console
$ four-loops check
awaiting the owner: question: cover-taken-out, about Album, is open
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops question answer cover-taken-out`
```

Answer before you read the commit that holds the question: its file shows in clear which ending the agent prefers.

## Answer in Claude's dialog

Start Claude Code at the project's root, and type:

```text
/open-questions
```

Or ask Claude what waits for you. It opens a dialog for each question, one after another. The words are those of the question's
file, whatever Claude makes of them:

```text
Ada puts ten pictures in the album Holidays, and chooses the one of the beach as its cover. In May she takes the beach out of the album. She opens the list of albums. You choose what becomes of a cover whose picture has been taken out.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Holidays is there without a cover, until she chooses another.
    Nothing is shown that she took out, but she has one more thing to do.
  Holidays still shows the beach.
    The list looks as before and she has nothing to do, but a picture that she took out is still to be seen.
```

What would you want to see on the screen, if you were Ada? Your choice also gives the entry of *Album* a sentence. The dialog does
not show it: you read it when [you accept the entry](../reference/acceptance.md#accept).

**Pick the ending that you mean.** `Not now` comes first because the desktop app opens the dialog with its first row selected:
nothing is kept until you pick an ending, or type `neither`. Once you have, a notice says so, and only then tells you what the agent
would have chosen:

```text
four-loops: Your answer is kept: Holidays is there without a cover, until she chooses another.
The recommendation was: Holidays is there without a cover, until she chooses another.
Its reason: Somebody who takes a picture out of an album expects not to see it there any more.
To change your answer, say so.
```

The app may fold that notice into one line, so Claude repeats it in its last message, for all that you answered. If the reason
changes your mind, tell Claude, which opens the dialog again.

If neither ending is right, use the row where you type:

- `neither`, followed by what should happen: `neither, show the next picture of the album`. It is kept with your words.
- Anything else, such as a question, or `the first, she took it out`. This is how you add words to an ending. The dialog keeps none
  of it: Claude reads it and, if it settles the question, records it for you, as [in conversation](#answer-in-conversation). Where
  you had already answered it yourself, and not through an agent, it opens the dialog again instead, for you to pick.

When the case does not matter today, pick `Not now`. The question stays open, and blocks nothing. When you close the dialog, Claude stops
there. When you do not understand the case, say so: Claude asks again with a smaller one.

If the dialog says `four-loops did not put this question`, its hook does not run in that session, and nothing that you pick is kept.
Start Claude Code at the project's root, [bring the project up to date](update-what-init-gave.md), or answer at a terminal.

## Answer at a terminal

You need no agent for this. `four-loops question show` prints every question that awaits you, each with its name and the command
that answers it. Run that command, in a terminal of your own:

```console
$ cd '/home/me/photos' && four-loops question answer cover-taken-out

About Album, from claim CoverIsItsOwn, asked on 2026-12-22.

Ada puts ten pictures in the album Holidays, and chooses the one of the beach as its cover. In May she takes the
beach out of the album. She opens the list of albums. You choose what becomes of a cover whose picture has been
taken out.

1. Holidays is there without a cover, until she chooses another. Nothing is shown that she took out, but she has
one more thing to do.
   The entry would then say: "An album whose cover is taken out has no cover, until another is chosen."

2. Holidays still shows the beach. The list looks as before and she has nothing to do, but a picture that she took
out is still to be seen.
   The entry would then say: "The cover of an album stays when its picture is taken out."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, she took it out

Your answer is kept. The recommendation was 1: Somebody who takes a picture out of an album expects not to see it there any more.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
>
```

Here the endings have numbers, and your words go after the number. The sentence under each is what the entry of *Album* would say from
then on. If the reason changes your mind, type another answer.
Otherwise press Enter. `not yet` leaves the question open, and Enter alone, at the first prompt, changes nothing.

When an entry waits too, the last line of the check gives two commands, to run in their order. A question about that entry comes
before `four-loops accept`, since your answer may change the text that you would accept. If you answer `not yet`, go on
to the second all the same.

## Answer in conversation

You may simply tell the agent: "One. She took it out." It records that for you, with your words, and tells you which ending it
took you to mean, what was recommended and why:

```console
$ four-loops question answer cover-taken-out --choice 1 --words "She took it out."
Tell the owner this in your last message:

Your answer is kept: Holidays is there without a cover, until she chooses another. Your words: "She took it out."
The recommendation was: Holidays is there without a cover, until she chooses another.
Its reason: Somebody who takes a picture out of an album expects not to see it there any more.
To change your answer, say so.
...
```

If it took you wrong, or if the reason changes your mind, say so, then or later. It does not wait for that: it goes on with the next
question.

Where a sentence follows, there is nothing more to do: you will see it when you accept. Where none
follows, as after `neither`, nothing else would show you an answer given in your name. So the check
asks you to confirm it:

```console
awaiting the owner: question: cover-taken-out was answered through an agent
```

`/open-questions` puts that question again, with the answer that was recorded: pick the same ending, or type `neither`, and your words are
kept with it. Or run `four-loops question answer cover-taken-out` at a terminal, and give the answer again.

## Know what follows

An answer changes no entry by itself. The command ends by saying what comes next, and after a dialog Claude tells you:

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An album whose cover is taken out has no cover, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

So tell the agent to go on, or that you have answered. It writes the proposal, and you read the sentence once more,
in its place, when you [accept it](change-what-a-concept-means.md). Your answer is committed with that
acceptance.

## See also

- [Questions](../reference/questions.md): the file, every kind of answer, and how to withdraw one.
- [State a claim](state-a-claim.md): where this question came from.
