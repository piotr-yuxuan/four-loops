# 修复穿墙的导入

照此做完，`four-loops check` 便再也找不到从一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的文件夹到另一个的导入，原先导入的东西也都各归其位。检查<sup>[📚](../lexicon.md#检查 "check")</sup>失败，又有一行 `error: wall:`，便用得着本篇。若只是一条附注，数的是*将会*穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的导入，请从[把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)开始，何时修复，那里有说明。

示例是 `groceries`，一个不大的程序，替人买菜。概念有三个：*Basket*（购物篮），正打算买的东西；*Order*（订单），买了什么、用什么付的款；*Pantry*（储藏柜），家里已有的东西。每种修复都以 Python 示范，Rust 的写法折叠在下面。在 Clojure 里，搬法相同，改的是 `:require` 和 `:import` 所指名的。

## 看看什么穿了墙

运行检查，便会点出每个导入，以及牵涉的两个概念：

```console
$ four-loops check
error: wall: src/groceries/basket/checkout.py:3: 2 imports cross the wall between basket and order: `groceries.order.orders`, src/groceries/basket/screen.py:3 `groceries.order.payment.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/groceries/pantry/shelves.py:3: `groceries.basket.item_id.item_id` crosses the wall between pantry and basket.
...
failed: 2 errors
```

每个导入，都先问带进来的是什么：

```mermaid
flowchart TD
  I{"这里一有动静，那里会跟着动吗？"}
  I -->|"会"| R["反应：由同步来调用"]
  I -->|"不会"| N{"在哪里都是同一个意思吗？"}
  N -->|"是"| H["名字、路径、标识，或计算这些的函数：搬到共享文件夹"]
  N -->|"否"| M{"这个概念的函数多半都要用吗？"}
  M -->|"否"| V["有含义的值：留在原处，由同步递过来"]
  M -->|"是"| O["什么都别搬：边界由负责人决定"]
```

在示例里，`orders` 是[反应](#反应)，`item_id` 是[名字](#名字)，`Payment` 是[有含义的值](#有含义的值)。写在测试里的导入，[另有一节](#测试)。

## 反应

把调用搬到同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>里；同步是一个文件，可以同时导入两个概念：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的文件夹不得互相导入。一个名为 paying_empties_it 的同步放在另设的文件夹里，可以导入两者。" src="../diagrams/a-wall-and-its-door-light.svg">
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

用一句话说出来：*订单付了款，购物篮便清空*。这句话哪个概念都不归，所以在同步的文件夹里另立一个文件，就用这句话命名。显示什么、如何清空，只有 *Basket* 自己知道，仍旧留下；其余的都搬走：

```python
# src/groceries/syncs/paying_empties_it.py
from groceries.basket.basket import Basket
from groceries.order import orders


def pay_for(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

*Basket* 里从此没有 `checkout.py`。原先调用 `check_out` 的，例如命令行，都改为调用 `pay_for`。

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

这里的 `pay` 接收总额，以及有无代金券，用什么付款则由 *Order* 决定。您的 `pay` 若接收 `Payment`，就在这个文件里选定：有代金券，用 `Payment::Voucher`；没有，用 `Payment::Card`。若是第一个同步，还须声明：在 crate 的根写 `mod syncs;`，在 `src/syncs/mod.rs` 里写 `pub mod paying_for_it;`。

</details>

## 名字

把文件搬到共享文件夹，再从那里导入。*Pantry* 记着每件商品的标识，计算标识的函数，当初却写在 *Basket* 里：

```python
# src/groceries/pantry/shelves.py
from groceries.basket.item_id import item_id
```

要弄懂标识，须先知道什么是购物篮吗？不必。同一件商品，不管店里这星期管它叫什么，标识始终相同。所以标识不归 *Basket*，也不归 *Pantry*：

```console
$ git mv src/groceries/basket/item_id.py src/groceries/shared/item_id.py
```

```python
# src/groceries/pantry/shelves.py
from groceries.shared.item_id import item_id
```

当心别让有含义的东西也跟着混进来。哪个值若非得查词条<sup>[📚](../lexicon.md#词条 "entry")</sup>才解释得清，便不该放在共享文件夹里。

<details><summary>Rust 里的名字</summary>

类型放进 `src/shared/item_id.rs` 之后，`use crate::basket::ItemId;` 便改为：

```rust
// src/pantry/mod.rs
use crate::shared::item_id::ItemId;
```

若这是那里的第一个文件，请声明两个模块：在 crate 的根写 `mod shared;`，在 `src/shared/mod.rs` 里写 `pub mod item_id;`。

</details>

## 有含义的值

值留在原处。这边的概念只要一段纯文本、一个数字或一个列表，由同步递过来。*Basket* 显示一行字，说的是上一张订单，以及用什么付的款：

```python
# src/groceries/basket/screen.py
from groceries.order.payment import Payment


def line(items: str, payment: Payment) -> str:
    return f"{items}: {payment.pence}p, by {payment.means}"
```

`Payment` 是有含义的：订单用卡付款，或用代金券付款，究竟是哪一种，只由 *Order* 决定。放进共享文件夹，便无人认领；抄进 *Basket*，改名叫 `CartTransaction`，同一个问题便有了两个答案。*Basket* 用到的只是文本，所以只要文本：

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

- **若有一两个函数处处要用这个值，纯文本或数字都不够用**，多半是放错了文件夹，请整个搬进同步里去。
- **若概念大半都得这样搬走**，再怎么搬代码也无济于事：见[最后一种情形](#概念大半都要用到的类型)。

<details><summary>Rust 里有含义的值</summary>

`use crate::order::Payment;` 也照样去掉。`line` 接收 `paid: &str`；付款有哪几种，*Order* 最清楚，所以每一种怎样写，由它用 `impl Display for Payment` 说明：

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

测试代码与其他代码一视同仁。先看这个测试要用另一个概念的什么：

- **与哪个概念都不相干的辅助函数**，例如写出临时文件夹的那种：搬到共享文件夹，在 Rust 里置于 `#[cfg(test)]` 之下。
- **另一个概念的值，拿来试验这个概念**：经过上面的修复，这个概念接收的已是纯文本、数字或列表，直接写在测试里便是。
- **两个概念一同运作**：测试的既是两者之间的联系，便搬到项目的 `tests/` 里；在 Rust 里，也可搬到那个同步的文件末尾。

## 概念大半都要用到的类型

什么都别搬，把边界<sup>[📚](../lexicon.md#边界 "edge")</sup>交给负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>决定。*Basket* 只有一个函数接收订单的 `Payment`。假设另有 *Report*（报表），十个函数里九个都接收：把文本递上九回，只会遮住一件事，*Report* 说的原来就是订单。

要看清这一点，请数一数，有多少函数在接收或返回的东西里写到这个类型，再把数目告诉负责人。导入的数目说明不了问题：一个 `use` 下面，可能有十七行都用得着。

出路有三条，每一条都会改变某个概念的含义：

- **两者本是一个概念**，文件夹便合为一个。
- **第一个概念说的正是这个类型**，两者之间的边界便要移动：或是类型，或是函数，换到另一边。
- **第一个概念对某一类东西一概适用**，词条便在 *Generic over*（通用于）一节里写明。从此凡是这一类，它都接收，订单由同步递过来。

切勿为了消除错误，就把有含义的类型搬进共享文件夹。检查固然会通过，原本拥有它的概念，却只剩一份没有代码的词条。

## 再检查一次

运行检查。在 Python 里，若有哪个文件夹新放进了代码，例如 `shared/` 有了第一个文件，请先运行 `four-loops page`：墙的配置要随之改动，一日不重写，检查便一直附注此事。

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

请把那个文件与代码一同提交。

## 另见

- [概念之间的墙](../reference/walls.md)：哪些导入会读到，哪些不会。
- [各部分如何协作](../why/how-the-parts-work-together.md)：反应为何有自己的文件夹。

<!-- translates 62cfb7ea2eadc5427bc0373a6cc83517875e41d2 -->
