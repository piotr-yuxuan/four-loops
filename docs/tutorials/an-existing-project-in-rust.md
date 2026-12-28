# An existing project in Rust

At the end of this lesson you can find, in a program that exists already, an idea that goes by two names. You can say in a
few lines what it means, let a solver look for a gap in what you said, and move the code to where the idea now lives.
You learn it on a small program that works, and has begun to contradict itself.

four-loops keeps one short text for each idea of a program, which coding agents read before they write. There are [three
ways](../../README.md#choose-your-way) to use it, each of which holds the one before:

- **Words**: the texts alone. [Your first word](your-first-word.md) teaches this way, and is the shorter lesson.
- **Words and walls**: each idea has its folder too, and the check finds every import that leads from one into another.
  [A new project in Python](a-new-project-in-python.md) teaches it.
- **Words, walls and claims**: a solver also tries to break some sentences of the texts. **This lesson teaches this
  way.**

It takes about forty minutes. You need Rust, git and `four-loops`, with its Java and its Alloy ([install
four-loops](../how-to/install-four-loops.md)). You need to know a little Rust, and nothing of Alloy.

This is the way through it:

```mermaid
flowchart LR
  see["See a program<br/>contradict itself"] --> say["Say what its<br/>two ideas are"]
  say --> solve["Let a solver find<br/>a forgotten case"]
  solve --> decide["Decide it,<br/>and accept<br/>the texts"]
  decide --> move["Move the code<br/>under the texts"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for something that is left
out, or that differs on your machine. Where a file is shown, save it whole, under the path that stands above it. Seven
questions stand on the way: answer each of them for yourself before you open its answer, since the next step rests on it.

## The program

It is called `groceries`, and pays for your shopping. Begin in an empty folder of that name:

```console
$ mkdir groceries
$ cd groceries
```

A crate needs its manifest:

`Cargo.toml`:

```toml
[package]
name = "groceries"
version = "0.1.0"
edition = "2024"
```

The code is three files. The first one knows what an order is, and what paid for it:

`src/order.rs`:

```rust
//! What somebody bought, and what paid for it.

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    pub fn pay(&mut self, payment: Payment) {
        self.payment = Some(payment);
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(Payment::Card(120));
    assert_eq!(order.payment, Some(Payment::Card(120)));
}
```

The second one adds up the shopping and takes it to the checkout. A gift voucher pays for all of it:

`src/basket.rs`:

```rust
//! What somebody is about to buy, and the way to the checkout.

use crate::order::{Order, Payment};

/// One thing in the cart.
pub struct CartItemDto {
    pub name: String,
    pub pence: u32,
}

/// What came of the checkout.
pub struct TrolleyTotals {
    pub paid_by_voucher: bool,
    pub left_to_pay: u32,
}

/// Pays for what is named. A voucher pays for all of it.
pub fn check_out(names: &[String], voucher: bool) -> (Order, TrolleyTotals) {
    let mut cart = Vec::new();
    for name in names {
        let pence = price(name);
        cart.push(CartItemDto { name: name.clone(), pence });
    }
    let total = cart.iter().map(|item| item.pence).sum();
    let mut order = Order::place(cart.into_iter().map(|item| item.name).collect());
    let mut left_to_pay = total;
    if voucher {
        order.pay(Payment::Voucher(total));
        left_to_pay = 0;
    }
    order.pay(Payment::Card(total));
    (order, TrolleyTotals { paid_by_voucher: voucher, left_to_pay })
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}

/// The line that says what was in the basket, and what paid for it.
pub fn line(order: &Order) -> String {
    let paid = match &order.payment {
        Some(Payment::Card(pence)) => format!("{pence}p, by card"),
        Some(Payment::Voucher(pence)) => format!("{pence}p, by voucher"),
        None => "not paid".to_string(),
    };
    format!("Your {}: {paid}", order.items.join(" and "))
}
```

The third one is the command line:

`src/main.rs`:

```rust
mod basket;
mod order;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let (order, totals) = basket::check_out(&names, voucher);
    println!("{}", basket::line(&order));
    if totals.paid_by_voucher {
        println!("Trolley: paid by voucher, {}p left to pay", totals.left_to_pay);
    }
}
```

What the program makes stays out of git:

`.gitignore`:

```text
/target/
```

Now do some shopping. Somebody gave you a voucher, so use it:

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
```

Read the two lines again. The voucher left nothing to pay, and your card was charged all the same.

**Question 1.** The program compiles, and its test passes. The first line comes from the type `Payment`, the second from
the type `TrolleyTotals`. Which of the two types is wrong?

<details><summary>Answer</summary>

Neither, taken alone: each of them can say what paid for your shopping. The fault is that there are two. Each is filled
in by a line of its own, nothing holds the two lines together, and so one came to say *card* and the other *voucher*. If you
mend the line that is mistaken, the two can part again at the next change.

</details>

Put the program in git as it is, since this is where you start from:

```console
$ git init --quiet
$ git add .
$ git commit --quiet -m "Pay for the shopping"
```

## Give it what four-loops needs

```console
$ four-loops init rust
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
created: AGENTS.md
created: CLAUDE.md
...
created: four-loops.toml
...
```

`init` saw that the crate has code, so it only added files beside it: your three sources, your `Cargo.toml` and your
`.gitignore` are as you left them. Four of the new files matter today:

- `four-loops.toml` says that your concepts are to live below `src/`;
- `AGENTS.md` holds the page of concepts, which every agent reads when it starts. It names none yet;
- `CLAUDE.md` leads Claude Code to that page;
- `.claude/settings.json` lets an agent run the check, and refuses it the acts that are yours alone.

```console
$ git add .
$ git commit --quiet -m "Give the project four-loops"
$ four-loops check
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; nothing awaits the owner
```

The first line counts the *claims*, the sentences that a solver has tried to break. You will write one below. The second
speaks of the *walls*, which will stand between the ideas of the program and stop an import from one into another.

**Question 2.** The program still contradicts itself. Why does the check pass?

<details><summary>Answer</summary>

It holds the code to what you have said, and you have said nothing yet. No idea has a folder, so there is no wall, and no
sentence is stated, so there is nothing to break. four-loops does not look for contradictions in the code: to find the
ideas is for somebody who reads it, and that is the next step.

</details>

## Find the ideas

Read the three files once more, and ask of each what it does for you, not what it stores.

`basket.rs` holds what you are about to buy, and says what it comes to. That is one idea. Call it *Basket*, as the file does. Its code says
*cart* too, in `CartItemDto`, and *trolley*, in `TrolleyTotals`: three names, and nobody has said that they are one.

`order.rs` keeps what somebody bought, and what paid for it. That is a second one, *Order*. What paid for it is a
`Payment`.

Now look for the same question elsewhere: *what paid for this shopping?* `basket.rs` answers it too, in a type
of its own, `TrolleyTotals`, with `paid_by_voucher` and what is `left_to_pay`. So `Payment` and `TrolleyTotals` are **one idea under two names**
as well:

```mermaid
flowchart LR
  question["What paid for<br/>the shopping?"]
  question --> payment["<b>Payment</b><br/>in order.rs"]
  question --> totals["<b>TrolleyTotals</b><br/>in basket.rs"]
  payment --> card["<i>the card</i>"]
  totals --> voucher["<i>the voucher</i>"]
```

In a project of real size, you would do this with an agent: the skill `/concept-design`, which `init` has just
added, reads the code and asks you one small case at a time ([find a project's
concepts](../how-to/find-a-projects-concepts.md)).

## Say what they mean

Each idea now gets its *entry*, a file `CONCEPT.md` in a folder of its own. You are the owner of this project, so
you write it, in your own words. Here is the one for *Order*:

`src/order/CONCEPT.md`:

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): the order is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

The *operational principle* is a short story in which the idea does its work. Two other lines speak of what you have
just found: a *total* is to be called a payment, and nobody but *Order* decides what paid for an order.

The entry of *Basket* says the same thing from its own side, under *What it is not*, and does away with the two other names:

`src/basket/CONCEPT.md`:

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows each of them, and what they come to together.

## State

- The items in the basket, each with its price.

## Actions

- put (item): the basket holds this item too, at its price.

## Words to avoid

- cart: say basket
- trolley: say basket

## What it is not

A judgement of how the shopping is paid for: it says what the items come to, and no more.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
awaiting the owner: acceptance: Order was never accepted
...
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

The check reads both entries, and finds nothing wrong with their form. They *await the owner*: they count for
nothing until you accept them, and you are not going to do so yet. The two notes are about the code, which still lies
beside the new folders. It can wait.

## Try to break a sentence

The entry says: *An order is paid once.* It sounds true. Is it, if everybody does what the entry says and no more? That
question can be put to a solver, Alloy. You state the actions, then the sentence, and Alloy looks for a case in which
the actions are followed and the sentence is false. A sentence stated so is called a **claim**.

An agent usually writes this file. Today, put it beside the entry yourself, then read it from top to bottom:

`src/order/CONCEPT.als`:

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

- Each `sig` is a kind of thing: orders, payments, of which there are two, and moments, called `State`. At a moment,
  each order has at most one payment, which is what `lone` says.
- Each `pred` is an action of the entry, told by what is true before it and after it. To *pay* for an order, it must have
  been placed. Afterwards the same orders are placed, and `++` puts this payment in the place of the one that the order
  had, if it had one.
- The `assert` is the sentence: whatever the step, an order that had a payment before it has the same one after it.
- The last line asks for a case that breaks it, among all those with at most two of each kind of thing.

**Question 3.** Will Alloy find a case? Look at the first line of `pay`, which says when an order can be paid, and at
its last line, which says what is then different.

<details><summary>Answer</summary>

It will. To be paid, an order must have been placed, and nothing more is asked of it. An order that is paid was placed
too, so it can be paid a second time, and `++` then puts the new payment in the place of the old one.

</details>

```console
$ four-loops check
...
error: claim: src/order/CONCEPT.als:27: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$0
  State$0: placed Order$0; payment Order$0 -> Voucher$0
  State$1: placed Order$0; payment Order$0 -> Card$0
  Order$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
claims: 8 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
failed: 1 error; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

The sentence breaks. Read the case as a story. `Order$0` is some order, and `State$0` and `State$1` are two moments that
follow each other:

```mermaid
flowchart LR
  subgraph before["State$0, the moment before"]
    first["Order$0<br/>paid by <b>voucher</b>"]
  end
  subgraph after["State$1, the moment after"]
    second["Order$0<br/>paid by <b>card</b>"]
  end
  first -->|"pay,<br/>a second time"| second
```

Nothing in the entry forbids a second payment: the action says that *the order is paid*, and not what happens to an order that is
paid already. (The other eight checks are some that four-loops [makes by itself](../reference/claims.md#the-checks).)

**Question 4.** Alloy has never read your code: it found this gap in your words. Where in `basket.rs` does the very
same story happen?

<details><summary>Answer</summary>

In `check_out`. With a voucher it pays for the order, goes on and, at the end, pays for the same order by card. That second `pay` is why
your card was charged. The mistake came into the code through the hole in the definition.

</details>

## Put it to the owner

What should happen to the second payment? Neither Alloy nor an agent can tell, because both ways make sense. It is a
decision about meaning, so it goes to the owner as a *question*: one small case, with two endings to choose from.

An agent would write it. Do so in its place, then you will change chairs:

`question.toml`:

```toml
case = """
You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping."""

[[ending]]
happens = "The voucher did. Your card is refused, since the order is paid."
says = "An order is paid once, and what comes after is refused."

[[ending]]
happens = "Your card did. The last payment counts."
says = "An order may be paid again, and its last payment counts."

[recommendation]
ending = 1
because = "Whoever gives a voucher does not expect to pay as well."
```

Ask it under a name of a few words, with the command that the error gave:

```console
$ four-loops question ask voucher-then-card --claim order.PaidOnce < question.toml
asked, in .four-loops/questions/voucher-then-card.toml
The owner answers with `cd '.../groceries' && four-loops question answer voucher-then-card`
$ rm question.toml
```

The question is kept in the project from now on, so the file that you wrote has served.

Now you are the owner again. The next command stops and waits for you. Read the case, type `1` and a few words on why,
then, when it asks once more, press Enter to keep your answer:

```console
$ four-loops question answer voucher-then-card
About Order, from claim PaidOnce, asked on ....

You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping.

1. The voucher did. Your card is refused, since the order is paid.
   The entry would then say: "An order is paid once, and what comes after is refused."

2. Your card did. The last payment counts.
   The entry would then say: "An order may be paid again, and its last payment counts."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, nobody pays twice

Your answer is kept. The recommendation was 1: Whoever gives a voucher does not expect to pay as well.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
...
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An order is paid once, and what comes after is refused.

`four-loops check` keeps a note until an entry holds it.
```

The recommendation was shown only after you had chosen, so that the choice was yours. You have now decided, and
given your reason for, a case that the code had settled by accident.

**Question 5.** If you ran `four-loops check` at this moment, would the claim hold?

<details><summary>Answer</summary>

No, it would break as before. Your answer says which sentence is to be written, and changes no text. The entry still holds
the old sentence, and its action *pay* still takes an order that is paid.

</details>

## Follow the answer

From a claim that breaks to a meaning that everybody works from, you speak twice: once to choose, and once to accept.

```mermaid
flowchart LR
  breaks["A claim<br/>breaks"] -->|"an agent<br/>asks"| question["A question:<br/>one case,<br/>two endings"]
  question -->|"<b>you<br/>choose</b>"| text["New text for<br/>the entry and<br/>its claims"]
  text -->|"<b>you<br/>accept</b>"| meaning["The meaning<br/>that every<br/>agent reads"]
```

The new text comes next. An agent would now propose it beside the entry, in a file `CONCEPT.proposed.md`, since it may not
touch the entry itself. You may, and you have not accepted this one yet, so change it directly. Two sentences differ: the
last one of the operational principle, which is now the one that you chose, and the action *pay*, which speaks of
*an order that waits*.

`src/order/CONCEPT.md`:

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once, and what comes after is refused.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): an order that waits is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

The claims follow. The first line of *pay* gains `and no pre.payment[o]`, which says that this order has no payment
yet, and the comment above the assertion quotes the new sentence:

`src/order/CONCEPT.als`:

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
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
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once, and what comes after is refused."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

```console
$ four-loops check
...
claims: 9 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

The definition now says what happens in the case that was missing. Alloy looks for a way round it, and finds none among
the cases that it tries.

**Question 6.** Nine of nine checks passed. Does the *program* now charge you only once?

<details><summary>Answer</summary>

No. You changed two texts and no code: `basket.rs` still pays for its order twice. A claim that holds says that your
sentences agree with each other, in small cases, and nothing of the program ([what a claim is
worth](../why/what-a-claim-is-worth.md)). To bring the code under the words is the second half of this lesson.

</details>

## Accept the two entries

Everything so far was a draft. Now make it the meaning of this project. The command shows each concept whole, one
after the other, and waits for your `yes`. Only you can give it: the command refuses to run without a terminal, and
the settings that `init` wrote refuse it to agents ([why only you accept a meaning](../why/why-only-you-accept.md)).

```console
$ four-loops accept

Basket, in src/basket/ (1 of 2)

It has no claims.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing. Ctrl-D stops here, and keeps what you accepted.
> yes
Accepted: Basket.

Order, in src/order/ (2 of 2)

As it stands, its claims hold: no case was found against them. They quote 1 of its sentences.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes, an order is paid once
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '.../groceries' add -- '.four-loops/accepted/basket.toml' ...
```

The line at the end commits what you have just accepted, and nothing else that you might be working on. Here there is
nothing else, so the usual commands do the same:

```console
$ git add .
$ git commit --quiet -m "Accept Basket and Order"
```

Accepting also wrote what is made from the entries. Look at the page that every agent now reads:

```console
$ grep '^- \*\*' AGENTS.md
- **Basket** (`src/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket). Done only there: deciding what somebody is about to pay for.
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: total (say payment), transaction (say payment). Done only there: deciding what paid for an order.
```

An agent that is asked to add a third way to pay is now told, before it begins, that an order says what paid for it,
and that nothing else does.

## Move the code of Order

The words are settled. The code comes next, one concept at a time. The notes of the check told you where to begin:
none of the imports of `order.rs` will cross a wall, and two of `basket.rs` will. So *Order* goes first. In Rust,
`src/order.rs` and `src/order/mod.rs` are the same module, and nothing else has to change:

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
$ git add .
$ git commit --quiet -m "Move the code of Order into its folder"
```

The program works as before, contradiction included, with one of its two ideas in its place.

## Move the code of Basket

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 1 file in no concept's folder: src/main.rs
failed: 1 error
```

These are the two imports that the note had promised. No concept's folder may import another's: that is the *wall*.
It has just stopped the very line by which *Basket* decided what paid for an order, although the entry of *Order* says
that this is done there and nowhere else.

**Question 7.** The quickest way to silence this error is to give `basket/` a type of its own that says what paid,
and to import nothing. What would the check say then, and what would you have?

<details><summary>Answer</summary>

It would pass, since no import would cross a wall. And you would have `TrolleyTotals` once more: one idea under two names,
which is where you began. That is why the message ends with *Do not copy the type*. A wall sees imports alone: against a
second type, you have the words that agents read.

</details>

So *Basket* keeps what it alone knows, which items it holds and what they come to, and speaks of payments no
more. `TrolleyTotals` is gone, and `CartItemDto` with it. What is left is a basket, and is called one:

`src/basket/mod.rs`:

```rust
//! What somebody is about to buy.

/// The items that somebody is about to buy, each with its price in pence.
pub struct Basket(Vec<(String, u32)>);

impl Basket {
    /// A basket with everything that is named.
    pub fn of(names: &[String]) -> Basket {
        Basket(names.iter().map(|name| (name.clone(), price(name))).collect())
    }

    pub fn items(&self) -> Vec<String> {
        self.0.iter().map(|(name, _)| name.clone()).collect()
    }

    /// What the items come to together.
    pub fn pence(&self) -> u32 {
        self.0.iter().map(|(_, pence)| pence).sum()
    }

    /// The line that says what was in the basket, and what paid for it.
    pub fn line(&self, paid: &str) -> String {
        format!("Your {}: {paid}", self.items().join(" and "))
    }
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}
```

*Order* does what its entry says. `pay` decides what pays, and it refuses an order that is
paid. *Order* also says how its payments are written. The new test is your answer to the question:

`src/order/mod.rs`:

```rust
//! What somebody bought, and what paid for it.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

impl fmt::Display for Payment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Payment::Card(pence) => write!(f, "{pence}p, by card"),
            Payment::Voucher(pence) => write!(f, "{pence}p, by voucher"),
        }
    }
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    /// Pays for the order: by voucher where there is one, by card where there is none.
    pub fn pay(&mut self, pence: u32, voucher: bool) {
        assert!(self.payment.is_none(), "an order is paid once: {}", self.items.join(", "));
        self.payment = Some(match voucher {
            true => Payment::Voucher(pence),
            false => Payment::Card(pence),
        });
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(120, true);
    assert_eq!(order.payment.unwrap().to_string(), "120p, by voucher");
}

#[test]
#[should_panic(expected = "an order is paid once")]
fn what_comes_after_a_payment_is_refused() {
    let mut order = Order::place(vec!["milk".to_string()]);
    order.pay(120, true);
    order.pay(120, false);
}
```

Neither knows the other now. What joins them is a sentence that belongs to neither: *when somebody pays for their basket, an
order is placed for what it holds*. Such a reaction of one concept to another is a *synchronization*. It has a file of its own
in `src/syncs/`, the one folder that may import every concept:

`src/syncs/paying_for_it.rs`:

```rust
//! When somebody pays for their basket, an order is placed for what it holds.

use crate::basket::Basket;
use crate::order::Order;

pub fn pay_for(basket: &Basket, voucher: bool) -> Order {
    let mut order = Order::place(basket.items());
    order.pay(basket.pence(), voucher);
    order
}
```

A second one hands the payment over to the line that is shown:

`src/syncs/receipt.rs`:

```rust
//! The receipt shows the basket with what paid for its order.

use crate::basket::Basket;
use crate::order::Order;

pub fn receipt(basket: &Basket, order: &Order) -> String {
    let paid = order
        .payment
        .as_ref()
        .map_or("not paid".to_string(), |payment| payment.to_string());
    basket.line(&paid)
}
```

`src/syncs/mod.rs`:

```rust
//! What happens in one concept because of another, one file for each such reaction.

pub mod paying_for_it;
pub mod receipt;
```

The command line calls the two, and has nothing left to add:

`src/main.rs`:

```rust
mod basket;
mod order;
mod syncs;

use basket::Basket;
use syncs::paying_for_it::pay_for;
use syncs::receipt::receipt;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let basket = Basket::of(&names);
    let order = pay_for(&basket, voucher);
    println!("{}", receipt(&basket, &order));
}
```

Buy the same things again:

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by voucher
$ cargo test --quiet
...
test result: ok. 2 passed; 0 failed; ...
...
$ four-loops check
claims: 9 of 9 checks passed
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

One line, and it is true. The file in no concept's folder is `main.rs`, which belongs to none. This is where
everything now lies:

```mermaid
flowchart TB
  main["src/main.rs"] --> syncs
  syncs["<b>src/syncs/</b><br/>paying_for_it.rs<br/>receipt.rs"]
  basket["<b>src/basket/</b><br/>what somebody is<br/>about to buy"]
  wall[["the wall:<br/>no import,<br/>either way"]]
  order["<b>src/order/</b><br/>what paid<br/>for it"]
  syncs --> basket
  syncs ~~~ wall
  syncs --> order
```

Each arrow is an import. The next way to pay, by gift card say, is written in `src/order/`, and there is no second place to forget.

```console
$ git add .
$ git commit --quiet -m "Let the order alone say what paid for it"
$ git log --format=%s
Let the order alone say what paid for it
Move the code of Order into its folder
Accept Basket and Order
Give the project four-loops
Pay for the shopping
```

## What you can do now

- Find one idea under two names, by asking of each type which question it answers.
- Say what an idea means in an entry, and state one of its sentences so that a solver can try to break it.
- Read the case that breaks a sentence as a story of two moments, and decide what should happen.
- Say what a claim that holds is worth: it speaks of your words, and not of your code.
- Bring code under its words one idea at a time, in a program that goes on working at each step.

## Where to go from here

- In your own project, start with a sitting: [find a project's concepts](../how-to/find-a-projects-concepts.md).
- Then [bring its code under them](../how-to/bring-existing-code-under-its-concepts.md), one at a time, over as many
  days as you like.
- When a wall stops an import, [mend it](../how-to/mend-an-import-that-crosses-a-wall.md).
- When a sentence deserves a claim, [state it](../how-to/state-a-claim.md).
- Why all this comes before the code: [One idea, one name](../why/one-idea-one-name.md).
