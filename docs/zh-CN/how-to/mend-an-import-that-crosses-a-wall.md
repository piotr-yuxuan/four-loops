# 修复穿墙的导入

照此做完，`four-loops check` 便再也找不到从一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的文件夹到另一个的导入，曾经导入的每样东西，也都各归其位。检查<sup>[📚](../lexicon.md#检查 "check")</sup>失败，并有一行 `error: wall:` 时，用得着本篇。若是一条附注在数*将会*穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的导入，请从[把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)开始，那里说明何时修复它们。

示例是一个不大的程序，替人买菜，名叫 `groceries`。它有三个概念：*Basket*（购物篮），某人正打算买的东西；*Order*（订单），买了什么、用什么付的款；*Pantry*（储藏柜），家里已有的东西。每种修复都以 Python 示范，Rust 的写法折叠在下面。在 Clojure 里，搬法相同，改的是 `:require` 和 `:import` 所指名的。

## 看看什么穿了墙

运行检查。它点出每个导入，以及牵涉的两个概念：

```console
$ four-loops check
error: wall: src/groceries/basket/checkout.py:3: 2 imports cross the wall between basket and order: `groceries.order.orders`, src/groceries/basket/screen.py:3 `groceries.order.payment.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/groceries/pantry/shelves.py:3: `groceries.basket.item_id.item_id` crosses the wall between pantry and basket.
...
failed: 2 errors
```

对每个导入，问它带进来的是什么：

```mermaid
flowchart TD
  I{"这里发生此事时，它会让那里发生什么吗？"}
  I -->|"会"| R["反应：由同步来调用"]
  I -->|"不会"| N{"它在哪里都是同一个意思吗？"}
  N -->|"是"| H["名字、路径或标识，或者计算它们的东西：搬到共享文件夹"]
  N -->|"否"| M{"这个概念的多数函数都需要它吗？"}
  M -->|"否"| V["有含义的值：留在原处，由同步递过来"]
  M -->|"是"| O["什么都别搬：边界由负责人决定"]
```

在示例里，`orders` 是[反应](#反应)，`item_id` 是[名字](#名字)，`Payment` 是[有含义的值](#有含义的值)。写在测试里的导入，[另有一节](#测试)。

## 反应

把调用搬到一个同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>里，那是一个可以同时导入两个概念的文件：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的文件夹不得互相导入。一个名为 paying_empties_it 的同步放在另设的文件夹里，两者都可以导入。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

这里，*Basket* 下了一张订单，又为它付款：

```python
# src/groceries/basket/checkout.py
from groceries.order import orders


def check_out(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

用一个句子说出来：*订单付了款，购物篮便清空*。这个句子不属于任何一个概念。它在各个同步之中有自己的文件，并以它命名。只有 *Basket* 自己知道的，即它显示什么、如何清空，仍留给它；其余的都搬走：

```python
# src/groceries/syncs/paying_empties_it.py
from groceries.basket.basket import Basket
from groceries.order import orders


def pay_for(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

*Basket* 里从此没有 `checkout.py` 了。原先调用 `check_out` 的，例如命令行，如今改为调用 `pay_for`。

<details><summary>Rust 里的反应</summary>

原先的导入是 `use crate::order::Order;`。*Basket* 给出其中的商品和合计金额，其余的都搬走：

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

这里的 `pay` 接收总额，以及是否有代金券，由 *Order* 决定用什么付款。若您写的那个接收的是 `Payment`，就在这个文件里选定：有代金券时用 `Payment::Voucher`，没有时用 `Payment::Card`。若这是第一个同步，还须声明它：在 crate 的根写 `mod syncs;`，在 `src/syncs/mod.rs` 里写 `pub mod paying_for_it;`。

</details>

## 名字

把它的文件搬到共享文件夹，再从那里导入。*Pantry* 记着每件商品的标识，而计算标识的函数，当初却写在 *Basket* 里：

```python
# src/groceries/pantry/shelves.py
from groceries.basket.item_id import item_id
```

要弄懂它，须先知道什么是购物篮吗？不必。同一件商品，标识始终相同，不管店里这星期管它叫什么。所以它既不更属于 *Basket*，也不更属于 *Pantry*：

```console
$ git mv src/groceries/basket/item_id.py src/groceries/shared/item_id.py
```

```python
# src/groceries/pantry/shelves.py
from groceries.shared.item_id import item_id
```

当心别让有含义的东西也跟着混进来。一个值若非得查词条<sup>[📚](../lexicon.md#词条 "entry")</sup>才解释得清，便不该放在共享文件夹里。

<details><summary>Rust 里的名字</summary>

把这个类型放进 `src/shared/item_id.rs` 之后，`use crate::basket::ItemId;` 便变为：

```rust
// src/pantry/mod.rs
use crate::shared::item_id::ItemId;
```

若这是那里的第一个文件，请声明两个模块：在 crate 的根写 `mod shared;`，在 `src/shared/mod.rs` 里写 `pub mod item_id;`。

</details>

## 有含义的值

让这个值留在原处。这边的概念只索要一段纯文本、一个数字或一个列表，由同步递给它。*Basket* 显示一行字，说的是上一张订单和它用什么付的款：

```python
# src/groceries/basket/screen.py
from groceries.order.payment import Payment


def line(items: str, payment: Payment) -> str:
    return f"{items}: {payment.pence}p, by {payment.means}"
```

`Payment` 是有含义的：订单用卡付款，或用代金券付款，究竟是哪一种，只由 *Order* 决定。放进共享文件夹，它便无人认领；抄进 *Basket*，改名叫 `CartTransaction`，便成了同一个问题的第二个答案。*Basket* 只用到它的文本，所以只要文本：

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

- **若有一两个函数用到这个值的地方太多，纯文本或数字都不够用**，它们多半放错了文件夹。把它们整个搬进同步里去。
- **若概念的大半都得这样搬走**，搬动代码便无济于事：见[最后一种情形](#概念大半都要用到的类型)。

<details><summary>Rust 里有含义的值</summary>

`use crate::order::Payment;` 也照样去掉。`line` 接收 `paid: &str`，而 *Order* 既然认识自己的各种付款，便由它用 `impl Display for Payment` 说明每一种怎样写：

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

## 测试

测试的代码与其他代码一视同仁。请问这个测试需要另一个概念的什么：

- **不认识任何概念的辅助函数**，例如写出临时文件夹的那种：搬到共享文件夹，在 Rust 里置于 `#[cfg(test)]` 之下。
- **另一个概念的值，拿来试验这个概念**：经过上面的修复，这个概念接收的已是纯文本、数字或列表。把那个值直接写在测试里。
- **两个概念一同运作**：那么它测试的，是把两者联系起来的东西。搬到项目的 `tests/` 里；在 Rust 里，也可搬到那个同步的文件末尾。

## 概念大半都要用到的类型

什么都别搬，把边界<sup>[📚](../lexicon.md#边界 "edge")</sup>交给负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>决定。*Basket* 只有一个函数接收订单的 `Payment`。假设 *Report*（报表）的十个函数里有九个都接收它：把文本递上九回，只会掩盖一件事，即 *Report* 说的就是订单。

要看清这一点，请数一数有多少函数在接收或返回的东西里写到这个类型，并把数目告诉负责人。导入的数目说明不了问题，因为一个 `use` 下面，可能有十七行都需要它。

出路有三条，每一条都会改变某个概念的含义：

- **两者本是一个概念**，它们的文件夹合为一个。
- **第一个概念说的正是这个类型**，两者之间的边界便要移动：或是类型，或是函数，换到另一边。
- **第一个概念对某一类东西都能起作用**，它的词条便在 *Generic over*（通用于）一节里这样说。从此凡是这一类，它都接收，由同步把订单递给它。

切勿为了消除错误，就把有含义的类型搬进共享文件夹。检查会通过，而原本拥有它的概念，便只剩一份没有代码的词条。

## 再检查一次

运行检查。在 Python 里，若有新文件夹放进了代码，例如 `shared/` 有了第一个文件，请先运行 `four-loops page`：那会改动墙的配置，而在配置重写之前，检查会一直附注此事。

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

把那个文件与代码一同提交。

## 另见

- [概念之间的墙](../reference/walls.md)：哪些导入会读取，哪些不会。
- [各部分如何协作](../why/how-the-parts-work-together.md)：反应为何有自己的文件夹。

<!-- translates 62cfb7ea2eadc5427bc0373a6cc83517875e41d2 -->
