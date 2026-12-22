# Answer a question

An agent that finds two readings of an entry does not choose between them. It asks you, with one small
case and two endings. This guide answers such a question.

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

When an entry waits too, the last line gives two commands, to run in their order. A question about that entry comes
before `four-loops accept`, since your answer may change the text that you would accept. If you answer `not yet`, go on
to the second all the same. `four-loops question show` prints every open question, each with its name and the command
that answers it.

## Read the case

Run the command, in a terminal of your own:

```console
$ cd '/home/me/photos' && four-loops question answer cover-taken-out

About Album, from claim CoverIsItsOwn, asked on 2026-12-22.

Ada puts ten pictures in the album Holidays, and chooses the one of the beach as its cover. In May she takes the
beach out of the album. She opens the list of albums.

1. Holidays is there without a cover, until she chooses another.
   The entry would then say: "An album whose cover is taken out has no cover, until another is chosen."

2. Holidays still shows the beach.
   The entry would then say: "The cover of an album stays when its picture is taken out."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
>
```

Do so before you read the commit that holds the question: its file shows in clear which ending the agent prefers.

Judge the story first, and the sentences after. What would you want to see on the screen, if you were
Ada? The sentence under each ending is what the entry of *Album* would say from then on.

## Answer

Type the number of the ending, and a few words on why. The agent will read them:

```console
> 1, she took it out

Your answer is kept. The recommendation was 1: Somebody who takes a picture out of an album expects not to see it there any more.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
>
```

The agent's own preference appears only now, so that yours came first. Here the two agree. If the
reason that it gives changes your mind, type another answer. Otherwise press Enter.

If neither ending is right, these are answers too:

- `neither`, followed by what should happen: `neither, show the next picture of the album`.
- `not yet`, when the case does not matter today. The question stays open, and blocks nothing.
- Enter alone, when you do not understand. Nothing changes. Ask the agent for a smaller case.

## Know what follows

An answer changes no entry by itself. The command ends by saying what comes next:

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An album whose cover is taken out has no cover, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

So tell the agent that you have answered. It writes the proposal, and you read the sentence once more,
in its place, when you [accept it](change-what-a-concept-means.md). Your answer is committed with that
acceptance.

## Or answer in conversation

You may simply tell the agent: "One. She took it out." It records that for you, with your words:

```console
$ four-loops question answer cover-taken-out --choice 1 --words "She took it out."
```

Where a sentence follows, there is nothing more to do: you will see it when you accept. Where none
follows, as after `neither`, nothing else would show you an answer given in your name. So the check
asks you to confirm it:

```console
awaiting the owner: question: cover-taken-out was answered through an agent
```

Run `four-loops question answer cover-taken-out` at a terminal, and give the answer again.

## See also

- [Questions](../reference/questions.md): the file, every kind of answer, and how to withdraw one.
- [State a claim](state-a-claim.md): where this question came from.
