# What a claim is worth

**A claim is worth the case that would break it.** It is a sentence of an entry, stated a second time in [Alloy](https://alloytools.org), so that a program can
look for a world in which the sentence is false. While it holds, no small world contradicts that sentence, given the actions as they were
written down. It says nothing of your code. How to write one is for [the reference](../reference/claims.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="The sentence is: an order is paid once. The case: at one moment Order$2 is paid by card; it is paid a second time, and at the next moment the same order is paid by voucher. Nothing forbids it." src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## A sentence that could be false

*Order* settles what somebody buys and what they paid for it. Its entry says *An order is paid once*, and gives two actions: an order is placed, and an order is
paid, by card or by voucher. If nothing prevents an order from being paid a second time, the sentence is a wish. A careful reader might notice. Alloy
looks for the case.

To ask, one writes what the concept keeps in mind, and what each action does to it:

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
```

- **`sig` means "there are things of this kind".** A `State` is one moment: the orders that were placed and, for each, at most one payment (`lone`).
- **An action compares two moments.** The first line of `pay` says when it can happen: the order was placed, and has no payment yet. The second says what is
  then different.

The sentence is one more line, under the words that it states. `step` stands for either action:

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

In English: whichever action takes us from one moment to the next, an order that had a payment still has the same one.

## The three answers

### "Here is one"

Take the words `and no pre.payment[o]` out of `pay`, as somebody might forget to write them, and Alloy answers with a case:

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **This answer is certain.** Follow `Order$2`: at the first moment it is paid by card, and at the next the same order is paid by voucher. You can check it by hand.
- **It says that two of your texts cannot both stand**: the sentence says too much, or the actions say too little. Which one is a matter of meaning, so it
  becomes a question to you.

### "There is none, up to four"

- **This answer is certain too, for worlds of that size**, which is called the **scope**. It is no proof for larger ones.
- **Too small a scope tests nothing.** Leave the mistake in, and ask `check PaidOnce for 1`: the claim holds, since one moment has no before and after.
- **Most faults of this kind show in very small worlds.** That is a belief with good evidence, not a law: on Java data structures, cases of up to size three
  caught 91% of the faults planted in one structure, and 61% in another ([Marinov and others](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)).

So give a claim room for its story, and one or two things more. A larger scope [soon costs a great deal of time](why-alloy-is-slow-or-fast.md).

### "I have not finished"

The question was too hard for the time that it was given. `check` says `undecided` and exits with a status of its own: neither a pass nor a fault.

## Stated to be broken, not to be obeyed

One can also state a sentence as a `fact`, a rule that every world must obey. It looks stronger, and it hides the fault: with the mistake still in
`pay`, Alloy leaves out every world in which the mistake would show, as it was told to.

- **A rule tells the solver what to believe. A claim asks it what follows.** This is why four-loops speaks of claims.
- **A claim that nothing could break says nothing.** One that repeats an action's own condition holds whatever the entry means.
- **Try each one**: spoil an action on purpose, [in a copy](../how-to/state-a-claim.md#try-a-claim-that-holds), and see the claim break.

A claim that breaks is good news: it found, before any code was built on it, the place where two of your sentences cannot both be true.

## What four-loops asks without being told

You choose which sentences to state. Four other questions can be put to any set of definitions, and four-loops puts them by itself.

| Question | What a failure means | Example |
|---|---|---|
| Is it **consistent**? | no world satisfies every fact, so that every claim holds for want of a case | one fact says that some order is never paid, another that every order is |
| Is each thing **possible**, and each action? | what can never happen makes every claim about it hold for nothing | `pay` asks for an order that has a payment and has none |
| Are two things **distinct**? | one idea has been defined twice | the orders that are *paid* and the orders that are *settled* |
| Is each **independent**? | what is stored twice can one day disagree | `State` keeps `closed`, which a fact ties to `payment` |

- **The last two see less in claims about two moments.**
  *Distinct* compares nothing that takes a moment, such as `fun paid[s: State]: set Order`. *Independent* sees what a fact fixes, and not what the actions keep.
  Where you suspect one idea under two names, state that they are the same, and hope that it breaks:

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **Both compare what the file says, and not what its words mean.**

- **A failure is confirmed before it is told**, with five things of each kind in place of three, since a small world may lack what it needs.

## What it cannot see

- **Whether the Alloy says what the sentence says.**
  `check` verifies that the quotation stands in the entry, word for word, and not that the formula under it means the same: a claim may hold and ask little.
  So it should be read once by somebody who tries to break it by hand.
- **Whether the sentence is what you meant.** A definition that is clear, consistent and wrong passes everything.
- **One idea under two names in two entries.** Nothing compares *Basket* with another entry, *Cart* say, which, in other words, describes the same thing.
- **The code.** The code may charge an order five times while every claim holds. A counterexample is often a good test to write.
  The claims [across concepts](../reference/claims.md#claims-across-concepts), in `TIES.als`, come nearer: they say what the code that joins the concepts does, and ask whether a sentence survives it. But somebody
  wrote down what that code does. Where they misread it, or where it has changed since, the claim holds and the program does not.
- **A long history.** A claim knows two moments, or the few that a story names. It cannot say *sooner or later*, and four-loops refuses the operators of time.

## When a sentence deserves a claim

A concept need not have any. A sentence deserves one when three things are true:

1. it could be false;
2. something would go wrong if it were;
3. somebody might one day change it without noticing.

**Half of the worth comes before the solver runs.** To write `pay`, somebody had to decide whether an order that was never placed can be paid, and what
becomes of its first payment. Plain words let one step over such questions.

**It adds to reading and does not replace it.** People who read ordinary texts, each with one contradiction planted in it, noticed 36% of them
([ContraDoc](https://arxiv.org/abs/2311.09182)).

## Why Alloy

The alternatives answer other questions:

- **A reasoner over an ontology**, such as those for OWL 2, has no limit of size, but no natural way to state an action.
- **A proof assistant**, such as Lean, gives a proof that holds at every size, but somebody must find it, and a search that finds none does not say that the
  sentence is false.

Alloy searches by itself, and answers with a case. For a tool whose purpose is to bring you a decision that you can take, the case matters more than the proof.
The limit of size is the price.
