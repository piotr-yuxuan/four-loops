# 您的第一個詞

這一課拿一個不大的程式來練手，其中同一個想法佔了五個型別。您要寫下這個想法是什麼，再看看每個代理人下次碰這段程式碼之前會讀到什麼。這是使用 four-loops 的[三種方式](../../../README.zh-TW.md#選擇您的方式)中的第一種，只用詞語：程式碼一行不搬，除了 `four-loops` 這個程式，什麼也不需要。

大約十分鐘。您需要 `git` 和 [`four-loops`](../how-to/install-four-loops.md)；Java 和 Python 都用不著，今天也用不著代理人。

```mermaid
flowchart LR
  a["1. 一個程式：<br/>五個型別，一個想法"] --> b["2. 告訴 four-loops<br/>詞語放在哪裡"]
  b --> c["3. 說出這個<br/>想法是什麼"] --> d["4. 把它認作您的：<br/><b>accept</b>"]
  d --> e["5. 看看代理人<br/>讀到什麼"] --> f["6. 找出別的名字：<br/><b>ask</b>"]
```

凡 `$` 之後的命令，請逐條輸入。輸出列在命令下面，其中 `...` 代表略去的內容，或因機器而異之處。凡列出檔案之處，請把全文存到它上方所寫的路徑。

## 1. 認識這個程式

`groceries` 替您買菜。它出自三個代理人之手，前後相隔幾個星期。先建它的資料夾：

```console
$ git init -q groceries
$ cd groceries
```

第一個代理人寫了這些：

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

**思考題 1**。這裡沒有一處是壞的。這些型別當中，有幾個回答的是*我正打算買什麼*這個問題？哪天您把牛奶放進購物籃，再按下那個新按鈕，您付的會是什麼的錢？

<details><summary>答案</summary>

三個：`Basket`、`Cart` 和 `TrolleyV2`。`CartManager` 和 `CartItemDTO` 是跟著它們來的；同一份清單，也隨之有了 `items`、`products` 和 `lines` 三個叫法。

牛奶在 `Basket` 裡，上星期的雞蛋在 `Cart` 裡。兩者之中，誰被人轉成 `TrolleyV2`，您付的就是誰的錢；至於該是誰，沒有人決定過。測試全部通過，因為每個型別所做的，都是其作者的本意。

</details>

## 2. 告訴 four-loops 詞語放在哪裡

專案的詞語得有個安身之處。一行設定便指明了：

`four-loops.toml`：

```toml
concepts = "docs/words"
```

它別的什麼也沒有指明，所以這個專案有了詞語，至於程式碼該放在哪裡，則沒有規矩。詞語總得有人負責。請在代理人會被引去讀的那個檔案裡，寫明是誰：

`docs/words/README.md`：

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

在這一課裡，您就是 Ada。

## 3. 說出這個想法是什麼

four-loops 把這個想法稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>，把說明其含義的檔案稱為**詞條**<sup>[📚](../lexicon.md#詞條 "entry")</sup>。存下這一份時，請順便讀一遍。裡面沒有程式碼，也沒有唯獨程式設計師才能評斷的東西：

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
- **運作原理**（Operational principle）是一個小故事，講它如何盡其職。
- **要避開的詞**（Words to avoid），是代理人會順手拿來用的那些。

**思考題 2**。這份詞條裡，有一句話定下了一件事，而那五個型別在哪裡都沒有說過。是哪一句？

<details><summary>答案</summary>

*When last week's shopping is bought again, its items join those that are there.*（把上星期買過的再買一遍時，其中的商品併入已在籃中的。）第二個代理人只好去猜，它的 `Cart` 從頭裝起。換作另一個，或許會先把您的購物籃清空。詞條就是讓您趕在別人猜測之前，把話說定的地方。

</details>

詞條寫好了，卻還不是您的：four-loops 無從知道，寫它的是您。

## 4. 把它認作您的

`four-loops accept` 把全文給您看一遍，然後在 `>` 處等著。輸入 `yes`，就是說這些句子正是您的意思。*yes* 之後的話，會一併保存：

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

把它存進 git，連同隨之寫下的東西：

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

要看的是最後一行。論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>（*claims*）和牆<sup>[📚](../lexicon.md#牆 "wall")</sup>（*walls*）屬於另外兩種方式，這個專案兩樣都沒有。

**思考題 3**。下個月，有個代理人把 *its items join those that are there*（其中的商品併入已在籃中的）改成 *they take the place of those that are there*（它們取代已在籃中的），提交時還寫了一則清清楚楚的說明。什麼會告訴您？

<details><summary>答案</summary>

`four-loops check` 會，在它下一次執行的時候。您的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>裡，存著您點頭時那份文字的指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>；文字一有不同，就會顯示 `Basket changed since`，後面跟著您認可的日期（意思是自那天起已有改動），並等候您。檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>照樣通過，因為改得對不對，只有您能說。其餘的，見[為什麼只有您能認可含義](../why/why-only-you-accept.md)。

</details>

## 5. 看看代理人讀到什麼

您點頭的同時，`AGENTS.md` 裡也寫下了一行；程式代理人一啟動，讀的就是這個檔案：

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

這一行之上還有幾條規矩，凡是只用詞語的專案都一樣。其中一條，或許本可攔住第二個代理人，還有第三個：

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

這個詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>不由人手編輯：它是依據詞條寫成的，一旦脫節，檢查會說出來。

凡專案裡，或其上層某個資料夾裡，有 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md`，Claude Code 讀的就是它，而不是 `AGENTS.md`，除非其中有一行寫著 `@AGENTS.md`。`groceries` 自己一個也沒有。

## 6. 找出別的名字

詞語已經對了，程式碼還沒有。問一問，哪裡還在用別的說法：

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

它先給出含義，再列出程式碼裡的每一處。代理人給東西命名之前，也可以這樣問。

**思考題 4**。您可以在各自的檔案裡，把 `Cart` 和 `TrolleyV2` 都改名為 `Basket`。為什麼這還不夠？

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

再沒有哪個名字含有這個詞了。如今牛奶和雞蛋您都付了錢，兩樣也都在您螢幕上的購物籃裡。

## 您現在會做的事

- **給任何專案寫下第一個詞**：一行設定，一份詞條，您點一次頭。
- **讀到您的代理人所讀的東西**，並找出程式碼在哪裡說的是另一套。
- **把它全部撤走**：`four-loops.toml`、`docs/words/`、`.four-loops/`、`AGENTS.md` 裡從一個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>到另一個標記的詞彙頁，以及紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup> `.git/four-loops/`。除此之外，什麼也沒有寫過。

在您自己的專案裡，只挑一個詞，就挑代理人眼下總是弄錯的那個，不要多。然後：

- [只用詞語](../how-to/take-the-words-alone.md)講專案也屬於別人時，如何把詞語留給自己，放在 git 之外。
- [一個新的 Python 專案](a-new-project-in-python.md)接著講第二種方式：每個想法在程式碼裡也各有一處。
- [它帶來什麼](../why/what-it-brings.md)講這一切之中，測量過的有哪些。

<!-- translates eb458161f6b8afadf462fd710cf2d5b1de2d56bd -->
