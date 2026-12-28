# 一个新的 Python 项目

学完这一课，您能用平实的话说出程序里的一个想法是什么，能让每个智能体动笔之前先读到这些话，也能在两个想法相遇时，说出一段代码该归何处。拿来练手的，是一个不大的买菜程序：您亲手写它，撞上两个想法之间的墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，再在恰当的地方把它们接起来。

four-loops 为程序的每个想法保存一段短文，编程智能体动笔之前先读它。使用的方式有[三种](../../../README.zh-CN.md#选择您的方式)，后一种总包含前一种：

- **词语**：只有短文。[您的第一个词](your-first-word.md)教的是这一种，也是较短的一课。
- **词语和墙**：每个想法还有自己的文件夹，凡是从一个通往另一个的导入，检查<sup>[📚](../lexicon.md#检查 "check")</sup>都会找出来。**本课教的就是这一种**。
- **词语、墙和论断**<sup>[📚](../lexicon.md#论断 "claim")</sup>：另有一个求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，设法推翻短文里的某些句子。[一个已有的 Rust 项目](an-existing-project-in-rust.md)教的是这一种。

大约半小时。您需要 `git`、`make`、Python 3.11 或更新的版本，以及 `four-loops`，连同它的 Java 和 Alloy（[安装 four-loops](../how-to/install-four-loops.md)）。墙用不着后两样，但新项目自带的示例里有论断，没有它们，下面的第一次检查便通不过。今天不需要智能体，也不需要对 four-loops 有任何了解。

全课的路线如下：

```mermaid
flowchart LR
  accept["认可项目<br/>自带的想法"] --> write["写下第二个<br/>想法的短文"]
  write --> cross["写它的代码：<br/>检查不通过"]
  cross --> join["把两个想法<br/>接起来：<br/>检查通过"]
  join --> run["运行程序"]
```

凡 `$` 之后的命令，请逐条输入。输出列在命令下面，其中 `...` 代表略去的内容，或因机器而异之处。凡列出文件之处，请把全文存到它上方所写的路径。途中有六道思考题：请先自己作答，再打开答案，因为下一步就建立在它上面。

## 开始这个项目

建一个文件夹，里面放一个 git 仓库，进去，然后请 four-loops 给您一个 Python 项目：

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

它列出了自己所建的每个文件。今天要紧的有三处：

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

一切已经能用。请项目自查一遍：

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

先跑的是测试，然后是 `four-loops check`。它通过了，并说有一件事在等候负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>。负责人就是您。论断（*claims*）是求解器设法推翻过的句子，那是[改日](../why/what-a-claim-is-worth.md)的话题。墙（*walls*）立在想法与想法之间，下面您就要撞上一堵。

把这个开端存进 git：

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## 读一个想法，把它认作您的

等候您的是 *Order*，即订单，项目自带的那个想法。four-loops 把这样的想法称为**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>，把说明其含义的文件称为**词条**<sup>[📚](../lexicon.md#词条 "entry")</sup>。请把这一份从头读到尾：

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

里面没有代码，也没有唯独程序员才能评断的东西。用途（Purpose）讲订单是做什么用的。*运作原理*（Operational principle）是一个小故事，讲它如何尽其职。最后一节讲的，是程序的其他部分一概不得做的事：决定一张订单付没付钱。

**思考题 1**。有人请智能体显示上次买菜花了多少。它正要写一个函数 `purchase_status`，返回 `"paid"`、`"pending"` 或 `"partly paid"`。这份词条里，哪几行与它相抵触？

<details><summary>答案</summary>

有三处。

- **名字**：*purchase: say order*（不说 purchase，说 order），以及 *status: say payment*（不说 status，说 payment）。
- **答案**：一张订单要么付过钱了，而且*只付一次*，要么等着付。没有 *partly paid*（付了一部分）这一说。
- **地方**：*Deciding whether an order is paid*（决定一张订单付没付钱）只在 *Order* 里做，别处一概不做。所以别处的函数可以向订单询问它的付款，却不可以自己编一个答案。

如果您想要可以分两次付的订单，先要改的是词条，而这该由您决定。

</details>

这是您的程序需要的想法吗？是的。买菜，无非是下一张订单，再把钱付了；而付了多少，您总会想知道。那就用 `four-loops accept` 把它认作您的。

这条命令会占满屏幕，最先出来的，并不是您刚读过的东西。它给您看两个文件。第一个是 `CONCEPT.als`，装的是论断，供求解器用：您不必读。第二个才是词条本身。求解器的结论写在两者之上，*its claims hold*（其论断成立），并注明这些论断引用了几个句子。其余的句子没有谁试过：要由您来评断。

然后命令在 `>` 处等着。输入 `yes`，就是说词条里的句子正是您的意思：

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

它打印的最后一行是一条命令，可把您的认可<sup>[📚](../lexicon.md#认可 "accept")</sup>存进 git，照贴亦可。自上次提交以来，别的什么也没有变，所以下面这样写效果相同，还短些：

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

从此，*Order* 的意思就是您认可的意思。项目里的每一段短文，走的都是同一条路：

```mermaid
stateDiagram-v2
  direction LR
  state "等候您" as awaits
  state "已认可" as accepted
  [*] --> awaits: 您或智能体<br/>写下一段短文
  awaits --> accepted: 您读过它，<br/>输入 yes
  accepted --> awaits: 有个词变了，或<br/>智能体另作提议
```

两种状态下 `check` 都通过，因为等候您的是一项决定，不是一个错误。智能体的提议，写在词条旁边的文件 `CONCEPT.proposed.md` 里；在您再次输入 `yes` 之前，您认可过的那份照旧有效。为什么没有哪个智能体可以替您输入，见[为什么只有您能认可含义](../why/why-only-you-accept.md)。

## 写一个您自己的想法

程序还有第二个想法，这一个没有人替您写过：您正打算买的东西。在多数商店的程序里，它有五个名字。请在一个新文件夹里亲手写下它的词条，让它在这里只有一个。各个标题，就是您刚读过的那些。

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

**思考题 2**。您的购物篮里有牛奶，而上星期您买过牛奶和鸡蛋。现在您把上星期的再买一遍。照您的词条，购物篮显示什么，您付的又是什么的钱？

<details><summary>答案</summary>

两盒牛奶，加上鸡蛋：上星期的商品 *join those that are there*（并入已在篮中的）。您付的正是这些的钱，因为购物篮显示什么，您就付什么。第二盒牛奶若是多了，您看得见，拿出来就是。

若不写明，这几样都得由智能体去猜。下面您要写的测试，会让程序守住它们。

</details>

现在把这个新词交给智能体。`four-loops page` 在 `AGENTS.md` 里为它添上一行，并在词条旁边放一个文件，哪个智能体打开这个文件夹，便把整份词条带到它面前。

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

凡在此处开工的智能体，动笔之前都会读到这一行。

**思考题 3**。这份词条，字字都是您亲手写的。再检查一次，会有什么在等候您吗？

<details><summary>答案</summary>

有，*Basket* 在等。four-loops 在文件里看到一段文字，无从知道是谁写的：您、智能体，还是同事。不论谁写的，您认可之后，它才是您的。

</details>

再检查一次：

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

像先前那样认可它：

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

您的 *yes* 之后的话会一并保存，留待您哪天纳闷当初为何如此。您的程序现在有两个想法，各在一个文件里，一分钟便可读完；第二个还没有代码。

## 写代码，撞上一堵墙

从这里往下，本来是智能体的活。今天请您自己扮一回智能体，看看它会遇上什么。有人请您*让人能为买的东西付钱*。您的第一个念头是新建一个类型 `CheckoutCart`，也许再配一个 `TransactionManager`。可是您读过 `AGENTS.md`：这里的说法是 *basket*（购物篮）和 *payment*（付款），什么付过钱了，由 *Order* 决定。于是您把 *Order* 的 `Order` 和 `Payment`，取到您正在写的地方来：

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

**思考题 4**。代码说的是 *order* 和 *payment*，合乎规矩。可是其中有一行，做了 *Order* 的词条只留给 *Order* 做的事。是哪一行？

<details><summary>答案</summary>

是最后一个函数里的 `order.pay(Payment(...))`：有了它，就成了由购物篮来决定一张订单付过钱了。为了说出这句话，文件导入了 *Order* 的两个名字，而这是检查看得见的。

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

两处导入，一个过错。任何两个概念之间都有一堵**墙**：一个的代码，绝不导入另一个的。单凭这一行，往后谁要读 *Basket*、测它、改它，就都离不开 *Order* 了。

错误上方的那条附注是家务事，不会让检查失败。文件夹里如今有了代码，four-loops 为另一个工具所写的一个文件，也得把它算进去：过一会儿让 `four-loops page` 去办。

**思考题 5**。假设您照第一个念头去做，在 `basket/` 里写了 `CheckoutCart` 和 `TransactionManager`，什么也没有导入。检查会怎么说？

<details><summary>答案</summary>

什么也不说：它会通过。没有穿墙的导入，它便无从看见；而*我正打算买什么*和*我付了多少钱*这两个问题，程序会各在两个地方回答。

防备这种事，您有词语。智能体先在 `AGENTS.md` 里读到 *Basket* 和 *Order* 那两行；在 Claude Code 里，它添加的类型，名字里若含有 *cart* 或 *transaction*，还会得到提醒。两者都告诉它，却都不拦它。[一个想法，一个名字](../why/one-idea-one-name.md)讲的，就是无人告知时的后果。

</details>

## 让两个想法相遇

那条消息说了这类代码该放在哪里，至于它是什么，留给您来说。用平实的话讲，就是：*一张订单付了钱，购物篮便清空*。

**思考题 6**。这句话属于 *Basket*，属于 *Order*，还是都不属于？把两个想法轮流拿掉，看看另一个是否仍然说得通。

<details><summary>答案</summary>

都不属于。一家靠电话订货、没有购物篮的店，*Order* 照样说得通；一个从不收钱的程序，*Basket* 也照样说得通。这句话，是这个程序把两者合在一起才有的，所以它需要自己的地方。

</details>

一个想法对另一个想法作出的这种反应，叫作**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。它住在 `four-loops.toml` 里以 `syncs` 指明的文件夹中，那里的代码可以导入两者。下面是 `src/groceries/` 之下的三处地方，每个箭头都是一处导入：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Basket 和 Order 的文件夹不得互相导入。一个名为 paying_empties_it 的同步放在另设的文件夹里，两者都可以导入。" src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

先让 *Basket* 只留下它独自知道的事：里面有什么。用下面这些覆盖您先前写的：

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

让两者说话算话。这些测试里，头两个是您词条中的句子，第三个是那个同步：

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

让 four-loops 重新写出它根据文件夹生成的东西，再让项目自查：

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

通过了。也没有什么在等候您，因为您写的是代码，没有改动任何含义。每个想法如今都有唯一的位置，两者之间发生的事也是。哪天您决定，店里缺货的东西应当留在购物篮里，您知道该打开哪个文件。

## 看它运行

程序还缺一条命令。这一条往购物篮里放东西，付钱，再打印付了什么的钱。它不属于任何概念，所以放在各概念文件夹的旁边，从那里可以导入其中任何一个：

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

要面包和牛奶：

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

您付的正是您看见的，这是 *Basket* 的词条许诺的；您只付了一次，这是 *Order* 的词条许诺的。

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

*in no concept's folder*（不在任何概念的文件夹里）的两个文件，一个是您刚写的命令，一个是 `src/groceries/__init__.py`，后者是项目自带的，里面只有寥寥几个字。这不是错误。这类文件只要为数不多，检查便会一一列出，因为说不定哪一个里就藏着一个没有词条的想法；这两个里没有。

## 您现在会做的事

- 在一份不写代码的人也能评断的词条里，说出程序的一个想法是什么，并认可它。
- 分清 `four-loops check` 的错误和等候您的事：前者要修复，后者要决定。
- 读懂关于穿墙导入的那条消息，并在 `syncs/` 里给两个想法之间的反应一个位置。
- 说出检查看不见什么：一个想法已有类型，又添了第二个，而其间没有任何导入。

## 接下来去哪里

放智能体进来之前，先打开 `AGENTS.md`，开头几行是留给您写的。请在那里用一句话说明，这个程序为人做什么。把称 *Order* 为示例的那几行删掉，因为您已经把它认作自己的了。

- *Basket* 是您凭自己所知，独自写成的。下一个想法，也许是配送，请与智能体坐下来一起写：[给已有概念的项目添加概念](../how-to/add-a-concept.md)会领着您，一路走到您的 *yes*。
- 想看求解器如何找出一句话里的漏洞，请学下一课，[一个已有的 Rust 项目](an-existing-project-in-rust.md)。
- 与智能体共事一天会发生什么，four-loops 的哪一部分做哪件事，见[各部分如何协作](../why/how-the-parts-work-together.md)。

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
