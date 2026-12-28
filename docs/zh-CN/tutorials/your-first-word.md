# 您的第一个词

这一课拿一个不大的程序来练手，其中同一个想法占了五个类型。您要写下这个想法是什么，再看看每个智能体下次碰这段代码之前会读到什么。这是使用 four-loops 的[三种方式](../../../README.zh-CN.md#选择您的方式)中的第一种，只用词语：代码一行不搬，除了 `four-loops` 这个程序，什么也不需要。

大约十分钟。您需要 `git` 和 [`four-loops`](../how-to/install-four-loops.md)；Java 和 Python 都用不着，今天也用不着智能体。

```mermaid
flowchart LR
  a["1. 一个程序：<br/>五个类型，一个想法"] --> b["2. 告诉 four-loops<br/>词语放在哪里"]
  b --> c["3. 说出这个<br/>想法是什么"] --> d["4. 把它认作您的：<br/><b>accept</b>"]
  d --> e["5. 看看智能体<br/>读到什么"] --> f["6. 找出别的名字：<br/><b>ask</b>"]
```

凡 `$` 之后的命令，请逐条输入。输出列在命令下面，其中 `...` 代表略去的内容，或因机器而异之处。凡列出文件之处，请把全文存到它上方所写的路径。

## 1. 认识这个程序

`groceries` 替您买菜。它出自三个智能体之手，前后相隔几个星期。先建它的文件夹：

```console
$ git init -q groceries
$ cd groceries
```

第一个智能体写了这些：

`src/groceries/basket.py`：

```python
"""What somebody is about to buy."""

from dataclasses import dataclass, field


@dataclass
class Basket:
    items: list[str] = field(default_factory=list)
```

第二个奉命做一个按钮，把上星期买过的再买一遍：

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

第三个奉命算出要付多少钱：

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

**思考题 1**。这里没有一处是坏的。这些类型当中，有几个回答的是*我正打算买什么*这个问题？哪天您把牛奶放进购物篮，再按下那个新按钮，您付的会是什么的钱？

<details><summary>答案</summary>

三个：`Basket`、`Cart` 和 `TrolleyV2`。`CartManager` 和 `CartItemDTO` 是跟着它们来的；同一份清单，也随之有了 `items`、`products` 和 `lines` 三个叫法。

牛奶在 `Basket` 里，上星期的鸡蛋在 `Cart` 里。两者之中，谁被人转成 `TrolleyV2`，您付的就是谁的钱；至于该是谁，没有人决定过。测试全部通过，因为每个类型所做的，都是其作者的本意。

</details>

## 2. 告诉 four-loops 词语放在哪里

项目的词语得有个安身之处。一行设置便指明了：

`four-loops.toml`：

```toml
concepts = "docs/words"
```

它别的什么也没有指明，所以这个项目有了词语，至于代码该放在哪里，则没有规矩。词语总得有人负责。请在智能体会被引去读的那个文件里，写明是谁：

`docs/words/README.md`：

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

在这一课里，您就是 Ada。

## 3. 说出这个想法是什么

four-loops 把这个想法称为**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>，把说明其含义的文件称为**词条**<sup>[📚](../lexicon.md#词条 "entry")</sup>。存下这一份时，请顺便读一遍。里面没有代码，也没有唯独程序员才能评断的东西：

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

- **用途**（Purpose）讲这个想法是做什么的，讲给从没见过这个程序的人听。
- **运作原理**（Operational principle）是一个小故事，讲它如何尽其职。
- **要避开的词**（Words to avoid），是智能体会顺手拿来用的那些。

**思考题 2**。这份词条里，有一句话定下了一件事，而那五个类型在哪里都没有说过。是哪一句？

<details><summary>答案</summary>

*When last week's shopping is bought again, its items join those that are there.*（把上星期买过的再买一遍时，其中的商品并入已在篮中的。）第二个智能体只好去猜，它的 `Cart` 从头装起。换作另一个，或许会先把您的购物篮清空。词条就是让您赶在别人猜测之前，把话说定的地方。

</details>

词条写好了，却还不是您的：four-loops 无从知道，写它的是您。

## 4. 把它认作您的

`four-loops accept` 把全文给您看一遍，然后在 `>` 处等着。输入 `yes`，就是说这些句子正是您的意思。*yes* 之后的话，会一并保存：

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

把它存进 git，连同随之写下的东西：

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

要看的是最后一行。论断<sup>[📚](../lexicon.md#论断 "claim")</sup>（*claims*）和墙<sup>[📚](../lexicon.md#墙 "wall")</sup>（*walls*）属于另外两种方式，这个项目两样都没有。

**思考题 3**。下个月，有个智能体把 *its items join those that are there*（其中的商品并入已在篮中的）改成 *they take the place of those that are there*（它们取代已在篮中的），提交时还写了一条清清楚楚的说明。什么会告诉您？

<details><summary>答案</summary>

`four-loops check` 会，在它下一次运行的时候。您的认可<sup>[📚](../lexicon.md#认可 "accept")</sup>里，存着您点头时那份文字的指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>；文字一有不同，就会显示 `Basket changed since`，后面跟着您认可的日期（意思是自那天起已有改动），并等候您。检查<sup>[📚](../lexicon.md#检查 "check")</sup>照样通过，因为改得对不对，只有您能说。其余的，见[为什么只有您能认可含义](../why/why-only-you-accept.md)。

</details>

## 5. 看看智能体读到什么

您点头的同时，`AGENTS.md` 里也写下了一行；编程智能体一启动，读的就是这个文件：

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

这一行之上还有几条规矩，凡是只用词语的项目都一样。其中一条，或许本可拦住第二个智能体，还有第三个：

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

这个词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>不由人手编辑：它是依据词条写成的，一旦脱节，检查会说出来。

凡项目里，或其上层某个文件夹里，有 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md`，Claude Code 读的就是它，而不是 `AGENTS.md`，除非其中有一行写着 `@AGENTS.md`。`groceries` 自己一个也没有。

## 6. 找出别的名字

词语已经对了，代码还没有。问一问，哪里还在用别的说法：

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

它先给出含义，再列出代码里的每一处。智能体给东西命名之前，也可以这样问。

**思考题 4**。您可以在各自的文件里，把 `Cart` 和 `TrolleyV2` 都改名为 `Basket`。为什么这还不够？

<details><summary>答案</summary>

那样仍是一个想法三个类型，只是如今同用一个名字，反而更难看出来。按钮和收银台，都得用已有的那个 `Basket`。

</details>

于是五个类型去掉四个。按钮把上星期的商品放进购物篮，正如词条所说：

`src/groceries/again.py`：

```python
"""Last week's shopping, bought again."""

from groceries.basket import Basket


def buy_again(basket: Basket, last_week: list[str]) -> None:
    basket.items.extend(last_week)
```

收银台则把篮里的东西加起来：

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

再没有哪个名字含有这个词了。如今牛奶和鸡蛋您都付了钱，两样也都在您屏幕上的购物篮里。

## 您现在会做的事

- **给任何项目写下第一个词**：一行设置，一份词条，您点一次头。
- **读到您的智能体所读的东西**，并找出代码在哪里说的是另一套。
- **把它全部撤走**：`four-loops.toml`、`docs/words/`、`.four-loops/`、`AGENTS.md` 里从一个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>到另一个标记的词汇页，以及纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup> `.git/four-loops/`。除此之外，什么也没有写过。

在您自己的项目里，只挑一个词，就挑智能体眼下总是弄错的那个，不要多。然后：

- [只用词语](../how-to/take-the-words-alone.md)讲项目也属于别人时，如何把词语留给自己，放在 git 之外。
- [一个新的 Python 项目](a-new-project-in-python.md)接着讲第二种方式：每个想法在代码里也各有一处。
- [它带来什么](../why/what-it-brings.md)讲这一切之中，测量过的有哪些。

<!-- translates eb458161f6b8afadf462fd710cf2d5b1de2d56bd -->
