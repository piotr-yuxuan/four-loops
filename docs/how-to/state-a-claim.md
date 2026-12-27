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

## See also

- [The claims of a concept](../reference/claims.md): every form, and what each error says.
- [What a claim is worth](../why/what-a-claim-is-worth.md): what it does not prove.
