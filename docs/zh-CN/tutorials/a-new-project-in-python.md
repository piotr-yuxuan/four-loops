# 一个新的 Python 项目

学完这一课，您就能用平实的话，说出程序里的一个想法是什么；能让每个智能体动笔之前先读到这些话；两个想法相遇时，也能说出一段代码该归何处。拿来练手的，是一个不大的买菜程序：由您亲手来写，撞上两个想法之间的墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，再在恰当的地方把两者接起来。

程序的每个想法，four-loops 都存有一段短文，编程智能体动笔之前先读。使用的方式有[三种](../../../README.zh-CN.md#选择您的方式)，后一种总包含前一种：

- **词语**：只有短文。[您的第一个词](your-first-word.md)教的是这一种，课也短些。
- **词语和墙**：每个想法还各有一个文件夹，凡有导入从一个通往另一个，检查<sup>[📚](../lexicon.md#检查 "check")</sup>都会找出来。**本课教的就是这一种**。
- **词语、墙和论断**<sup>[📚](../lexicon.md#论断 "claim")</sup>：另有一个求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，设法推翻短文里的某些句子。[一个已有的 Rust 项目](an-existing-project-in-rust.md)教的是这一种。

大约半小时。请备好 `git`、`make`、Python 3.11 或更新的版本，以及 `four-loops`，连同它的 Java 和 Alloy（[安装 four-loops](../how-to/install-four-loops.md)）。墙用不着后两样，但新项目自带的示例里有论断，缺了这两样，下面的第一次检查便通不过。今天用不着智能体，对 four-loops 一无所知也无妨。

全课的路线如下：

```mermaid
flowchart LR
  accept["认可项目<br/>自带的想法"] --> write["写下第二个<br/>想法的短文"]
  write --> cross["写它的代码：<br/>检查不通过"]
  cross --> join["把两个想法<br/>接起来：<br/>检查通过"]
  join --> run["运行程序"]
```

凡 `$` 之后的命令，请逐条输入。输出列在命令下面，其中 `...` 代表略去的内容，或因机器而异之处。凡列出文件，路径都写在它的上方，请把全文照此存好。途中有六道思考题，每道的答案，下一步都用得着，所以请先自己作答，再打开来看。

## 开始这个项目

建一个带 git 仓库的文件夹，进去，再让 four-loops 建好一个 Python 项目：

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

所建的文件，都一一列出了。今天要紧的有三处：

- `src/groceries/` 是程序本身，每个想法一个文件夹。眼下只有一个，`order/`。
- `AGENTS.md`，编程智能体最先读的就是它。
- `four-loops.toml` 告诉 four-loops 该往哪里找：

```console
$ cat four-loops.toml
# Where four-loops finds this project's concepts; the paths are from this file.
concepts = "src/groceries"
syncs = "src/groceries/syncs"
shared = "src/groceries/shared"
```

到这里，样样都已能用。让项目自查一遍：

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

先跑的是测试，再是 `four-loops check`。检查通过了，还说有一件事在等候负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>。负责人就是您。论断（*claims*）是求解器设法推翻过的句子，那是[改日](../why/what-a-claim-is-worth.md)的话题。墙（*walls*）立在想法与想法之间，下面您就要撞上一堵。

把这个开头存进 git：

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## 读一个想法，加以认可

等候您的是 *Order*，即订单，项目自带的那个想法。这样的想法，four-loops 称为**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>；说明其含义的文件，称为**词条**<sup>[📚](../lexicon.md#词条 "entry")</sup>。请把这一份从头读到尾：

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

里面没有代码，每一句话，不是程序员也能评断。用途（Purpose）讲订单是做什么用的。*运作原理*（Operational principle）用一个小故事，讲它怎样派上用场。最后一节讲的，是程序的其他部分一概不得插手的事：决定一张订单付没付钱。

**思考题 1**。有人要智能体显示上次买菜花了多少钱。智能体正要写一个函数 `purchase_status`，返回 `"paid"`、`"pending"` 或 `"partly paid"`。这份词条里，有哪几行与之抵触？

<details><summary>答案</summary>

有三处。

- **名字**：*purchase: say order*（不说 purchase，说 order），以及 *status: say payment*（不说 status，说 payment）。
- **答案**：一张订单要么付过钱了，而且*只付一次*，要么等着付。没有 *partly paid*（付了一部分）这一说。
- **地方**：*Deciding whether an order is paid*（决定一张订单付没付钱）只在 *Order* 里做，别处一概不做。所以别处的函数可以向订单查问付款，却不可以自己编一个答案。

若想让订单分两次付清，先要改的是词条，改不改由您决定。

</details>

您的程序需要这个想法吗？需要。买菜，无非是下一张订单，再把钱付了；付了多少，您总会想知道。那就用 `four-loops accept` 认可它。

这条命令会占满屏幕，最先出来的，并不是您刚读过的那一份。显示的文件有两个。第一个是 `CONCEPT.als`，写的是论断，供求解器用，您不必读。第二个才是词条本身。求解器的结论写在两者之上，*its claims hold*（其论断成立），并注明这些论断引用了几个句子。其余的句子没有谁试过，要由您来评断。

然后命令停在 `>` 处等您。输入 `yes`，就是说词条里的句子正是您的意思：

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

最后打印的一行是一条命令，可把您的认可<sup>[📚](../lexicon.md#认可 "accept")</sup>存进 git，照贴亦可。自上次提交以来，别的什么也没有变，下面这样写效果相同，还短些：

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

从此，*Order* 是什么意思，以您认可的为准。项目里的每一段短文，都要这样走一遭：

```mermaid
stateDiagram-v2
  direction LR
  state "等候您" as awaits
  state "已认可" as accepted
  [*] --> awaits: 您或智能体<br/>写下一段短文
  awaits --> accepted: 您读过，<br/>输入 yes
  accepted --> awaits: 有个词变了，或<br/>智能体另作提议
```

等候您的是决定，不是错误，所以两种状态下 `check` 都通过。智能体若有提议，便写在词条旁边的文件 `CONCEPT.proposed.md` 里；您再次输入 `yes` 之前，认可过的那份照旧有效。为什么哪个智能体都不得替您输入，见[为什么只有您能认可含义](../why/why-only-you-accept.md)。

## 写下自己的一个想法

程序还有第二个想法，没有人替您写过：您正打算买的东西。在多数商店的程序里，它有五个名字。请新建一个文件夹，亲手写下它的词条，好让它在这里只有一个。标题就用您刚读过的那几个。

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

**思考题 2**。购物篮里有牛奶，上星期您买过牛奶和鸡蛋。现在把上星期的再买一遍。照您的词条，购物篮显示什么，您付的又是哪些东西的钱？

<details><summary>答案</summary>

两盒牛奶，加上鸡蛋：上星期的商品 *join those that are there*（与篮中已有的合在一起）。购物篮显示什么，您就付什么，所以付的正是这些的钱。第二盒牛奶若是多了，您看得见，拿出来就是。

若不写明，智能体就得一样一样去猜。下面要写的测试，会让程序守住这几条。

</details>

现在把这个新词交给智能体。`four-loops page` 在 `AGENTS.md` 里添上一行，又在词条旁边放一个文件：哪个智能体打开这个文件夹，整份词条便送到它面前。

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

凡在此处开工的智能体，动笔之前都会读到这一行。

**思考题 3**。这份词条，字字都是您亲手写的。再检查一次，还会有什么等候您吗？

<details><summary>答案</summary>

有，*Basket* 在等。four-loops 只看到文件里有一段文字，无从知道出自谁手：您、智能体，还是同事。不论谁写的，经您认可，才算您的。

</details>

再检查一次：

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

照先前那样认可：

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

写在 *yes* 后面的话会一并保存，留待您哪天纳闷当初为何如此。程序现在有两个想法，各在一个文件里，一分钟便可读完；第二个还没有代码。

## 写代码，撞上一堵墙

从这里往下，本来是智能体的活。今天请您自己扮一回智能体，看看会遇上什么。派下来的差事是：*让人能为买的东西付钱*。头一个念头，是新建一个类型 `CheckoutCart`，也许再配一个 `TransactionManager`。可是您读过 `AGENTS.md`：这里的说法是 *basket*（购物篮）和 *payment*（付款），什么算付过钱，由 *Order* 决定。于是您把 *Order* 的 `Order` 和 `Payment`，取到正在写的地方来：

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

写得整整齐齐，也跑得起来。

**思考题 4**。代码用的是 *order* 和 *payment*，合乎规矩。可是有一行所做的事，*Order* 的词条写明只归 *Order* 做。是哪一行？

<details><summary>答案</summary>

是最后一个函数里的 `order.pay(Payment(...))`：这样一来，一张订单算不算付过钱，就由购物篮说了算。要写这一行，文件得导入 *Order* 的两个名字；检查看得见的，正是这个。

</details>

看看项目怎么说：

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/groceries/basket/__init__.py:10: 2 imports cross the wall between basket and order: `groceries.order.Order`, `groceries.order.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 2 imports read, 1 file in no concept's folder: src/groceries/__init__.py
failed: 1 error
```

两处导入，一个过错。任何两个概念之间都有一堵**墙**：这边的代码，绝不导入那边的。有了这一行，往后谁要读、要测、要改 *Basket*，都离不开 *Order* 了。

错误上方的那条附注说的是杂务，检查不会因此失败。文件夹里如今有了代码，four-loops 替另一个工具写的那个文件，也得把它算进去：过一会儿让 `four-loops page` 去办。

**思考题 5**。假如当初照头一个念头去做，在 `basket/` 里写了 `CheckoutCart` 和 `TransactionManager`，什么也没有导入，检查会怎么说？

<details><summary>答案</summary>

一声不吭，照样通过。没有导入穿墙，检查便无从看见；而*我正打算买什么*和*我付了多少钱*这两个问题，在程序里各有了两处答案。

防备这种事，靠的是词语。智能体先在 `AGENTS.md` 里读到 *Basket* 和 *Order* 那两行；在 Claude Code 里，新添的类型，名字若含有 *cart* 或 *transaction*，它还会收到提醒。两者都只告知，不阻拦。无人告知，后果如何，见[一个想法，一个名字](../why/one-idea-one-name.md)。

</details>

## 让两个想法相遇

这类代码该放在哪里，那条消息已经说了；至于这一段是什么，留给您来说。用平实的话讲，就是：*订单付了钱，购物篮便清空*。

**思考题 6**。这句话属于 *Basket*，属于 *Order*，还是都不属于？把两个想法轮流拿掉一个，看看剩下的是否仍然说得通。

<details><summary>答案</summary>

都不属于。店家靠电话接单，没有购物篮，*Order* 照样说得通；程序从不收钱，*Basket* 也照样说得通。这个程序把两者合在一起，才有了这句话，所以得另给它一处地方。

</details>

一个想法对另一个想法的这种反应，叫作**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，放在 `four-loops.toml` 里以 `syncs` 指明的文件夹中，那里的代码可以导入两者。`src/groceries/` 之下的三处地方，如下图所示，每个箭头都是一处导入：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的文件夹不得互相导入。一个名为 paying_empties_it 的同步放在另设的文件夹里，可以导入两者。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

先让 *Basket* 只管唯有它知道的事：篮里有什么。用下面这些覆盖先前写的：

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

再把那句话写成代码，文件就以它命名：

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

让两者说话算话。下面的测试，头两个是您词条里的句子，第三个是那个同步：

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

four-loops 依文件夹生成的东西，让它重写一遍，再让项目自查：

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

通过了。您写的是代码，没有改动任何含义，所以也没有什么在等候您。每个想法如今都只占一处，两者之间发生的事也一样。哪天您决定，店里缺货的东西应当留在购物篮里，自然知道该打开哪个文件。

## 运行一遍

程序还缺一条命令。下面这条往购物篮里放东西，付钱，再打印出付了哪些东西的钱。它不属于任何概念，所以放在各概念文件夹的旁边，从那里可以导入其中任何一个：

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

买面包和牛奶：

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

看见什么，付的就是什么，这是 *Basket* 的词条许诺的；只付一次，这是 *Order* 的词条许诺的。

然后把成果存好：

```console
$ make check
...
walls: 7 files and 5 imports read, 2 files in no concept's folder: src/groceries/__init__.py, src/groceries/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Pay for what is in the basket"
$ git status --short
```

*in no concept's folder*（不在任何概念的文件夹里）的两个文件，一个是您刚写的命令；一个是 `src/groceries/__init__.py`，项目自带，里面只有寥寥几个字。这不是错误。这类文件里，说不定哪一个就藏着没有词条的想法，所以只要为数不多，检查便会一一列出；这两个里没有。

## 学会了什么

- 写一份词条，说出程序的一个想法是什么，让不写代码的人也能评断；然后认可它。
- 分清 `four-loops check` 的错误和等候您的事：前者要修复，后者要决定。
- 读懂导入穿墙时的那条消息，并把两个想法之间的反应安置在 `syncs/` 里。
- 说出检查看不见什么：一个想法已有类型，又添了第二个，而其间没有任何导入。

## 接下来去哪里

放智能体进来之前，先打开 `AGENTS.md`，开头几行是留给您写的。请在那里用一句话说明，这个程序替人做什么。*Order* 您已经认作自己的，称它为示例的那几行，也请删掉。

- *Basket* 是您凭自己所知，独自写成的。下一个想法，也许是配送，请与智能体坐下来一起写：[给已有概念的项目添加概念](../how-to/add-a-concept.md)会领着您，一路走到点头为止。
- 想看求解器如何找出一句话里的漏洞，请学下一课，[一个已有的 Rust 项目](an-existing-project-in-rust.md)。
- 与智能体共事一天，会遇上些什么，four-loops 的各部分又各管哪件事，见[各部分如何协作](../why/how-the-parts-work-together.md)。

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
