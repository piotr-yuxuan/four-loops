# 您的第一個詞

這一課拿一個不大的程式來練手，其中同一個想法佔了五個型別。您要寫下這個想法是什麼，再看看每個代理人下次碰這段程式碼之前會讀到什麼。這是使用 four-loops 的[三種方式](../../../README.zh-TW.md#選擇您的方式)中的第一種，只用詞語：程式碼一行不搬，除了 `four-loops` 這個程式，什麼也不需要。

大約十分鐘。請備妥 `git` 和 [`four-loops`](../how-to/install-four-loops.md)；Java 和 Python 都用不著，今天也用不著代理人。

```mermaid
flowchart LR
  a["1. 一個程式：<br/>五個型別，一個想法"] --> b["2. 告訴 four-loops<br/>詞語放在哪裡"]
  b --> c["3. 說出這個<br/>想法是什麼"] --> d["4. 由您認可：<br/><b>accept</b>"]
  d --> e["5. 看看代理人<br/>讀到什麼"] --> f["6. 找出別的名字：<br/><b>ask</b>"]
```

凡 `$` 之後的命令，請逐條輸入。輸出列在命令下面，其中 `...` 代表略去的內容，或因機器而異之處。凡列出檔案，路徑都寫在它的上方，請把全文照此存好。

## 1. 認識這個程式

`groceries` 替您買菜，出自三個代理人之手，前後相隔幾個星期。先替它建個資料夾：

```console
$ git init -q groceries
$ cd groceries
```

第一個代理人寫的是：

`src/groceries/basket.py`：

```python
"""What somebody is about to buy."""

from dataclasses import dataclass, field


@dataclass
class Basket:
    items: list[str] = field(default_factory=list)
```

第二個奉命做一個按鈕，把上星期買過的再買一遍：

`src/groceries/again.py`：

```python
"""Last week's shopping, bought again."""

from dataclasses import dataclass


@dataclass
class Cart:
    products: list[str]


class CartManager:
    def buy_again(self, last_week: list[str]) -> Cart:
        return Cart(products=list(last_week))
```

第三個奉命算出要付多少錢：

`src/groceries/checkout.py`：

```python
"""What there is to pay."""

from dataclasses import dataclass


@dataclass
class CartItemDTO:
    name: str
    pence: int


@dataclass
class TrolleyV2:
    lines: list[CartItemDTO]


def to_pay(trolley: TrolleyV2) -> int:
    return sum(line.pence for line in trolley.lines)
```

```console
$ git add -A
$ git commit -q -m "Do the shopping"
```

**思考題 1**。這裡什麼也沒壞。這些型別當中，有幾個回答的是*我正打算買什麼*這個問題？哪天您把牛奶放進購物籃，再按下那個新按鈕，付的會是哪些東西的錢？

<details><summary>答案</summary>

三個：`Basket`、`Cart` 和 `TrolleyV2`。`CartManager` 和 `CartItemDTO` 隨之而來；同一份清單，也就有了 `items`、`products` 和 `lines` 三個叫法。

牛奶在 `Basket` 裡，上星期的雞蛋在 `Cart` 裡。有人把哪一個轉成 `TrolleyV2`，您付的就是哪一個的錢；至於該轉哪一個，沒有人決定過。每個型別都合乎作者的本意，所以測試全部通過。

</details>

## 2. 告訴 four-loops 詞語放在哪裡

專案的詞語得有個安身之處。寫一行設定，指明在哪裡：

`four-loops.toml`：

```toml
concepts = "docs/words"
```

此外什麼也沒有指明，所以專案有了詞語，程式碼該放在哪裡，卻沒有規矩。詞語總得有人負責。代理人會依指引去讀一個檔案，請在那裡寫明是誰：

`docs/words/README.md`：

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

在這一課裡，您就是 Ada。

## 3. 說出這個想法是什麼

這樣的想法，four-loops 稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>；說明其含義的檔案，稱為**詞條**<sup>[📚](../lexicon.md#詞條 "entry")</sup>。存下這一份時，請順便讀一遍。裡面沒有程式碼，每一句話，不是程式設計師也能評斷：

`docs/words/basket/CONCEPT.md`：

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

- **用途**（Purpose）講這個想法是做什麼的，講給從沒見過這個程式的人聽。
- **運作原理**（Operational principle）用一個小故事，講它怎樣派上用場。
- **要避開的詞**（Words to avoid），都是代理人會順手拿來用的。

**思考題 2**。這份詞條裡，有一句話定下了一件事，那五個型別卻隻字未提。是哪一句？

<details><summary>答案</summary>

*When last week's shopping is bought again, its items join those that are there.*（把上星期買過的再買一遍，其中的商品與籃中已有的合在一起。）第二個代理人只好去猜，它的 `Cart` 便從頭裝起。換一個來，也許會先清空您的購物籃。不等誰去猜，您先在詞條裡把話說定。

</details>

詞條寫好了，卻還不算您的：是不是您寫的，four-loops 無從知道。

## 4. 由您認可

`four-loops accept` 先顯示全文，再停在 `>` 處等您。輸入 `yes`，就是說這些句子正是您的意思。*yes* 後面若還寫了話，也一併保存：

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

把詞條和隨之寫下的東西，一起存進 git：

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

要看的是最後一行。論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>（*claims*）和牆<sup>[📚](../lexicon.md#牆 "wall")</sup>（*walls*）屬於另外兩種方式，這個專案兩樣都沒有。

**思考題 3**。下個月，有個代理人把 *its items join those that are there*（其中的商品與籃中已有的合在一起）改成 *they take the place of those that are there*（取代籃中已有的），提交時還寫了一則清清楚楚的說明。您從哪裡得知？

<details><summary>答案</summary>

從 `four-loops check`，下次一執行便知。您的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>裡，存著您點頭時那份文字的指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>；文字一有出入，就會顯示 `Basket changed since` 和您認可的日期（意思是自那天起已有改動），並等候您。改得對不對，只有您能說，所以檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>照樣通過。其餘的道理，見[為什麼只有您能認可含義](../why/why-only-you-accept.md)。

</details>

## 5. 看看代理人讀到什麼

您一點頭，`AGENTS.md` 裡也添了一行；程式代理人一啟動，讀的就是這個檔案：

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

這一行之上還有幾條規矩，凡是只用詞語的專案都一樣。其中一條若是早有，或許就攔住了第二個代理人，還有第三個：

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

這個詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>不靠手工編輯：它依詞條寫成，一旦脫節，檢查便會指出。

專案裡，或其上層某個資料夾裡，若有 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md`，Claude Code 便讀它，不讀 `AGENTS.md`，除非其中有一行寫著 `@AGENTS.md`。`groceries` 自己一個也沒有。

## 6. 找出別的名字

詞語已經對了，程式碼還沒跟上。問一問，哪裡還在用別的說法：

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/again.py:7: Cart (class)
src/groceries/again.py:11: CartManager (class)
src/groceries/checkout.py:7: CartItemDTO (class)
$ four-loops ask trolley
*Basket* (docs/words/basket/) avoids *trolley*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/checkout.py:13: TrolleyV2 (class)
```

先給含義，再列出程式碼裡的每一處。代理人命名之前，也可以這樣問一問。

**思考題 4**。`Cart` 和 `TrolleyV2`，大可在各自的檔案裡都改名為 `Basket`。為什麼這樣還不夠？

<details><summary>答案</summary>

那樣仍是一個想法三個型別，只是如今同用一個名字，反而更難看出來。按鈕和收銀台，都得用已有的那個 `Basket`。

</details>

於是五個型別去掉四個。按鈕把上星期的商品放進購物籃，正如詞條所說：

`src/groceries/again.py`：

```python
"""Last week's shopping, bought again."""

from groceries.basket import Basket


def buy_again(basket: Basket, last_week: list[str]) -> None:
    basket.items.extend(last_week)
```

收銀台則把籃裡的東西加起來：

`src/groceries/checkout.py`：

```python
"""What there is to pay."""

from groceries.basket import Basket


def to_pay(basket: Basket, pence: dict[str, int]) -> int:
    return sum(pence[item] for item in basket.items)
```

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
$ git commit -q -a -m "Buy and pay for what is in the basket"
```

再沒有哪個名字含有這個詞了。如今您付的是牛奶和雞蛋的錢，螢幕上的購物籃裡，也正是這兩樣。

## 學會了什麼

- **給任何專案寫下第一個詞**：一行設定，一份詞條，再由您點一次頭。
- **看到代理人讀的是什麼**，並找出程式碼在哪裡另有一套說法。
- **全部撤走**：`four-loops.toml`、`docs/words/`、`.four-loops/`、`AGENTS.md` 裡夾在兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>之間的詞彙頁，以及紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup> `.git/four-loops/`。除此之外，什麼也沒有寫過。

在自己的專案裡，請只挑一個詞，就挑代理人眼下總是弄錯的那個，不要多。然後：

- [只用詞語](../how-to/take-the-words-alone.md)講的是，專案若還有別人的份，怎樣把詞語放在 git 之外，只留給自己。
- [一個新的 Python 專案](a-new-project-in-python.md)接著講第二種方式：每個想法在程式碼裡也各有一處安身。
- [它帶來什麼](../why/what-it-brings.md)說明這一切之中，哪些是測量過的。

<!-- translates eb458161f6b8afadf462fd710cf2d5b1de2d56bd -->
