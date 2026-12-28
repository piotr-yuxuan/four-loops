# 一個新的 Python 專案

學完這一課，您能用平實的話說出程式裡的一個想法是什麼，能讓每個代理人動筆之前先讀到這些話，也能在兩個想法相遇時，說出一段程式碼該歸何處。拿來練手的，是一個不大的買菜程式：您親手寫它，撞上兩個想法之間的牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，再在恰當的地方把它們接起來。

four-loops 為程式的每個想法保存一段短文，程式代理人動筆之前先讀它。使用的方式有[三種](../../../README.zh-TW.md#選擇您的方式)，後一種總包含前一種：

- **詞語**：只有短文。[您的第一個詞](your-first-word.md)教的是這一種，也是較短的一課。
- **詞語與牆**：每個想法還有自己的資料夾，凡是從一個通往另一個的匯入，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>都會找出來。**本課教的就是這一種**。
- **詞語、牆與論斷**<sup>[📚](../lexicon.md#論斷 "claim")</sup>：另有一個求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，設法推翻短文裡的某些句子。[一個已有的 Rust 專案](an-existing-project-in-rust.md)教的是這一種。

大約半小時。您需要 `git`、`make`、Python 3.11 或更新的版本，以及 `four-loops`，連同它的 Java 和 Alloy（[安裝 four-loops](../how-to/install-four-loops.md)）。牆用不著後兩樣，但新專案附帶的範例裡有論斷，沒有它們，下面的第一次檢查便通不過。今天不需要代理人，也不需要對 four-loops 有任何瞭解。

全課的路線如下：

```mermaid
flowchart LR
  accept["認可專案<br/>附帶的想法"] --> write["寫下第二個<br/>想法的短文"]
  write --> cross["寫它的程式碼：<br/>檢查不通過"]
  cross --> join["把兩個想法<br/>接起來：<br/>檢查通過"]
  join --> run["執行程式"]
```

凡 `$` 之後的命令，請逐條輸入。輸出列在命令下面，其中 `...` 代表略去的內容，或因機器而異之處。凡列出檔案之處，請把全文存到它上方所寫的路徑。途中有六道思考題：請先自己作答，再打開答案，因為下一步就建立在它上面。

## 開始這個專案

建一個資料夾，裡面放一個 git 儲存庫，進去，然後請 four-loops 給您一個 Python 專案：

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

它列出了自己所建的每個檔案。今天要緊的有三處：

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

一切已經能用。請專案自查一遍：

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

先跑的是測試，然後是 `four-loops check`。它通過了，並說有一件事在等候負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>。負責人就是您。論斷（*claims*）是求解器設法推翻過的句子，那是[改日](../why/what-a-claim-is-worth.md)的話題。牆（*walls*）立在想法與想法之間，下面您就要撞上一堵。

把這個開端存進 git：

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## 讀一個想法，把它認作您的

等候您的是 *Order*，即訂單，專案附帶的那個想法。four-loops 把這樣的想法稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>，把說明其含義的檔案稱為**詞條**<sup>[📚](../lexicon.md#詞條 "entry")</sup>。請把這一份從頭讀到尾：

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

裡面沒有程式碼，也沒有唯獨程式設計師才能評斷的東西。用途（Purpose）講訂單是做什麼用的。*運作原理*（Operational principle）是一個小故事，講它如何盡其職。最後一節講的，是程式的其他部分一概不得做的事：決定一張訂單付沒付錢。

**思考題 1**。有人請代理人顯示上次買菜花了多少。它正要寫一個函式 `purchase_status`，回傳 `"paid"`、`"pending"` 或 `"partly paid"`。這份詞條裡，哪幾行與它相牴觸？

<details><summary>答案</summary>

有三處。

- **名字**：*purchase: say order*（不說 purchase，說 order），以及 *status: say payment*（不說 status，說 payment）。
- **答案**：一張訂單，或者付過錢了，而且*只付一次*，或者還等著付。沒有 *partly paid*（付了一部分）這一說。
- **地方**：*Deciding whether an order is paid*（決定一張訂單付沒付錢）只在 *Order* 裡做，別處一概不做。所以別處的函式可以向訂單詢問它的付款，卻不可以自己編一個答案。

如果您想要可以分兩次付的訂單，先要改的是詞條，而這該由您決定。

</details>

這是您的程式需要的想法嗎？是的。買菜，無非是下一張訂單，再把錢付了；而付了多少，您總會想知道。那就用 `four-loops accept` 把它認作您的。

這道命令會佔滿螢幕，最先出來的，並不是您剛讀過的東西。它給您看兩個檔案。第一個是 `CONCEPT.als`，裝的是論斷，供求解器用：您不必讀。第二個才是詞條本身。求解器的結論寫在兩者之上，*its claims hold*（其論斷成立），並註明這些論斷引用了幾個句子。其餘的句子沒有誰試過：要由您來評斷。

然後命令在 `>` 處等著。輸入 `yes`，就是說詞條裡的句子正是您的意思：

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

它印出的最後一行是一道命令，可把您的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>存進 git，直接貼上亦可。自上次提交以來，別的什麼也沒有變，所以下面這樣寫效果相同，還短些：

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

從此，*Order* 的意思就是您認可的意思。專案裡的每一段短文，走的都是同一條路：

```mermaid
stateDiagram-v2
  direction LR
  state "等候您" as awaits
  state "已認可" as accepted
  [*] --> awaits: 您或代理人<br/>寫下一段短文
  awaits --> accepted: 您讀過它，<br/>輸入 yes
  accepted --> awaits: 有個詞變了，或<br/>代理人另作提議
```

兩種狀態下 `check` 都通過，因為等候您的是一項決定，不是一個錯誤。代理人的提議，寫在詞條旁邊的檔案 `CONCEPT.proposed.md` 裡；在您再次輸入 `yes` 之前，您認可過的那份照舊有效。為什麼沒有哪個代理人可以替您輸入，見[為什麼只有您能認可含義](../why/why-only-you-accept.md)。

## 寫一個您自己的想法

程式還有第二個想法，這一個沒有人替您寫過：您正打算買的東西。在多數商店的程式裡，它有五個名字。請在一個新資料夾裡親手寫下它的詞條，讓它在這裡只有一個。各個標題，就是您剛讀過的那些。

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

**思考題 2**。您的購物籃裡有牛奶，而上星期您買過牛奶和雞蛋。現在您把上星期的再買一遍。照您的詞條，購物籃顯示什麼，您付的又是什麼的錢？

<details><summary>答案</summary>

兩盒牛奶，加上雞蛋：上星期的商品 *join those that are there*（併入已在籃中的）。您付的正是這些的錢，因為購物籃顯示什麼，您就付什麼。第二盒牛奶若是多了，您看得見，拿出來就是。

若不寫明，這幾樣都得由代理人去猜。下面您要寫的測試，會讓程式守住它們。

</details>

現在把這個新詞交給代理人。`four-loops page` 在 `AGENTS.md` 裡為它添上一行，並在詞條旁邊放一個檔案，哪個代理人開啟這個資料夾，便把整份詞條帶到它面前。

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

凡在此處開工的代理人，動筆之前都會讀到這一行。

**思考題 3**。這份詞條，字字都是您親手寫的。再檢查一次，會有什麼在等候您嗎？

<details><summary>答案</summary>

有，*Basket* 在等。four-loops 在檔案裡看到一段文字，無從知道是誰寫的：您、代理人，還是同事。不論誰寫的，您認可之後，它才是您的。

</details>

再檢查一次：

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

像先前那樣認可它：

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

您的 *yes* 之後的話會一併保存，留待您哪天納悶當初為何如此。您的程式現在有兩個想法，各在一個檔案裡，一分鐘便可讀完；第二個還沒有程式碼。

## 寫程式碼，撞上一堵牆

從這裡往下，本來是代理人的活。今天請您自己扮一回代理人，看看它會遇上什麼。有人請您*讓人能為買的東西付錢*。您的第一個念頭是新建一個型別 `CheckoutCart`，也許再配一個 `TransactionManager`。可是您讀過 `AGENTS.md`：這裡的說法是 *basket*（購物籃）和 *payment*（付款），什麼付過錢了，由 *Order* 決定。於是您把 *Order* 的 `Order` 和 `Payment`，取到您正在寫的地方來：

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

**思考題 4**。程式碼說的是 *order* 和 *payment*，合乎規矩。可是其中有一行，做了 *Order* 的詞條只留給 *Order* 做的事。是哪一行？

<details><summary>答案</summary>

是最後一個函式裡的 `order.pay(Payment(...))`：有了它，就成了由購物籃來決定一張訂單付過錢了。為了說出這句話，檔案匯入了 *Order* 的兩個名字，而這是檢查看得見的。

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

兩處匯入，一個過錯。任何兩個概念之間都有一堵**牆**：一個的程式碼，絕不匯入另一個的。單憑這一行，往後誰要讀 *Basket*、測它、改它，就都離不開 *Order* 了。

錯誤上方的那則附註是家務事，不會讓檢查失敗。資料夾裡如今有了程式碼，four-loops 為另一個工具所寫的一個檔案，也得把它算進去：過一會兒讓 `four-loops page` 去辦。

**思考題 5**。假設您照第一個念頭去做，在 `basket/` 裡寫了 `CheckoutCart` 和 `TransactionManager`，什麼也沒有匯入。檢查會怎麼說？

<details><summary>答案</summary>

什麼也不說：它會通過。沒有穿牆的匯入，它便無從看見；而*我正打算買什麼*和*我付了多少錢*這兩個問題，程式會各在兩個地方回答。

防備這種事，您有詞語。代理人先在 `AGENTS.md` 裡讀到 *Basket* 和 *Order* 那兩行；在 Claude Code 裡，它新增的型別，名字裡若含有 *cart* 或 *transaction*，還會得到提醒。兩者都告訴它，卻都不攔它。[一個想法，一個名字](../why/one-idea-one-name.md)講的，就是無人告知時的後果。

</details>

## 讓兩個想法相遇

那則訊息說了這類程式碼該放在哪裡，至於它是什麼，留給您來說。用平實的話講，就是：*一張訂單付了錢，購物籃便清空*。

**思考題 6**。這句話屬於 *Basket*，屬於 *Order*，還是都不屬於？把兩個想法輪流拿掉，看看另一個是否仍然說得通。

<details><summary>答案</summary>

都不屬於。一家靠電話訂貨、沒有購物籃的店，*Order* 照樣說得通；一個從不收錢的程式，*Basket* 也照樣說得通。這句話，是這個程式把兩者合在一起才有的，所以它需要自己的地方。

</details>

一個想法對另一個想法作出的這種反應，叫作**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。它住在 `four-loops.toml` 裡以 `syncs` 指明的資料夾中，那裡的程式碼可以匯入兩者。下面是 `src/groceries/` 之下的三處地方，每個箭頭都是一處匯入：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的資料夾不得互相匯入。一個名為 paying_empties_it 的同步放在另設的資料夾裡，兩者都可以匯入。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

先讓 *Basket* 只留下它獨自知道的事：裡面有什麼。用下面這些覆蓋您先前寫的：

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

讓兩者說話算話。這些測試裡，頭兩個是您詞條中的句子，第三個是那個同步：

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

讓 four-loops 重新寫出它根據資料夾產生的東西，再讓專案自查：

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

通過了。也沒有什麼在等候您，因為您寫的是程式碼，沒有改動任何含義。每個想法如今都有唯一的位置，兩者之間發生的事也是。哪天您決定，店裡缺貨的東西應當留在購物籃裡，您知道該開啟哪個檔案。

## 看它執行

程式還缺一道命令。這一條往購物籃裡放東西，付錢，再印出付了什麼的錢。它不屬於任何概念，所以放在各概念資料夾的旁邊，從那裡可以匯入其中任何一個：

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

要麵包和牛奶：

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

您付的正是您看見的，這是 *Basket* 的詞條許諾的；您只付了一次，這是 *Order* 的詞條許諾的。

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

*in no concept's folder*（不在任何概念的資料夾裡）的兩個檔案，一個是您剛寫的命令，一個是 `src/groceries/__init__.py`，後者是專案附帶的，裡面只有寥寥幾個字。這不是錯誤。這類檔案只要為數不多，檢查便會一一列出，因為說不定哪一個裡就藏著一個沒有詞條的想法；這兩個裡沒有。

## 您現在會做的事

- 在一份不寫程式碼的人也能評斷的詞條裡，說出程式的一個想法是什麼，並認可它。
- 分清 `four-loops check` 的錯誤和等候您的事：前者要修復，後者要決定。
- 讀懂關於穿牆匯入的那則訊息，並在 `syncs/` 裡給兩個想法之間的反應一個位置。
- 說出檢查看不見什麼：一個想法已有型別，又添了第二個，而其間沒有任何匯入。

## 接下來去哪裡

放代理人進來之前，先開啟 `AGENTS.md`，開頭幾行是留給您寫的。請在那裡用一句話說明，這個程式為人做什麼。把稱 *Order* 為範例的那幾行刪掉，因為您已經把它認作自己的了。

- *Basket* 是您憑自己所知，獨自寫成的。下一個想法，也許是配送，請與代理人坐下來一起寫：[給已有概念的專案新增概念](../how-to/add-a-concept.md)會領著您，一路走到您的 *yes*。
- 想看求解器如何找出一句話裡的漏洞，請學下一課，[一個已有的 Rust 專案](an-existing-project-in-rust.md)。
- 與代理人共事一天會發生什麼，four-loops 的哪一部分做哪件事，見[各部分如何協作](../why/how-the-parts-work-together.md)。

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
