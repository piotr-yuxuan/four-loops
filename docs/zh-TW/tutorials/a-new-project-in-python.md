# 一個新的 Python 專案

學完這一課，您就能用平實的話，說出程式裡的一個想法是什麼；能讓每個代理人動筆之前先讀到這些話；兩個想法相遇時，也能說出一段程式碼該歸何處。拿來練手的，是一個不大的買菜程式：由您親手來寫，撞上兩個想法之間的牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，再在恰當的地方把兩者接起來。

程式的每個想法，four-loops 都存有一段短文，程式代理人動筆之前先讀。使用的方式有[三種](../../../README.zh-TW.md#選擇您的方式)，後一種總包含前一種：

- **詞語**：只有短文。[您的第一個詞](your-first-word.md)教的是這一種，課也短些。
- **詞語與牆**：每個想法還各有一個資料夾，凡有匯入從一個通往另一個，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>都會找出來。**本課教的就是這一種**。
- **詞語、牆與論斷**<sup>[📚](../lexicon.md#論斷 "claim")</sup>：另有一個求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，設法推翻短文裡的某些句子。[一個已有的 Rust 專案](an-existing-project-in-rust.md)教的是這一種。

大約半小時。請備妥 `git`、`make`、Python 3.11 或更新的版本，以及 `four-loops`，連同它的 Java 和 Alloy（[安裝 four-loops](../how-to/install-four-loops.md)）。牆用不著後兩樣，但新專案附帶的範例裡有論斷，缺了這兩樣，下面的第一次檢查便通不過。今天用不著代理人，對 four-loops 一無所知也無妨。

全課的路線如下：

```mermaid
flowchart LR
  accept["認可專案<br/>附帶的想法"] --> write["寫下第二個<br/>想法的短文"]
  write --> cross["寫它的程式碼：<br/>檢查不通過"]
  cross --> join["把兩個想法<br/>接起來：<br/>檢查通過"]
  join --> run["執行程式"]
```

凡 `$` 之後的命令，請逐條輸入。輸出列在命令下面，其中 `...` 代表略去的內容，或因機器而異之處。凡列出檔案，路徑都寫在它的上方，請把全文照此存好。途中有六道思考題，每道的答案，下一步都用得著，所以請先自己作答，再打開來看。

## 開始這個專案

建一個帶 git 儲存庫的資料夾，進去，再讓 four-loops 建好一個 Python 專案：

```console
$ git init -q groceries
$ cd groceries
$ four-loops init python
created: .claude/agents/careful-reader.md
...
created: tests/test_order.py
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

所建的檔案，都一一列出了。今天要緊的有三處：

- `src/groceries/` 是程式本身，每個想法一個資料夾。眼下只有一個，`order/`。
- `AGENTS.md`，程式代理人最先讀的就是它。
- `four-loops.toml` 告訴 four-loops 該往哪裡找：

```console
$ cat four-loops.toml
# Where four-loops finds this project's concepts; the paths are from this file.
concepts = "src/groceries"
syncs = "src/groceries/syncs"
shared = "src/groceries/shared"
```

到這裡，樣樣都已能用。讓專案自查一遍：

```console
$ make check
...
Ran 2 tests in ...

OK
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in ...
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

先跑的是測試，再是 `four-loops check`。檢查通過了，還說有一件事在等候負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>。負責人就是您。論斷（*claims*）是求解器設法推翻過的句子，那是[改日](../why/what-a-claim-is-worth.md)的話題。牆（*walls*）立在想法與想法之間，下面您就要撞上一堵。

把這個開頭存進 git：

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## 讀一個想法，加以認可

等候您的是 *Order*，即訂單，專案附帶的那個想法。這樣的想法，four-loops 稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>；說明其含義的檔案，稱為**詞條**<sup>[📚](../lexicon.md#詞條 "entry")</sup>。請把這一份從頭讀到尾：

```console
$ cat src/groceries/order/CONCEPT.md
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when. An order is
paid once.

## State

- For each order: its items, when it was placed and, once it is paid, its payment.

## Actions

- place (items): a new order for these items waits to be paid.
- pay (order, payment): the order is paid, with this payment.

## Words to use

- order
- payment

## Words to avoid

- purchase: say order
- transaction: say payment
- status: say payment, once the order is paid

## What it is not

What somebody is still choosing, nor the delivery of what they bought.

## Done here and nowhere else

Deciding whether an order is paid.
```

裡面沒有程式碼，每一句話，不是程式設計師也能評斷。用途（Purpose）講訂單是做什麼用的。*運作原理*（Operational principle）用一個小故事，講它怎樣派上用場。最後一節講的，是程式的其他部分一概不得插手的事：決定一張訂單付沒付錢。

**思考題 1**。有人要代理人顯示上次買菜花了多少錢。代理人正要寫一個函式 `purchase_status`，回傳 `"paid"`、`"pending"` 或 `"partly paid"`。這份詞條裡，有哪幾行與之牴觸？

<details><summary>答案</summary>

有三處。

- **名字**：*purchase: say order*（不說 purchase，說 order），以及 *status: say payment*（不說 status，說 payment）。
- **答案**：一張訂單，或者付過錢了，而且*只付一次*，或者還等著付。沒有 *partly paid*（付了一部分）這一說。
- **地方**：*Deciding whether an order is paid*（決定一張訂單付沒付錢）只在 *Order* 裡做，別處一概不做。所以別處的函式可以向訂單查問付款，卻不可以自己編一個答案。

若想讓訂單分兩次付清，先要改的是詞條，改不改由您決定。

</details>

您的程式需要這個想法嗎？需要。買菜，無非是下一張訂單，再把錢付了；付了多少，您總會想知道。那就用 `four-loops accept` 認可它。

這道命令會佔滿螢幕，最先出來的，並不是您剛讀過的那一份。顯示的檔案有兩個。第一個是 `CONCEPT.als`，寫的是論斷，供求解器用，您不必讀。第二個才是詞條本身。求解器的結論寫在兩者之上，*its claims hold*（其論斷成立），並註明這些論斷引用了幾個句子。其餘的句子沒有誰試過，要由您來評斷。

然後命令停在 `>` 處等您。輸入 `yes`，就是說詞條裡的句子正是您的意思：

```console
$ four-loops accept

Order, in src/groceries/order/ (1 of 1)

As it stands, its claims hold: no case was found against them. They quote 2 of its sentences.
You have not accepted it yet.
This is its whole text.

---- CONCEPT.als, for the solver: you need not read it
-- Order: the sentences of CONCEPT.md, each stated so that it can break.
...
-- "An order is paid once."
assert PaidOnce {
...
---- CONCEPT.md
# Order
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes
Accepted: Order.
...
```

最後印出的一行是一道命令，可把您的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>存進 git，直接貼上亦可。自上次提交以來，別的什麼也沒有變，下面這樣寫效果相同，還短些：

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

從此，*Order* 是什麼意思，以您認可的為準。專案裡的每一段短文，都要這樣走一遭：

```mermaid
stateDiagram-v2
  direction LR
  state "等候您" as awaits
  state "已認可" as accepted
  [*] --> awaits: 您或代理人<br/>寫下一段短文
  awaits --> accepted: 您讀過，<br/>輸入 yes
  accepted --> awaits: 有個詞變了，或<br/>代理人另作提議
```

等候您的是決定，不是錯誤，所以兩種狀態下 `check` 都通過。代理人若有提議，便寫在詞條旁邊的檔案 `CONCEPT.proposed.md` 裡；您再次輸入 `yes` 之前，認可過的那份照舊有效。為什麼哪個代理人都不得替您輸入，見[為什麼只有您能認可含義](../why/why-only-you-accept.md)。

## 寫下自己的一個想法

程式還有第二個想法，沒有人替您寫過：您正打算買的東西。在多數商店的程式裡，它有五個名字。請新建一個資料夾，親手寫下它的詞條，好讓它在這裡只有一個。標題就用您剛讀過的那幾個。

`src/groceries/basket/CONCEPT.md`：

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket
- item: one thing to buy, such as milk

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket
- product: say item

## What it is not

A list of what is needed at home, nor a record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

**思考題 2**。購物籃裡有牛奶，上星期您買過牛奶和雞蛋。現在把上星期的再買一遍。照您的詞條，購物籃顯示什麼，您付的又是哪些東西的錢？

<details><summary>答案</summary>

兩盒牛奶，加上雞蛋：上星期的商品 *join those that are there*（與籃中已有的合在一起）。購物籃顯示什麼，您就付什麼，所以付的正是這些的錢。第二盒牛奶若是多了，您看得見，拿出來就是。

若不寫明，代理人就得一樣一樣去猜。下面要寫的測試，會讓程式守住這幾條。

</details>

現在把這個新詞交給代理人。`four-loops page` 在 `AGENTS.md` 裡添上一行，又在詞條旁邊放一個檔案：哪個代理人開啟這個資料夾，整份詞條便送到它面前。

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

凡在此處開工的代理人，動筆之前都會讀到這一行。

**思考題 3**。這份詞條，字字都是您親手寫的。再檢查一次，還會有什麼等候您嗎？

<details><summary>答案</summary>

有，*Basket* 在等。four-loops 只看到檔案裡有一段文字，無從知道出自誰手：您、代理人，還是同事。不論誰寫的，經您認可，才算您的。

</details>

再檢查一次：

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

照先前那樣認可：

```console
$ four-loops accept

Basket, in src/groceries/basket/ (1 of 1)
...
> yes, and there is only one
Accepted: Basket.
...
$ git add -A
$ git commit -q -m "Say what a basket is"
```

寫在 *yes* 後面的話會一併保存，留待您哪天納悶當初為何如此。程式現在有兩個想法，各在一個檔案裡，一分鐘便可讀完；第二個還沒有程式碼。

## 寫程式碼，撞上一堵牆

從這裡往下，本來是代理人的工作。今天請您自己扮一回代理人，看看會遇上什麼。派下來的差事是：*讓人能為買的東西付錢*。頭一個念頭，是新建一個型別 `CheckoutCart`，也許再配一個 `TransactionManager`。可是您讀過 `AGENTS.md`：這裡的說法是 *basket*（購物籃）和 *payment*（付款），什麼算付過錢，由 *Order* 決定。於是您把 *Order* 的 `Order` 和 `Payment`，取到正在寫的地方來：

`src/groceries/basket/__init__.py`：

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable
from datetime import datetime

from groceries.order import Order, Payment


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def pay(self, pence: dict[str, int], now: datetime) -> Order:
        """Pays for what the basket shows, and empties it."""
        order = Order.place(self.shows(), now)
        order.pay(Payment(sum(pence[item] for item in order.items), now))
        self._items.clear()
        return order
```

寫得整整齊齊，也跑得起來。

**思考題 4**。程式碼用的是 *order* 和 *payment*，合乎規矩。可是有一行所做的事，*Order* 的詞條寫明只歸 *Order* 做。是哪一行？

<details><summary>答案</summary>

是最後一個函式裡的 `order.pay(Payment(...))`：這樣一來，一張訂單算不算付過錢，就由購物籃說了算。要寫這一行，檔案得匯入 *Order* 的兩個名字；檢查看得見的，正是這個。

</details>

看看專案怎麼說：

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/groceries/basket/__init__.py:10: 2 imports cross the wall between basket and order: `groceries.order.Order`, `groceries.order.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 2 imports read, 1 file in no concept's folder: src/groceries/__init__.py
failed: 1 error
```

兩處匯入，一個過錯。任何兩個概念之間都有一堵**牆**：這邊的程式碼，絕不匯入那邊的。有了這一行，往後誰要讀、要測、要改 *Basket*，都離不開 *Order* 了。

錯誤上方的那則附註說的是雜務，檢查不會因此失敗。資料夾裡如今有了程式碼，four-loops 替另一個工具寫的那個檔案，也得把它算進去：過一會兒讓 `four-loops page` 去辦。

**思考題 5**。假如當初照頭一個念頭去做，在 `basket/` 裡寫了 `CheckoutCart` 和 `TransactionManager`，什麼也沒有匯入，檢查會怎麼說？

<details><summary>答案</summary>

一聲不吭，照樣通過。沒有匯入穿牆，檢查便無從看見；而*我正打算買什麼*和*我付了多少錢*這兩個問題，在程式裡各有了兩處答案。

防備這種事，靠的是詞語。代理人先在 `AGENTS.md` 裡讀到 *Basket* 和 *Order* 那兩行；在 Claude Code 裡，新增的型別，名字若含有 *cart* 或 *transaction*，它還會收到提醒。兩者都只告知，不阻攔。無人告知，後果如何，見[一個想法，一個名字](../why/one-idea-one-name.md)。

</details>

## 讓兩個想法相遇

這類程式碼該放在哪裡，那則訊息已經說了；至於這一段是什麼，留給您來說。用平實的話講，就是：*訂單付了錢，購物籃便清空*。

**思考題 6**。這句話屬於 *Basket*，屬於 *Order*，還是都不屬於？把兩個想法輪流拿掉一個，看看剩下的是否仍然說得通。

<details><summary>答案</summary>

都不屬於。店家靠電話接單，沒有購物籃，*Order* 照樣說得通；程式從不收錢，*Basket* 也照樣說得通。這個程式把兩者合在一起，才有了這句話，所以得另給它一處地方。

</details>

一個想法對另一個想法的這種反應，叫作**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，放在 `four-loops.toml` 裡以 `syncs` 指明的資料夾中，那裡的程式碼可以匯入兩者。`src/groceries/` 之下的三處地方，如下圖所示，每個箭頭都是一處匯入：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的資料夾不得互相匯入。一個名為 paying_empties_it 的同步放在另設的資料夾裡，可以匯入兩者。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

先讓 *Basket* 只管唯有它知道的事：籃裡有什麼。用下面這些覆蓋先前寫的：

`src/groceries/basket/__init__.py`：

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def empty(self) -> None:
        self._items.clear()
```

再把那句話寫成程式碼，檔案就以它命名：

`src/groceries/syncs/paying_empties_it.py`：

```python
"""When an order is paid, the basket is emptied."""

from datetime import datetime

from groceries.basket import Basket
from groceries.order import Order, Payment


def pay_for(basket: Basket, pence: dict[str, int], now: datetime) -> Order:
    """Places an order for what the basket shows, and pays for it at these prices."""
    order = Order.place(basket.shows(), now)
    order.pay(Payment(sum(pence[item] for item in order.items), now))
    basket.empty()
    return order
```

讓兩者說話算話。下面的測試，頭兩個是您詞條裡的句子，第三個是那個同步：

`tests/test_basket.py`：

```python
"""The sentences of the entry of *Basket*, and the synchronization with *Order*."""

import unittest
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.order import Payment
from groceries.syncs.paying_empties_it import pay_for

MONDAY = datetime(2026, 1, 5, 12, tzinfo=UTC)
LAST_WEEK = ("milk", "eggs")


class BasketTest(unittest.TestCase):
    def setUp(self) -> None:
        self.basket = Basket()
        self.basket.put(["milk"])

    def test_last_weeks_items_join_those_that_are_there(self) -> None:
        self.basket.put(LAST_WEEK)
        self.assertEqual(self.basket.shows(), ("eggs", "milk", "milk"))

    def test_an_item_taken_out_is_one_fewer(self) -> None:
        self.basket.put(LAST_WEEK)
        self.basket.take_out("milk")
        self.assertEqual(self.basket.shows(), ("eggs", "milk"))

    def test_when_an_order_is_paid_the_basket_is_emptied(self) -> None:
        self.basket.put(LAST_WEEK)
        order = pay_for(self.basket, {"eggs": 220, "milk": 120}, MONDAY)
        self.assertEqual(order.payment, Payment(460, MONDAY))
        self.assertEqual(order.items, ("eggs", "milk", "milk"), "one pays for what the basket showed")
        self.assertEqual(self.basket.shows(), ())


if __name__ == "__main__":
    unittest.main()
```

four-loops 依資料夾產生的東西，讓它重寫一遍，再讓專案自查：

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ make check
...
Ran 5 tests in ...

OK
claims: 14 of 14 checks passed
walls: 6 files and 3 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

通過了。您寫的是程式碼，沒有改動任何含義，所以也沒有什麼在等候您。每個想法如今都只佔一處，兩者之間發生的事也一樣。哪天您決定，店裡缺貨的東西應當留在購物籃裡，自然知道該開啟哪個檔案。

## 執行一遍

程式還缺一道命令。下面這道往購物籃裡放東西，付錢，再印出付了哪些東西的錢。它不屬於任何概念，所以放在各概念資料夾的旁邊，從那裡可以匯入其中任何一個：

`src/groceries/__main__.py`：

```python
"""Buys what is named, and last week's shopping again: `python3 -m groceries <item>...`."""

import sys
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.syncs.paying_empties_it import pay_for

PENCE = {"bread": 140, "eggs": 220, "milk": 120}
LAST_WEEK = ("milk", "eggs")

basket = Basket()
basket.put(sys.argv[1:])
basket.put(LAST_WEEK)
print("In the basket:", *basket.shows())
order = pay_for(basket, PENCE, datetime.now(UTC))
print("Paid for:     ", *order.items)
print(f"Together:      {order.payment.pence}p")
```

買麵包和牛奶：

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

看見什麼，付的就是什麼，這是 *Basket* 的詞條許諾的；只付一次，這是 *Order* 的詞條許諾的。

然後把成果存好：

```console
$ make check
...
walls: 7 files and 5 imports read, 2 files in no concept's folder: src/groceries/__init__.py, src/groceries/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Pay for what is in the basket"
$ git status --short
```

*in no concept's folder*（不在任何概念的資料夾裡）的兩個檔案，一個是您剛寫的命令；一個是 `src/groceries/__init__.py`，專案附帶，裡面只有寥寥幾個字。這不是錯誤。這類檔案裡，說不定哪一個就藏著沒有詞條的想法，所以只要為數不多，檢查便會一一列出；這兩個裡沒有。

## 學會了什麼

- 寫一份詞條，說出程式的一個想法是什麼，讓不寫程式碼的人也能評斷；然後認可它。
- 分清 `four-loops check` 的錯誤和等候您的事：前者要修復，後者要決定。
- 讀懂匯入穿牆時的那則訊息，並把兩個想法之間的反應安置在 `syncs/` 裡。
- 說出檢查看不見什麼：一個想法已有型別，又添了第二個，而其間沒有任何匯入。

## 接下來去哪裡

放代理人進來之前，先開啟 `AGENTS.md`，開頭幾行是留給您寫的。請在那裡用一句話說明，這個程式替人做什麼。*Order* 您已經認作自己的，稱它為範例的那幾行，也請刪掉。

- *Basket* 是您憑自己所知，獨自寫成的。下一個想法，也許是配送，請與代理人坐下來一起寫：[給已有概念的專案新增概念](../how-to/add-a-concept.md)會領著您，一路走到點頭為止。
- 想看求解器如何找出一句話裡的漏洞，請學下一課，[一個已有的 Rust 專案](an-existing-project-in-rust.md)。
- 與代理人共事一天，會遇上些什麼，four-loops 的各部分又各管哪件事，見[各部分如何協作](../why/how-the-parts-work-together.md)。

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
