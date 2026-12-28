# 修復穿牆的匯入

照此做完，`four-loops check` 便再也找不到從一個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的資料夾到另一個的匯入，曾經匯入的每樣東西，也都各歸其位。檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>失敗，並有一行 `error: wall:` 時，用得著本篇。若是一則附註在數*將會*穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的匯入，請從[把既有程式碼歸到概念之下](bring-existing-code-under-its-concepts.md)開始，那裡說明何時修復它們。

範例是一個替人買菜的小程式 `groceries`。它有三個概念：*Basket*（購物籃），某人正打算買的東西；*Order*（訂單），買了什麼、用什麼付款；*Pantry*（儲藏櫃），家裡已有的東西。每種修復都以 Python 示範，Rust 的寫法摺疊在下面。在 Clojure 裡，搬法相同，改的是 `:require` 和 `:import` 所指名的。

## 看看什麼穿了牆

執行檢查。它點出每個匯入，以及牽涉的兩個概念：

```console
$ four-loops check
error: wall: src/groceries/basket/checkout.py:3: 2 imports cross the wall between basket and order: `groceries.order.orders`, src/groceries/basket/screen.py:3 `groceries.order.payment.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/groceries/pantry/shelves.py:3: `groceries.basket.item_id.item_id` crosses the wall between pantry and basket.
...
failed: 2 errors
```

對每個匯入，問它帶進來的是什麼：

```mermaid
flowchart TD
  I{"這裡發生此事時，它會讓那裡發生什麼嗎？"}
  I -->|"會"| R["反應：由同步來呼叫"]
  I -->|"不會"| N{"它在哪裡都是同一個意思嗎？"}
  N -->|"是"| H["名字、路徑或識別碼，或者計算它們的東西：搬到共用資料夾"]
  N -->|"否"| M{"這個概念的多數函式都需要它嗎？"}
  M -->|"否"| V["有含義的值：留在原處，由同步遞過來"]
  M -->|"是"| O["什麼都別搬：邊界由負責人決定"]
```

在範例裡，`orders` 是[反應](#反應)，`item_id` 是[名字](#名字)，`Payment` 是[有含義的值](#有含義的值)。寫在測試裡的匯入，[另有一節](#測試)。

## 反應

把呼叫搬到一個同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>裡，那是一個可以同時匯入兩個概念的檔案：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的資料夾不得互相匯入。一個名為 paying_empties_it 的同步放在另設的資料夾裡，兩者都可以匯入。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

這裡，*Basket* 下了一張訂單，又為它付款：

```python
# src/groceries/basket/checkout.py
from groceries.order import orders


def check_out(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

用一個句子說出來：*訂單付了款，購物籃便清空*。這個句子不屬於任何一個概念。它在各個同步之中有自己的檔案，並以它命名。只有 *Basket* 自己知道的，即它顯示什麼、如何清空，仍留給它；其餘的都搬走：

```python
# src/groceries/syncs/paying_empties_it.py
from groceries.basket.basket import Basket
from groceries.order import orders


def pay_for(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

*Basket* 裡從此沒有 `checkout.py` 了。原先呼叫 `check_out` 的，例如命令列，如今改為呼叫 `pay_for`。

<details><summary>Rust 裡的反應</summary>

原先的匯入是 `use crate::order::Order;`。*Basket* 給出其中的商品和合計金額，其餘的都搬走：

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

這裡的 `pay` 接收總額，以及是否有抵用券，由 *Order* 決定用什麼付款。若您寫的那個接收的是 `Payment`，就在這個檔案裡選定：有抵用券時用 `Payment::Voucher`，沒有時用 `Payment::Card`。若這是第一個同步，還須宣告它：在 crate 的根寫 `mod syncs;`，在 `src/syncs/mod.rs` 裡寫 `pub mod paying_for_it;`。

</details>

## 名字

把它的檔案搬到共用資料夾，再從那裡匯入。*Pantry* 記著每件商品的識別碼，而計算識別碼的函式，當初卻寫在 *Basket* 裡：

```python
# src/groceries/pantry/shelves.py
from groceries.basket.item_id import item_id
```

要弄懂它，須先知道什麼是購物籃嗎？不必。同一件商品，識別碼始終相同，不管店裡這星期叫它什麼。所以它既不更屬於 *Basket*，也不更屬於 *Pantry*：

```console
$ git mv src/groceries/basket/item_id.py src/groceries/shared/item_id.py
```

```python
# src/groceries/pantry/shelves.py
from groceries.shared.item_id import item_id
```

當心別讓有含義的東西也跟著混進來。一個值若非得查詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>才解釋得清，便不該放在共用資料夾裡。

<details><summary>Rust 裡的名字</summary>

把這個型別放進 `src/shared/item_id.rs` 之後，`use crate::basket::ItemId;` 便變為：

```rust
// src/pantry/mod.rs
use crate::shared::item_id::ItemId;
```

若這是那裡的第一個檔案，請宣告兩個模組：在 crate 的根寫 `mod shared;`，在 `src/shared/mod.rs` 裡寫 `pub mod item_id;`。

</details>

## 有含義的值

讓這個值留在原處。這邊的概念只索要一段純文字、一個數字或一份清單，由同步遞給它。*Basket* 顯示一行字，說的是上一張訂單，以及它用什麼付款：

```python
# src/groceries/basket/screen.py
from groceries.order.payment import Payment


def line(items: str, payment: Payment) -> str:
    return f"{items}: {payment.pence}p, by {payment.means}"
```

`Payment` 是有含義的：訂單刷卡付款，或用抵用券付款，究竟是哪一種，只由 *Order* 決定。放進共用資料夾，它便無人認領；抄進 *Basket*，改名叫 `CartTransaction`，便成了同一個問題的第二個答案。*Basket* 只用到它的文字，所以只要文字：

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

- **若有一兩個函式用到這個值的地方太多，純文字或數字都不夠用**，它們多半放錯了資料夾。把它們整個搬進同步裡去。
- **若概念的大半都得這樣搬走**，搬動程式碼便無濟於事：見[最後一種情形](#概念大半都要用到的型別)。

<details><summary>Rust 裡有含義的值</summary>

`use crate::order::Payment;` 也照樣去掉。`line` 接收 `paid: &str`，而 *Order* 既然認識自己的各種付款，便由它用 `impl Display for Payment` 說明每一種怎樣寫：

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

## 測試

測試的程式碼與其他程式碼一視同仁。請問這個測試需要另一個概念的什麼：

- **不認識任何概念的輔助函式**，例如寫出暫存資料夾的那種：搬到共用資料夾，在 Rust 裡置於 `#[cfg(test)]` 之下。
- **另一個概念的值，拿來試驗這個概念**：經過上面的修復，這個概念接收的已是純文字、數字或清單。把那個值直接寫在測試裡。
- **兩個概念一同運作**：那麼它測試的，是把兩者串連起來的東西。搬到專案的 `tests/` 裡；在 Rust 裡，也可搬到那個同步的檔案末尾。

## 概念大半都要用到的型別

什麼都別搬，把邊界<sup>[📚](../lexicon.md#邊界 "edge")</sup>交給負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>決定。*Basket* 只有一個函式接收訂單的 `Payment`。假設 *Report*（報表）的十個函式裡有九個都接收它：把文字遞上九回，只會掩蓋一件事，即 *Report* 說的就是訂單。

要看清這一點，請數一數有多少函式在接收或回傳的東西裡寫到這個型別，並把數目告訴負責人。從匯入的數目看不出這一點，因為一個 `use` 下面，可能有十七行都需要它。

出路有三條，每一條都會改變某個概念的含義：

- **兩者本是一個概念**，它們的資料夾合為一個。
- **第一個概念說的正是這個型別**，兩者之間的邊界便要移動：或是型別，或是函式，換到另一邊。
- **第一個概念對某一類東西都能起作用**，它的詞條便在 *Generic over*（通用於）一節裡這樣說。從此凡是這一類，它都接收，由同步把訂單遞給它。

切勿為了消除錯誤，就把有含義的型別搬進共用資料夾。檢查會通過，而原本擁有它的概念，便只剩一份沒有程式碼的詞條。

## 再檢查一次

執行檢查。在 Python 裡，若有新資料夾放進了程式碼，例如 `shared/` 有了第一個檔案，請先執行 `four-loops page`：那會改動牆的設定檔，而在設定檔重寫之前，檢查會一直附註此事。

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

把那個檔案與程式碼一同提交。

## 另見

- [概念之間的牆](../reference/walls.md)：哪些匯入會讀取，哪些不會。
- [各部分如何協作](../why/how-the-parts-work-together.md)：反應為何有自己的資料夾。

<!-- translates 62cfb7ea2eadc5427bc0373a6cc83517875e41d2 -->
