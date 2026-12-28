# State a claim

At the end of this guide one sentence of an [entry](../reference/entry.md) is stated in Alloy, a program has tried to break it, and
you have seen that it could break. You need it when an entry holds a sentence that could be false. It is for whoever writes the claims,
an agent or you. You need [Java and Alloy](install-four-loops.md). If you have never read Alloy, begin with [the lesson that
supposes nothing of it](../tutorials/an-existing-project-in-rust.md). If a claim breaks already, go to [ask whose mistake it
is](#ask-whose-mistake-it-is).

The example is the concept *Basket* of a small program, `groceries`. Its entry gives three actions: an
item is put in a basket, taken out of it, or chosen as its gift, which the shop wraps.

## Choose the sentence

Look for one that could be false: what stays true whatever happens, or what two actions come to. A
purpose cannot be false, and a word to use cannot either. The entry of *Basket* says:

> The gift in a basket is one of its own items.

Is it so after every action? That is worth asking.

## Write down what the concept knows, and what each action does

Write `CONCEPT.proposed.als`, beside the entry. First come the things that it speaks of, then what is
known at one moment:

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` means at most one: a basket may be without a gift.

Then each action, as a relation between the moment before it, `pre`, and the moment after it, `post`.
Say when it can happen, then what becomes of each field, those that stay the same included. Write what
the entry says, and nothing that it does not:

```alloy
pred put[pre, post: State, i: Item, b: Basket] {
  post.holds = pre.holds + b -> i
  post.gift = pre.gift
}
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift
}
pred choose[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds
  post.gift = pre.gift ++ b -> i
}
-- Any action of the concept.
pred step[pre, post: State] {
  some i: Item, b: Basket | put[pre, post, i, b] or take_out[pre, post, i, b] or choose[pre, post, i, b]
}
```

## State the sentence

Quote it word for word, in double quotes, in the comment right above the assertion. The claim says that
if it is true at one moment, no action makes it false at the next:

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

Do not forget the last line. It is the one that asks, here among all the worlds of at most three
items, three baskets and three moments.

## Let Alloy try to break it

Run the check:

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als
error: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1, Basket$2 -> Item$2; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  State$2: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  ...
  four-loops question ask <id> --claim basket.GiftIsItsOwn
```

Compare the two moments, and leave out what does not change. In the first, `Basket$2` holds three
items, and `Item$2` is its gift. In the second, `Item$2` is no longer among them, and it is
still the gift. Somebody took the gift out of the basket, and will pay to have it wrapped.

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

Here the entry says that an item may be taken out, and nothing of the gift. Do not make the error go
away by one more condition on `take_out`: that would be to decide in the owner's place. Ask them, with
the command that the error ends with:

```sh
four-loops question ask gift-taken-out --claim basket.GiftIsItsOwn <<'EOF'
case = """
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout."""

[[ending]]
happens = "Nothing is wrapped, until she chooses another gift."
says = "A basket whose gift is taken out has no gift, until another is chosen."

[[ending]]
happens = "The chocolates are still the gift, and she pays to have them wrapped."
says = "The gift in a basket stays when its item is taken out."

[recommendation]
ending = 1
because = "Somebody who takes an item out of the basket expects not to pay for it in any way."
EOF
```

The owner is shown the recommendation only after they have answered, though the question's file, in
`.four-loops/questions/`, holds it in clear. While the question is open, the claim waits with it, and no longer fails
the check:

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## Write the answer down

Write the owner's sentence in `CONCEPT.proposed.md` once they have [answered](answer-a-question.md): from then on the claim is an
error again, until you follow the answer. Here they said that the basket has no gift. So mend the action that the sentence speaks of,
which now takes the gift away too:

```alloy
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift - b -> i
}
```

The new sentence is a claim as well:

```alloy
-- "A basket whose gift is taken out has no gift, until another is chosen."
assert NoGiftLeft {
  all pre, post: State, i: Item, b: Basket |
    take_out[pre, post, i, b] and pre.gift[b] = i implies no post.gift[b]
}
check NoGiftLeft for 3
```

Both hold now, and what is left awaits the owner's yes:

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

The count is larger than two, because it takes in the claims of the other concepts, and the checks that
[four-loops derives](../reference/claims.md#the-checks) by itself.

## Try a claim that holds

Spoil an action on purpose, and see the claim break: one that holds has said something only if it can. Do it in a copy
outside git, which needs the settings and the concept's folder. [The journal](find-out-whether-it-helps.md) of the project records
each claim that breaks as something that it found, and a trial would count there as one:

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

There, take `b -> i in pre.holds` out of `choose`, so that any item may be chosen, and run the check. The page of
concepts is not in the copy, so read what is said of the claims alone:

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

It breaks, as it should: the claim watches over that condition. Go back to the project, where nothing
has changed.

- **Had the claim held all the same**, it would have told you nothing about `choose`, and you
  would have looked for the sentence that needs the condition, or dropped the condition.
- **Choose the mistake that makes the sentence itself false.** That a claim breaks at one mistake does not show that it would at
  another: [what a claim is worth](../why/what-a-claim-is-worth.md) says what stays unseen.

## Claim what several concepts keep

`groceries` has another concept, *Later*, for the items that somebody sets aside to buy another day. Its entry says:

> What is brought back is as it was.

Is it so for an item that stood in a basket? *Later* cannot say. It knows which items wait in it, and nothing of
baskets. Nor can *Basket*, which knows nothing of what is set aside. The answer lies in the code that joins the two, in
`src/groceries/syncs/`, and that is where the sentence is claimed, in a file named `TIES.als`. An agent writes it, as it
writes a test: it is no proposal, and waits for nobody's yes.

*Later* has claims of its own, with a `State` that holds what is `waiting`, and the actions `set_aside` and `bring_back`. The
new file [opens them](../reference/claims.md#claims-across-concepts), and those of *Basket*, each by its folder with a
capital.

Begin with the code, and not with the entries. Read each function that passes something from one concept to the other,
and write a predicate that says what it does, with its name above. Say what it leaves alone too:

```alloy
-- What Basket and Later keep together, through the code of this folder.
open Basket as B
open Later as L

-- One item, as each of the two knows it.
one sig Same { item: L/Item one -> one B/Item }

-- `when_set_aside`, in item_set_aside.py, takes the item out of every basket.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds - B/Basket -> Same.item[i]
  post.gift = pre.gift - B/Basket -> Same.item[i]
}
-- `when_brought_back`, in item_brought_back.py, tells no basket.
pred returns[pre, post: B/State] {
  post.holds = pre.holds
  post.gift = pre.gift
}

-- "What is brought back is as it was."
-- Taken for granted of Basket, whose own claims try it: the gift in a basket is one of its own items.
assert AsItWas {
  all a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and leaves[a, b, i] and L/bring_back[y, z, i] and returns[b, c]
      implies c.holds = a.holds and c.gift = a.gift
}
check AsItWas for 3
```

`Same` says that the item of *Basket* and the item of *Later* are one thing. `B/sound[a]` begins from a moment
that *Basket* allows: it is the predicate of the claims above. Let Alloy try:

```console
$ four-loops check
...
error: claim: src/groceries/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
  a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
  B/State$2: holds B/Basket$0 -> B/Item$0, ...
  B/State$1: holds B/Basket$0 -> B/Item$1, ...
  ...
  Same$0: item L/Item$0 -> B/Item$2, L/Item$1 -> B/Item$1, L/Item$2 -> B/Item$0
  ...
  look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
...
```

As a story: Ada sets the chocolates aside by mistake, and brings them back a minute later. They wait no more, and her basket no longer
holds them.

Three things can be wrong, and here you look at them in another order than above:

1. **The file.** Does `when_set_aside` do what `leaves` says? A slip here is the likeliest, and the cheapest to mend.
2. **The code.** Here `when_set_aside` does take the item out, and `when_brought_back` puts it back nowhere. Each concept
   keeps its word, and the program does not. Write a test that shows it, then mend the code.
3. **The sentence.** Should the entry have promised less? That is for the owner to say, as a question about *Later*.

Say that the code is mended so that the baskets keep an item that is set aside, and pass over it while it waits. Then the
predicate says what the code does now:

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

The claim holds. As before, that says something only if it can break, and here it is easy to ask in the file itself:
tell the same story without `leaves`, and have Alloy find the promise broken.

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` leaves open what becomes of the baskets from `a` to `b`, and it finds the promise broken: the claim does look at
what `when_set_aside` does. Write another for `returns`. Had it found nothing, the check would have failed, and told you that no
promise needs this predicate. Whether the claim would notice one mistake of `when_set_aside` in particular is asked as
[above](#try-a-claim-that-holds), by spoiling `leaves` in a copy, which here holds `src/groceries/later` and `src/groceries/syncs` too.

Nothing compares the file with the code. Whoever changes `when_set_aside` changes `leaves` in the same commit, and Alloy tries
the claim again. Do not write such a file for a sentence that one concept keeps alone. And do not expect the most from
running it: most of what it finds, you find while you read the code to write it down.

## See also

- [The claims of a concept](../reference/claims.md): every form, and what each error says.
- [What a claim is worth](../why/what-a-claim-is-worth.md): what it does not prove.
