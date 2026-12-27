# State a claim

At the end of this guide one sentence of an [entry](../reference/entry.md) is stated in Alloy, a program has tried to break it, and
you have seen that it could break. You need it when an entry holds a sentence that could be false. It is for whoever writes the claims,
an agent or you. You need [Java and Alloy](install-four-loops.md). If you have never read Alloy, begin with [the lesson that
supposes nothing of it](../tutorials/an-existing-project-in-rust.md). If a claim breaks already, go to [ask whose mistake it
is](#ask-whose-mistake-it-is).

The example is the concept *Album* of a small program, `photos`. Its entry gives three actions: a
picture is put in an album, taken out of it, or chosen as its cover.

## Choose the sentence

Look for one that could be false: what stays true whatever happens, or what two actions come to. A
purpose cannot be false, and a word to use cannot either. The entry of *Album* says:

> The cover of an album is one of its own pictures.

Is it so after every action? That is worth asking.

## Write down what the concept knows, and what each action does

Write `CONCEPT.proposed.als`, beside the entry. First come the things that it speaks of, then what is
known at one moment:

```alloy
-- Album: the sentences of its entry, each stated so that it can break.
sig Picture {}
sig Album {}

-- What is known at one moment: the pictures that each album holds, and its cover.
sig State { holds: Album -> Picture, cover: Album -> lone Picture }
```

`lone` means at most one: an album may be without a cover.

Then each action, as a relation between the moment before it, `pre`, and the moment after it, `post`.
Say when it can happen, then what becomes of each field, those that stay the same included. Write what
the entry says, and nothing that it does not:

```alloy
pred put[pre, post: State, p: Picture, a: Album] {
  post.holds = pre.holds + a -> p
  post.cover = pre.cover
}
pred take_out[pre, post: State, p: Picture, a: Album] {
  a -> p in pre.holds
  post.holds = pre.holds - a -> p
  post.cover = pre.cover
}
pred choose[pre, post: State, p: Picture, a: Album] {
  a -> p in pre.holds
  post.holds = pre.holds
  post.cover = pre.cover ++ a -> p
}
-- Any action of the concept.
pred step[pre, post: State] {
  some p: Picture, a: Album | put[pre, post, p, a] or take_out[pre, post, p, a] or choose[pre, post, p, a]
}
```

## State the sentence

Quote it word for word, in double quotes, in the comment right above the assertion. The claim says that
if it is true at one moment, no action makes it false at the next:

```alloy
-- What is true at every moment.
pred sound[s: State] { s.cover in s.holds }

-- "The cover of an album is one of its own pictures."
assert CoverIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check CoverIsItsOwn for 3
```

Do not forget the last line. It is the one that asks, here among all the worlds of at most three
pictures, three albums and three moments.

## Let Alloy try to break it

Run the check:

```console
$ four-loops check
awaiting the owner: acceptance: Album has a proposal: src/photos/album/CONCEPT.proposed.als
error: claim: src/photos/album/CONCEPT.proposed.als:31: CoverIsItsOwn breaks: "The cover of an album is one of its own pictures."
  pre = State$1, post = State$2
  State$1: holds Album$0 -> Picture$2, Album$1 -> Picture$1, Album$2 -> Picture$0, Album$2 -> Picture$1, Album$2 -> Picture$2; cover Album$0 -> Picture$2, Album$1 -> Picture$1, Album$2 -> Picture$2
  State$2: holds Album$0 -> Picture$2, Album$1 -> Picture$1, Album$2 -> Picture$0, Album$2 -> Picture$1; cover Album$0 -> Picture$2, Album$1 -> Picture$1, Album$2 -> Picture$2
  ...
  four-loops question ask <id> --claim album.CoverIsItsOwn
```

Compare the two moments, and leave out what does not change. In the first, `Album$2` holds three
pictures, and `Picture$2` is its cover. In the second, `Picture$2` is no longer among them, and it is
still the cover. Somebody took the cover out of the album.

If yours holds at once, go to [try a claim that holds](#try-a-claim-that-holds).

## Ask whose mistake it is

Tell the case as a story in the entry's words, then judge the story:

```mermaid
flowchart TD
  B["A claim breaks: tell its case as a story"] --> Q{"What does the entry say of the story?"}
  Q -->|"it forbids it"| M["Your claims are wrong: mend them"]
  Q -->|"it allows it, is silent, or contradicts itself"| A["Ask the owner"]
  A -->|"they answer"| W["Write their sentence in the proposal, and mend the action"]
  M --> C["Check again"]
  W --> C
```

Here the entry says that a picture may be taken out, and nothing of the cover. Do not make the error go
away by one more condition on `take_out`: that would be to decide in the owner's place. Ask them, with
the command that the error ends with:

```sh
four-loops question ask cover-taken-out --claim album.CoverIsItsOwn <<'EOF'
case = """
Ada puts ten pictures in the album Holidays, and chooses the one of the beach as its cover. In May she takes the
beach out of the album. She opens the list of albums."""

[[ending]]
happens = "Holidays is there without a cover, until she chooses another."
says = "An album whose cover is taken out has no cover, until another is chosen."

[[ending]]
happens = "Holidays still shows the beach."
says = "The cover of an album stays when its picture is taken out."

[recommendation]
ending = 1
because = "Somebody who takes a picture out of an album expects not to see it there any more."
EOF
```

The owner is shown the recommendation only after they have answered, though the question's file, in
`.four-loops/questions/`, holds it in clear. While the question is open, the claim waits with it, and no longer fails
the check:

```console
$ four-loops check
...
awaiting the owner: claim: src/photos/album/CONCEPT.proposed.als:31: CoverIsItsOwn breaks: "The cover of an album is one of its own pictures.", asked in cover-taken-out
awaiting the owner: question: cover-taken-out, about Album, is open
...
passed; 2 await the owner: `cd '/home/me/photos' && four-loops question answer cover-taken-out`, then `four-loops accept`
```

## Write the answer down

Write the owner's sentence in `CONCEPT.proposed.md` once they have [answered](answer-a-question.md): from then on the claim is an
error again, until you follow the answer. Here they said that the album has no cover. So mend the action that the sentence speaks of,
which now takes the cover away too:

```alloy
pred take_out[pre, post: State, p: Picture, a: Album] {
  a -> p in pre.holds
  post.holds = pre.holds - a -> p
  post.cover = pre.cover - a -> p
}
```

The new sentence is a claim as well:

```alloy
-- "An album whose cover is taken out has no cover, until another is chosen."
assert NoCoverLeft {
  all pre, post: State, p: Picture, a: Album |
    take_out[pre, post, p, a] and pre.cover[a] = p implies no post.cover[a]
}
check NoCoverLeft for 3
```

Both hold now, and what is left awaits the owner's yes:

```console
$ four-loops check
awaiting the owner: acceptance: Album has a proposal: src/photos/album/CONCEPT.proposed.als, src/photos/album/CONCEPT.proposed.md
claims: 23 of 23 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/photos' && four-loops accept`
```

The count is larger than two, because it takes in the claims of the other concepts, and the checks that
[four-loops derives](../reference/claims.md#the-checks) by itself.

## Try a claim that holds

Spoil an action on purpose, and see the claim break: one that holds has said something only if it can. Do it in a copy
outside git, which needs the settings and the concept's folder. [The journal](find-out-whether-it-helps.md) of the project records
each claim that breaks as something that it found, and a trial would count there as one:

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/photos/album | tar -xf - -C "$copy"
$ cd "$copy"
```

There, take `a -> p in pre.holds` out of `choose`, so that any picture may be chosen, and run the check. The page of
concepts is not in the copy, so read what is said of the claims alone:

```console
$ four-loops check
...
error: claim: src/photos/album/CONCEPT.proposed.als:30: CoverIsItsOwn breaks: "The cover of an album is one of its own pictures."
  pre = State$1, post = State$2
  State$1: holds Album$0 -> Picture$0; cover Album$0 -> Picture$0
  State$2: holds Album$0 -> Picture$0; cover Album$0 -> Picture$1
...
```

It breaks, as it should: the claim watches over that condition. Go back to the project, where nothing
has changed.

- **Had the claim held all the same**, it would have told you nothing about `choose`, and you
  would have looked for the sentence that needs the condition, or dropped the condition.
- **Choose the mistake that makes the sentence itself false.** That a claim breaks at one mistake does not show that it would at
  another: [what a claim is worth](../why/what-a-claim-is-worth.md) says what stays unseen.

## Claim what several concepts keep

`photos` has a second concept, *Trash*. Its entry says:

> What is restored is as it was.

Is it so for a picture that stood in an album? *Trash* cannot say. It knows which pictures wait in it, and nothing of
albums. Nor can *Album*, which knows nothing of what is deleted. The answer lies in the code that joins the two, in
`src/photos/syncs/`, and that is where the sentence is claimed, in a file named `TIES.als`. An agent writes it, as it
writes a test: it is no proposal, and waits for nobody's yes.

*Trash* has claims of its own, with a `State` that holds what is `waiting`, and the actions `delete` and `restore`. The
new file [opens them](../reference/claims.md#claims-across-concepts), and those of *Album*, each by its folder with a
capital.

Begin with the code, and not with the entries. Read each function that passes something from one concept to the other,
and write a predicate that says what it does, with its name above. Say what it leaves alone too:

```alloy
-- What Album and Trash keep together, through the code of this folder.
open Album as A
open Trash as T

-- One picture, as each of the two knows it.
one sig Same { picture: T/Item one -> one A/Picture }

-- `when_deleted`, in picture_deleted.py, takes the picture out of every album.
pred leaves[pre, post: A/State, i: T/Item] {
  post.holds = pre.holds - A/Album -> Same.picture[i]
  post.cover = pre.cover - A/Album -> Same.picture[i]
}
-- `when_restored`, in picture_restored.py, tells no album.
pred returns[pre, post: A/State] {
  post.holds = pre.holds
  post.cover = pre.cover
}

-- "What is restored is as it was."
-- Taken for granted of Album, whose own claims try it: the cover of an album is one of its own pictures.
assert AsItWas {
  all a, b, c: A/State, x, y, z: T/State, i: T/Item |
    A/sound[a] and T/delete[x, y, i] and leaves[a, b, i] and T/restore[y, z, i] and returns[b, c]
      implies c.holds = a.holds and c.cover = a.cover
}
check AsItWas for 3
```

`Same` says that the picture of *Album* and the item of *Trash* are one thing. `A/sound[a]` begins from a moment
that *Album* allows: it is the predicate of the claims above. Let Alloy try:

```console
$ four-loops check
...
error: claim: src/photos/syncs/TIES.als:21: AsItWas breaks: "What is restored is as it was."
  a = A/State$2, b = A/State$1, c = A/State$1, x = T/State$2, y = T/State$1, z = T/State$2, i = T/Item$2
  A/State$2: holds A/Album$0 -> A/Picture$0, ...
  A/State$1: holds A/Album$0 -> A/Picture$1, ...
  ...
  Same$0: picture T/Item$0 -> A/Picture$2, T/Item$1 -> A/Picture$1, T/Item$2 -> A/Picture$0
  ...
  look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
...
```

As a story: Ada deletes the picture of the beach by mistake, and restores it a minute later. It is back, and Holidays no longer
holds it.

Three things can be wrong, and here you look at them in another order than above:

1. **The file.** Does `when_deleted` do what `leaves` says? A slip here is the likeliest, and the cheapest to mend.
2. **The code.** Here `when_deleted` does take the picture out, and `when_restored` puts it back nowhere. Each concept
   keeps its word, and the program does not. Write a test that shows it, then mend the code.
3. **The sentence.** Should the entry have promised less? That is for the owner to say, as a question about *Trash*.

Say that the code is mended so that the albums keep a deleted picture, and pass over it while it waits. Then the
predicate says what the code does now:

```alloy
-- `when_deleted`, in picture_deleted.py, leaves the albums as they are: they pass over what waits.
pred leaves[pre, post: A/State, i: T/Item] {
  post.holds = pre.holds
  post.cover = pre.cover
}
```

The claim holds. As before, that says something only if it can break, and here it is easy to ask in the file itself:
tell the same story without `leaves`, and have Alloy find the promise broken.

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: A/State, x, y, z: T/State, i: T/Item |
    A/sound[a] and T/delete[x, y, i] and T/restore[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` leaves open what becomes of the albums from `a` to `b`, and it finds the promise broken: the claim does look at
what `when_deleted` does. Write another for `returns`. Had it found nothing, the check would have failed, and told you that no
promise needs this predicate. Whether the claim would notice one mistake of `when_deleted` in particular is asked as
[above](#try-a-claim-that-holds), by spoiling `leaves` in a copy, which here holds `src/photos/trash` and `src/photos/syncs` too.

Nothing compares the file with the code. Whoever changes `when_deleted` changes `leaves` in the same commit, and Alloy tries
the claim again. Do not write such a file for a sentence that one concept keeps alone. And do not expect the most from
running it: most of what it finds, you find while you read the code to write it down.

## See also

- [The claims of a concept](../reference/claims.md): every form, and what each error says.
- [What a claim is worth](../why/what-a-claim-is-worth.md): what it does not prove.
