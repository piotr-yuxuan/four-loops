# Mend an import that crosses a wall

At the end of this guide `four-loops check` finds no import from one concept's folder into another's, and each thing that was
imported lies where it belongs. You need it when the check fails with a line `error: wall:`. When a note counts the imports that
*will* cross a wall, begin with [bring existing code under its concepts](bring-existing-code-under-its-concepts.md), which says when
to mend them.

The example is a small program that does the shopping, `groceries`. It has three concepts: *Basket*, what somebody is about to buy; *Order*, what they
bought and what paid for it; and *Pantry*, what is at home already. Each mending is shown in Python, and folded under it in Rust.
In Clojure the moves are the same, on what `:require` and `:import` name.

## See what crosses

Run the check. It names each import, and the two concepts:

```console
$ four-loops check
error: wall: src/groceries/basket/checkout.py:3: 2 imports cross the wall between basket and order: `groceries.order.orders`, src/groceries/basket/screen.py:3 `groceries.order.payment.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/groceries/pantry/shelves.py:3: `groceries.basket.item_id.item_id` crosses the wall between pantry and basket.
...
failed: 2 errors
```

Of each import, ask what it brings in:

```mermaid
flowchart TD
  I{"Does it make something happen there, when this happens here?"}
  I -->|"yes"| R["A reaction: a synchronization makes the call"]
  I -->|"no"| N{"Does it mean the same everywhere?"}
  N -->|"yes"| H["A name, a path or an identity, or what computes one: it moves to the shared folder"]
  N -->|"no"| M{"Do most functions of this concept need it?"}
  M -->|"no"| V["A value with a meaning: it stays, and a synchronization hands it over"]
  M -->|"yes"| O["Move nothing: the owner decides on the edge"]
```

In the example, `orders` is [a reaction](#a-reaction), `item_id` [a name](#a-name) and `Payment` [a value with a
meaning](#a-value-with-a-meaning). An import that stands in a test has [a section of its own](#a-test).

## A reaction

Move the call to a synchronization, a file that may import both concepts:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="The folders of Basket and Order may not import each other. A synchronization, paying_empties_it, lies in a folder of its own and may import both." src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

Here *Basket* places an order, and pays for it:

```python
# src/groceries/basket/checkout.py
from groceries.order import orders


def check_out(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

Say it in one sentence: *when an order is paid, the basket is emptied*. That sentence
belongs to neither concept. It gets a file of its own among the synchronizations, named after it. Leave
to *Basket* what it alone knows, what it shows and how it is emptied, and move the rest:

```python
# src/groceries/syncs/paying_empties_it.py
from groceries.basket.basket import Basket
from groceries.order import orders


def pay_for(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

`checkout.py` is gone from *Basket*. Whoever called `check_out`, the command line for instance, now calls `pay_for`.

<details><summary>A reaction in Rust</summary>

The import was `use crate::order::Order;`. *Basket* gives its items and what they come to, and the rest moves:

```rust
// src/syncs/paying_for_it.rs
use crate::basket::Basket;
use crate::order::Order;

pub fn pay_for(basket: &Basket, voucher: bool) -> Order {
    let mut order = Order::place(basket.items());
    order.pay(basket.pence(), voucher);
    order
}
```

Here `pay` takes the sum and whether there is a voucher, and *Order* decides what paid. If yours takes a `Payment`, choose it
in this file: `Payment::Voucher` where there is one, `Payment::Card` where there is none. If this is the first synchronization, declare it too: `mod syncs;` in the crate's root, and
`pub mod paying_for_it;` in `src/syncs/mod.rs`.

</details>

## A name

Move its file to the shared folder, and import it from there. *Pantry* keeps the identity of each item, and *Basket* had
written the function that computes it:

```python
# src/groceries/pantry/shelves.py
from groceries.basket.item_id import item_id
```

Does one need to know what a basket is, to understand it? No. The same item has the same identity,
whatever the shop calls it this week. So it is no more *Basket*'s than *Pantry*'s:

```console
$ git mv src/groceries/basket/item_id.py src/groceries/shared/item_id.py
```

```python
# src/groceries/pantry/shelves.py
from groceries.shared.item_id import item_id
```

Take care that nothing with a meaning slips in with it. If you would have to look in an entry to explain
a value, it is not for the shared folder.

<details><summary>A name in Rust</summary>

`use crate::basket::ItemId;` becomes, once the type is in `src/shared/item_id.rs`:

```rust
// src/pantry/mod.rs
use crate::shared::item_id::ItemId;
```

If it is the first file there, declare the two modules: `mod shared;` in the crate's root, and `pub mod item_id;` in
`src/shared/mod.rs`.

</details>

## A value with a meaning

Leave the value where it is. Have this concept ask for a plain text, a number or a list, and a synchronization hand it over.
*Basket* shows one line about the last order, with what paid for it:

```python
# src/groceries/basket/screen.py
from groceries.order.payment import Payment


def line(items: str, payment: Payment) -> str:
    return f"{items}: {payment.pence}p, by {payment.means}"
```

`Payment` means something: an order is paid by card or by voucher, and *Order* alone decides
which. In the shared folder, it would belong to nobody. Copied into *Basket* as a `CartTransaction`, it
would be a second answer to the same question. *Basket* uses its text alone, so it asks for that:

```python
# src/groceries/basket/screen.py
def line(items: str, paid: str) -> str:
    return f"{items}: {paid}"
```

```python
# src/groceries/syncs/last_order.py: the last order is shown with what paid for it.
from groceries.basket import screen
from groceries.order import orders


def last_order() -> str:
    order = orders.last()
    if order is None:
        return "Nothing has been bought yet."
    paid = f"{order.payment.pence}p, by {order.payment.means}" if order.payment else "not paid"
    return screen.line(", ".join(order.items), paid)
```

- **If one function or two need so much of the value that no plain text or number will do**, they are
  probably in the wrong folder. Move them whole into the synchronizations.
- **If most of the concept would have to move so**, no move of code mends that: see [the last
  case](#a-type-that-most-of-a-concept-takes).

<details><summary>A value with a meaning in Rust</summary>

`use crate::order::Payment;` goes in the same way. `line` takes `paid: &str`, and *Order*, which
knows its payments, says how each is written, by an `impl Display for Payment`:

```rust
// src/syncs/receipt.rs
use crate::basket::Basket;
use crate::order::Order;

pub fn receipt(basket: &Basket, order: &Order) -> String {
    let paid = order.payment.as_ref().map_or("not paid".to_string(), |payment| payment.to_string());
    basket.line(&paid)
}
```

</details>

## A test

Test code counts as any other. Ask what the test needs of the other concept:

- **A helper that knows no concept**, such as one that writes a scratch folder: move it to the shared folder, in Rust under
  `#[cfg(test)]`.
- **A value of the other concept, to try this one with**: since the mending above, this concept takes a plain text, a
  number or a list. Write that value in the test.
- **Both concepts at work**: then it tests what ties them. Move it to the project's `tests/` or, in Rust, to the foot of
  that synchronization's file.

## A type that most of a concept takes

Move nothing, and put the edge to the owner. *Basket* takes the `Payment` of an order in one function. Suppose that *Report* took it
in nine functions out of ten: handing over a text nine times would only hide that *Report* is about orders.

To see this, count the functions that name the type in what they take or give, and give the owner that count. The number of imports
does not tell, since one `use` may stand above seventeen lines that need it.

There are three ways out, and each changes what a concept means:

- **The two are one concept**, and their folders become one.
- **The type is what the first concept is about**, and the edge between them moves: the type, or the functions, change sides.
- **The first concept does its work on anything of a certain kind**, and its entry says so under *Generic over*. It then takes any
  such thing, and a synchronization gives it orders.

Never move a type with a meaning to the shared folder to be rid of the errors. The check would pass, and the concept that
owned it would be an entry without code.

## Check again

Run the check. In Python, run `four-loops page` before it where a new folder holds code, such as `shared/` with its first file: that
changes the walls' configuration, which the check notes until it is written again.

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

Commit that file with the code.

## See also

- [The walls between concepts](../reference/walls.md): which imports are read, and which are not.
- [How the parts work together](../why/how-the-parts-work-together.md): why reactions have a
  folder of their own.
