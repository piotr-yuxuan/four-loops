# Answer a question

At the end of this guide your answer is kept, and you know what an agent does with it. You need it when an agent has found two
readings of an entry: it does not choose between them, but puts one small case with two endings to you. When a text waits for your
yes, and no question, go to [change what a concept means](change-what-a-concept-means.md).

The example comes from a small program, `photos`, which keeps pictures in albums. Each album may have
a cover. An agent has found that the entry of *Album* does not say what becomes of the cover when its
picture is taken out.

## See what waits

Run the check. It names each open question, and passes all the same:

```console
$ four-loops check
awaiting the owner: question: cover-taken-out, about Album, is open
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops question answer cover-taken-out`
```

Answer before you read the commit that holds the question: its file shows in clear which ending the agent prefers.

Then choose where to answer:

| Where | When | What you do |
|---|---|---|
| [In Claude's dialog](#answer-in-claudes-dialog) | you use Claude Code | pick a line |
| [At a terminal](#answer-at-a-terminal) | you want no agent for this | type a number |
| [In conversation](#answer-in-conversation) | you are talking with an agent already | say it in your own words |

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

**Pick the ending that you mean.** What would you want to see on the screen, if you were Ada? `Not now` comes first because the
desktop app opens the dialog with its first row selected: nothing is kept until you pick an ending, or type `neither`. Once you
have, a notice says so, and only then tells you what the agent would have chosen:

```text
four-loops: Your answer is kept: Holidays is there without a cover, until she chooses another.
The recommendation was: Holidays is there without a cover, until she chooses another.
Its reason: Somebody who takes a picture out of an album expects not to see it there any more.
To change your answer, say so.
```

The app may fold that notice into one line, so Claude repeats it in its last message, for all that you answered. If the reason
changes your mind, tell Claude, which opens the dialog again.

When you would rather not pick one of the two:

- **Neither ending is right**: type `neither`, followed by what should happen, `neither, show the next picture of the album`. It is
  kept with your words.
- **You want to add words to an ending, or to ask something**: type them, `the first, she took it out`. The dialog keeps none
  of it: Claude reads it and, if it settles the question, records it for you, as [in conversation](#answer-in-conversation). Where
  you had already answered it yourself, and not through an agent, it opens the dialog again instead, for you to pick.
- **You do not understand the case**: say so. Claude asks again with a smaller one.
- **The case does not matter today**: pick `Not now`. The question stays open, and blocks nothing.
- **You have had enough**: close the dialog. Claude stops there, and the other questions wait.

<details><summary>The dialog says <code>four-loops did not put this question</code></summary>

Its hook does not run in that session, and nothing that you pick is kept. Start Claude Code at the project's root, [bring the
project up to date](update-what-init-gave.md), or answer at a terminal.

</details>

## Answer at a terminal

Run the command that the check gives, in a terminal of your own. `four-loops question show` prints every question that awaits you,
each with its name and its command:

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

<details><summary>The last line of the check gives two commands</summary>

An entry waits too. Run them in their order: a question about that entry comes before `four-loops accept`, since your answer may
change the text that you would accept. If you answer `not yet`, go on to the second all the same.

</details>

## Answer in conversation

Tell the agent: "One. She took it out." It records that for you, with your words, and tells you which ending it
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

<details><summary>The check says that a question <code>was answered through an agent</code></summary>

Where a sentence follows from your answer, you will see it when you accept, and there is nothing more to do. Where none
follows, as after `neither`, nothing else would show you an answer given in your name. So the check
asks you to confirm it:

```console
awaiting the owner: question: cover-taken-out was answered through an agent
```

`/open-questions` puts that question again, with the answer that was recorded: pick the same ending, or type `neither`, and your words are
kept with it. Or run `four-loops question answer cover-taken-out` at a terminal, and give the answer again.

</details>

## Have the answer followed

Tell the agent to go on, or that you have answered. An answer changes no entry by itself, and what comes next depends on what you
chose:

```mermaid
flowchart TD
  Q["You answer the question"] -->|"an ending"| S{"Does the ending give the entry a sentence?"}
  Q -->|"neither"| W["Your own words say what is to follow"]
  S -->|"yes"| P["An agent writes the sentence in a proposal of the entry"]
  S -->|"no"| C["An agent changes the code, or the claims"]
  P --> A["You read it in its place, and accept"]
```

The command says which of these it is, and after a dialog Claude tells you:

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An album whose cover is taken out has no cover, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

You read the sentence once more when you [accept the proposal](change-what-a-concept-means.md). Your answer is committed with that
acceptance.

## See also

- [Questions](../reference/questions.md): the file, every kind of answer, and how to withdraw one.
- [State a claim](state-a-claim.md): where this question came from.
