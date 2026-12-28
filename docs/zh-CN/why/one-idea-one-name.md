# 一个想法，一个名字

**您的程序早有的想法，智能体可能又为它写出第二个类型，而代码里没有一处说明两者本是一物**。four-loops 请您先把它写下来，寥寥几行寻常的 Markdown。本页借一次小小的编辑，说明没有这几行会出什么岔子，惯用的补救为何都来得太迟，有了它又有什么不同。

## 一次编辑

一个小小的 Python 程序替您买菜。您正打算买的东西，在代码里有它的位置，叫 `Basket`，即购物篮；屏幕上显示篮里有什么：

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

几个星期之后，您对智能体说：*让我把上星期买过的再买一遍*。它打开存放历史订单的 `src/groceries/order/`，在那里没有找到装待买之物的类型，便写了一个，连同运行它所需的东西：

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

代码整洁，测试通过，还有一个按钮，做的正是您要的事。您合并了。

## 程序如今怎么说

星期一，您把牛奶放进购物篮。星期二，您按下新按钮，走到收银台：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="星期一，您把牛奶放进购物篮；星期二，您把上星期买过的再买一遍。到了收银台，问起您要付钱的是什么，Basket 答：牛奶；新按钮装满的 Cart 答：鸡蛋和面包。不出一个月，又添了几位：Trolley、BasketV2、CartManager、CartItemDTO、ShoppingBagService。" src="../diagrams/two-answers-light.svg">
</picture>

屏幕上显示的是 `Basket`，里面是牛奶。按下按钮，付的却是 `Cart` 的钱，里面是鸡蛋和面包。

- **两个答案，偏偏在要紧处相左**。您付钱买下的，是没有看见的东西；而单看代码，谁也说不出这两者是本该不同，还是第二个的作者根本不知道有第一个。

- **没有一处向您示警**：每个类型做的，都恰如它的测试所说。

## 它如何蔓延

- **下一个智能体照抄**。它寻找这个程序如何存放要买的东西，找到两种。在一项实验里，三个文件中若有一个的写法与模型自己会写的不同，新代码便有 21% 随之不同；三个中有两个，49%；三个都是，96%（[Zhu 等人](https://arxiv.org/abs/2610.38244)，预印本）。

- **名字越积越多**。以下每一个，在当天都有道理：

  | 有人要的是 | 智能体写的是 |
  |---|---|
  | 一个优惠页面 | `Trolley`，在 `offers/` 里 |
  | 礼品包装 | `BasketV2`，放在 `Basket` 旁边，以免弄坏它 |
  | 一个手机应用 | `CartItemDTO` 和 `CartResponse`，在 `api/` 里 |
  | 结账时用的代金券 | `CheckoutCart`，外带一个 `CartTransactionManager` |
  | 两人合用的购物篮 | `ShoppingBagService`，自备一个 `BagState` |

- **一处改动，可能只到得了其中一处**。您要求任何一样东西，谁也不得订购超过十件。智能体找到这些类型中的一个，改了，然后如实禀告：办妥了。

- **一个词有了好几种含义**。*item*（商品）如今既是购物篮里的一行，又是货架上的一种货品，还是小票上的一行。请智能体把商品排个序，三种意思里它取哪一种，都有可能。

- **您渐渐握不住自己的程序**。这些改动，每一个都是您合并的，每一个都合情合理。可是如今要说清某人究竟要为什么付钱，非读代码不可了。

例子是编的，毛病却不是：有一个真实的项目，27 天里，智能体写出了八个都叫 `Outcome` 的类型，分居八个模块。

## 智能体为何如此

- **它并非粗心**。它读了您的请求，里头说的是上星期买的东西；又读了存放历史订单的文件夹，里头只字未提购物篮。它写下的，正是这两者所暗示的。

- **它缺的是一句话**：*在这个程序里，某人正打算买的东西只在一处，就在这里*。

- **它也不可能记得**。换作春天里参与过这个程序的人，或许还记得。智能体每开始一次会话，都没有那段记忆。

## 惯用的补救为何来得太迟

| 补救 | 它看见什么 | 它在这里漏掉什么 |
|---|---|---|
| 测试 | 代码做的，正是作者的意思 | `Cart` 也做到了 |
| 查找重复代码的工具 | 重复出现的文字和结构 | `Basket` 与 `Cart` 没有一个相同的名字、字段或代码行 |
| 审查改动 | 一个整洁的新类型 | 它所重复的那个类型，不在这次改动里 |
| 改名 | 名字 | `BasketAgain` 依旧是第二个 |

四者看的都是代码，而缺的那样东西，恰恰不在代码里。

## 先写下什么

每个想法有一份*词条*<sup>[📚](../lexicon.md#词条 "entry")</sup>：一个文件，`CONCEPT.md`，放在这个想法的代码旁边；代码若轮不到您来布置，就放进一个专放词语的文件夹。下面是 *Basket* 那一份的节录（[完整格式](../reference/entry.md)），其后说明每一行回应了上文的哪一点：

```markdown
# Basket

## Purpose
Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle
After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## Words to avoid
- cart: say basket
- trolley: say basket
- bag: say basket

## Done here and nowhere else
Deciding what somebody is about to pay for.
```

- **用途**（Purpose）是说给智能体听的，恰好有人刚刚请它添一种新的购买方式。
- **运作原理**（Operational principle），一个短短的故事，想法在其中履行职责：牛奶的下落，由它交代。
- **要避开的词**（Words to avoid），正是那些智能体眼看就要用上的词。
- **最后一行**说明这件事在哪里决定。

four-loops 沿用 [Daniel Jackson](concept-design.md) 的说法，把这样的想法称为**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>：一个用途，由程序记着的某样东西和几个动作来成全。*Basket* 是一个概念，因为程序凭它替您办了事。商品不是：它只是购物篮所记之物的一部分。

## 同一次编辑，有了词条

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 智能体
  participant Page as AGENTS.md 里的词汇页
  participant Code as 代码
  Agent->>Page: 会话一开始便读它
  Page-->>Agent: Basket 装的是正打算买的东西。要避开：cart
  You->>Agent: 让我把上星期买过的再买一遍
  Agent->>Code: 把上星期的商品放进购物篮
  Code-->>You: 牛奶、鸡蛋、面包：屏幕上如此，账单上也如此
```

没有添加任何类型；您看见什么，便付什么的钱。

## 写多少才够

- **一个词便是开端**：就挑智能体眼下总是弄错的那个。[您的第一个词](../tutorials/your-first-word.md)只要十分钟。
- **很少有项目需要超过九份词条**，那大约要花您一个钟头。
- **初稿可以由智能体来写**，而且应当如此。唯有您做得到的，是从中认出自己的想法，或者认不出来（[为什么只有您能认可含义](why-only-you-accept.md)）。

## 它不做什么

- **它只保护它点了名的**。没有词条的想法，和从前一样无遮无拦。
- **智能体可能读过一个词，却没有守住它**。墙<sup>[📚](../lexicon.md#墙 "wall")</sup>和针对名字的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，就是为此而设。而且任何词表都抓不住 `BasketV2`，它用的恰是那个对的词：不妨隔些日子便[寻找漂移的想法](../how-to/look-for-ideas-that-drifted.md)。
- **它在项目早期最有用**，或是在同类事物来了第二种的时候。
- **它不拿词条与代码的所作所为相比较**。那是测试的事，也是把两者都读一遍的人或智能体的事。

这一切之中测量过的部分，见[它带来什么](what-it-brings.md)。

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
