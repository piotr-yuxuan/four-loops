# The claims of a concept

`CONCEPT.als` states sentences of the entry so that Alloy 6.2 can try to break them. A claim that breaks
shows a case that the entry allows and that nobody had thought of: that case is what you are after. Write
`CONCEPT.proposed.als`; `four-loops check` runs it and says what breaks.

Claim what could be false: of the operational principle, of what is true at every moment, of what an action
may do. Two to five claims serve a concept. Its purpose and its words need none, and a concept without such a
sentence has no claims.

## The pattern

One file for each concept, which opens no other concept's file: [`TIES.als`](#what-several-concepts-keep) alone does. These are
the claims of the entry *Order*, of [criteria.md](criteria.md):

```alloy
-- Order: the sentences of its entry, each stated so that it can break.

-- What the entry speaks of. An item is an identity: nothing depends on what it is.
sig Item {}
abstract sig Payment {}
one sig Card, Cash, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment: the entry's State, as far as a claim needs it.
sig State { placed: set Order, payment: Order -> lone Payment }

-- One predicate for each action: when it can happen, then every field of State after it.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Any action of the concept, each in parentheses of its own.
pred step[pre, post: State] {
  (some o: Order | place[pre, post, o]) or
  (some o: Order, p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4

-- "After an order is placed and paid for, whoever asks later is told what was paid for it"
assert ToldLater {
  all a, b, c: State, o: Order, p: Payment |
    pay[a, b, o, p] and step[b, c] implies c.payment[o] = p
}
check ToldLater for 4

-- "After an order is placed and paid for, whoever asks later is told what was paid for it"
run Story {
  some disj a, b, c: State, o: Order |
    no a.placed and no a.payment and place[a, b, o] and pay[b, c, o, Voucher] and c.payment[o] = Voucher
} for 4
```

- **The sentence** stands in double quotes in the comment right above its assertion or its `run`: one sentence
  for one claim, word for word as in the entry. Quote no more than the claim asks: a part of the sentence will do.
  No other double quotes in that comment.
  A claim that every `step` keeps `sound` quotes one too: the sentence of the entry's *State* that `sound` restates.
- **Every assertion has its `check`**: without one it was never asked.
- **There is no time**: a moment is an atom of `State`, and an action relates two of them.
- **The operational principle takes two commands**: a `run`, which shows that the story can happen from nothing
  and what is true at its end, and a `check`, which says that it always ends so.

## How to state a sentence

| The sentence says | State it as |
|---|---|
| what stays so: "an order is paid once" | over `step`: what was so before any action is so after it |
| what is true at every moment: "the gift in a basket is one of its own items" | a predicate `sound` of one moment, which every `step` keeps |
| what two actions come to: "what is brought back is as it was" | over three moments: `set_aside[a, b, i] and bring_back[b, c, i] implies c.place[i] = a.place[i]` |
| who alone may do it: "only the owner accepts" | `step` with the person as a parameter: whoever else acts leaves it as it was |
| who else may do it: "an agent may propose" | a `run` in which they do it: a claim that all are treated alike holds where all are refused |
| which of several it is: "the first of `voucher`, `points`, `card` is charged" | the very value, worked out from the fields: a claim that their order does not matter holds where the last is charged |

## Try each claim

A claim that holds has said something only if it can break. Spoil one line of an action, and see whether the check
breaks. Do it in a copy outside git, never in the project: the journal of the project records each claim that breaks, as
if it had found something, and the owner reads there whether claims help them.

```sh
copy="$(mktemp -d)"
tar -cf - four-loops.toml src/order | tar -xf - -C "$copy"   # the settings, and the concept's folder
echo "$copy"
```

For [a tie](#what-several-concepts-keep), copy the folder of the synchronizations too, and each concept that `TIES.als` opens.
Edit `CONCEPT.proposed.als` there, and run `(cd <the copy> && four-loops check)`. Read its lines `claim:` alone: the page is not
in the copy. Spoil one line at a time, from the text as it was. In *Order*:

| Spoil | What breaks |
|---|---|
| `pay` without `no pre.payment[o]` | PaidOnce and ToldLater |
| `pay` with `post.payment = pre.payment` | ToldLater, and Story finds nothing; PaidOnce still holds |
| `place` without its line on `payment` | PaidOnce and ToldLater |
| `pay` without `o in pre.placed` | nothing |

The last line says that no claim needs that condition: claim the sentence that it serves, or drop it.

A claim that breaks somewhere may still hold while its sentence is false. So go through the sentences too: for each one
quoted, spoil the actions as somebody might build them by mistake, so that the sentence is false. Where every check still
passes, state a stronger claim, or quote only what the claim asks. A stronger claim that breaks on the text as it stands is
what you are after. Once is enough: whoever goes on looking nearly always finds another mistake that passes.

## When a claim breaks

Tell the counterexample as a story in the entry's words, then judge the story, not the Alloy.

- **The story needs something that the entry forbids, or an action does what nobody meant**: the mistake is
  yours. Mend the claims.
- **It begins at a moment that no story could reach**: say what is true at every moment in `sound`, claim that
  each `step` keeps it, and take `sound[pre]` as given.
- **By the entry as it is written, it can happen**: the entry is at odds with itself, or silent. It is a
  question to the owner, and the counterexample is its case. Give that half of the sentence a claim of its own:
  while a claim breaks, it notices nothing else.

Never make a claim pass by a fact, a smaller scope, a weaker sentence or one more condition on an action,
unless the entry says that condition. This one breaks, and is the owner's:

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

sig State { holds: Basket -> Item, gift: Basket -> lone Item }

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
pred step[pre, post: State] {
  (some i: Item, b: Basket | put[pre, post, i, b]) or
  (some i: Item, b: Basket | take_out[pre, post, i, b]) or
  (some i: Item, b: Basket | choose[pre, post, i, b])
}

-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 4
```

- *What the counterexample says*: an item is its basket's gift; `take_out` takes it out; the basket still has it as
  its gift.
- *The case*: Ada puts a candle and a card in her basket, and chooses the candle as the gift to be wrapped. On Friday
  she takes the candle out. What is wrapped when she goes to the checkout? One ending: nothing, until she chooses
  another gift. The other: the candle, though she is no longer buying it.
- *If the owner chooses the first*: the entry gains "A basket whose gift is taken out has no gift, until another is
  chosen", and the last line of `take_out` becomes `post.gift = pre.gift - b -> i`. The claim then holds.

To find the case that parts two readings of one sentence, write each as a predicate of a moment and claim that
they agree: the counterexample is the case. Take that claim out once the owner has answered.

## What several concepts keep

A sentence may hang on the code that joins its concept to others, in the folder of the synchronizations. Claim it there, in the
one file `TIES.als`, which opens the claims of each concept by its folder with a capital, `-` written `_`. It is yours, as tests
are: no proposal. Read each function that hands something over, and ask what it leaves out: most faults show then, before
Alloy runs. Write no such file for a sentence that one concept keeps alone, or where a test of one call says as much.

```alloy
open Order as O
open Receipt as R

-- One order, as each concept knows it.
one sig Same { of: R/Entry one -> one O/Order }

-- `when_order_paid`, in syncs/order_paid.py: `if payment is CARD: receipt.prepare(order)`, and else nothing.
pred paid[pre, post: R/State, o: O/Order, p: O/Payment] {
  p = O/Card implies R/prepare[pre, post, Same.of.o] else post.to_send = pre.to_send
}

-- "What was paid for in money has a receipt to send until somebody has sent it."
assert AllReceipted {
  all a, b: O/State, x, y: R/State, o: O/Order, p: O/Payment - O/Voucher |
    (O/pay[a, b, o, p] and paid[x, y, o, p]) implies Same.of.o in y.to_send
}
check AllReceipted for 4
-- Without `paid`, it breaks.
run WithoutPaid {
  some a, b: O/State, y: R/State, o: O/Order | O/pay[a, b, o, O/Card] and Same.of.o not in y.to_send
} for 4
```

- **One predicate for each thing handed over**, a *tie*, under its function and file. Say what that code does, with its conditions
  and what it leaves alone, never what an entry wishes: `p != O/Voucher` would hide that nobody gets a receipt for cash.
- **Where an action asks what no code does**, as `O/pay` that the order is not paid, there is a fault, and no claim shows it.
- **`Same` pairs what the code pairs, as strictly**: a looser pairing gives cases that cannot happen. What the code remembers
  from one call to the next is a field of a `sig` of yours.
- **What you take for granted of a concept** is a predicate under the sentence of its entry; above a claim, quote only its own.
- **For each tie, a `run` without it**, what it changes left free, in which a promise breaks. Then [spoil](#try-each-claim) the tie.
- **When a claim breaks**, look for your own slip first. Else the code is wrong: show it with a test on the program, and leave
  the tie as it is until the code is mended. Change the tie with the code: nothing else compares them.

## What the check asks of the file itself

Beside your claims, `four-loops check` asks four questions of the file. An error among them is yours to mend.

- *Consistent*: some world satisfies it.
- *Not vacuous*: each thing, each field and each action can be there. An action that never happens makes every
  claim about it hold.
- *Distinct*: no two fields are always equal; else one idea has two names.
- *Independent*: no field follows from the others. One that does is a function, `fun`, and not a field.

## What Alloy punishes

| You write | What happens | Write |
|---|---|---|
| one of Alloy's own words as a name, such as a field `since` or an action `open`: `Int`, `String`, `abstract`, `after`, `all`, `always`, `and`, `as`, `assert`, `before`, `but`, `check`, `disj`, `else`, `enum`, `eventually`, `exactly`, `expect`, `extends`, `fact`, `for`, `fun`, `historically`, `iden`, `iff`, `implies`, `in`, `int`, `let`, `lone`, `module`, `no`, `none`, `not`, `once`, `one`, `open`, `or`, `pred`, `private`, `releases`, `run`, `seq`, `set`, `sig`, `since`, `some`, `steps`, `sum`, `this`, `triggered`, `univ`, `until`, `var` | "`since` is a word that Alloy keeps for itself" | `pre`, `post`; a longer name, such as `open_shop` |
| `s'` as a name | "possible tokens that can appear here": the prime is Alloy's too | `post` |
| `var`, a prime, `always`, `after`, `;` | an error of `four-loops check`: claims have no time | an action over two moments |
| an action that says nothing of one field | that field may become anything, and claims break for no reason | a line for each field of `State`, such as `post.payment = pre.payment` |
| `pre.payment + o -> p`, when the field is `lone` | a second payment becomes impossible instead of wrong, so the claim holds for nothing | `++`, which replaces |
| a claim that repeats a condition of its own action | it holds whatever the entry means | what follows, over `step` |
| a claim that calls the `fun` or the `pred` with which its action decides | where that one is wrong, both are, and the claim holds | what the sentence says, from the fields alone |
| a `fact` for what the actions should keep | nothing can break it any more | `sound`; keep a `fact` for what no action can change, such as "two items with the same barcode are one" |
| `pre.payment[o] in Card` | true also when `o` has no payment | `pre.payment[o] = Card` |
| `some o: Order \| ... or some i: Item \| ...` | where there is no order, the second half is never tried | parentheses round each part |
| a parameter with the name of a field | "This cannot be a legal relational join" | another name |
| `some missing: set Item \| ...`, for an action that takes a set of things | "higher-order quantification that could not be skolemized", and no claim is checked | a signature that holds the set, `sig Crate { missing: set Item }`, and `some c: Crate \| ...` |
| a story of five moments `for 4` | it finds nothing: moments count too | `for 4 but 5 State` |
| `pre.gift ++ b -> found`, when `found` may be empty | nothing is replaced, and `b` keeps what it had | `pre.gift - b -> Item + b -> found` |
| `one sig Now { at: one Moment }`, and a `check` with `0 Moment` in its scope | no world is left, so the claim holds for nothing | one of each at least, or `lone sig` |
| `#s.holds > 7` | never true: numbers go from -8 to 7 | `some`, `lone`, or sets compared |
| `a or b implies c` | it is read as `a or (b implies c)`, so that the claim holds for nothing wherever `a` does | `(a or b) implies c` |
| a parameter with a narrower bound, such as `who: Owner` in `pred accept[...]` | the bound is not enforced: whoever calls `accept` with another person is not stopped | the condition in the body, `who = Owner` |
| a claim that takes an action's name for what was done, such as `step[a, b] implies accept[a, b, who, i]` | it cannot tell an action from another with the same effect | what differs between the two moments |
