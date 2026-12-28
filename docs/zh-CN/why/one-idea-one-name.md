# 一个想法，一个名字

**您的程序里早有的想法，智能体可能又给它写出第二个类型，代码里却没有一处说明两者本是一物**。four-loops 请您先用寥寥几行寻常的 Markdown，把想法写下来。本页借一次小小的编辑，说明没有这几行会出什么岔子，惯用的补救为何都来得太迟，有了又有何不同。

## 一次编辑

有个小小的 Python 程序，替您买菜。您正打算买的东西，在代码里自有位置，叫 `Basket`，即购物篮；篮里有什么，屏幕上都看得见：

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

几个星期之后，您对智能体说：*我想把上星期买过的再买一遍*。它打开存放历史订单的 `src/groceries/order/`，找不到装待买之物的类型，便写了一个，运行所需的也一并写好：

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

代码整洁，测试通过，还有一个按钮，办的正是您要的事。您便合并了。

## 程序如今怎么说

星期一，您把牛奶放进购物篮。星期二，您按下新按钮，到收银台结账：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="星期一，您把牛奶放进购物篮；星期二，您把上星期买过的再买一遍。到了收银台，问起您要付钱的是什么，Basket 答：牛奶；新按钮装满的 Cart 答：鸡蛋和面包。不出一个月，又添了几位：Trolley、BasketV2、CartManager、CartItemDTO、ShoppingBagService。" src="../diagrams/two-answers-light.svg">
</picture>

屏幕上显示的是 `Basket`，里面是牛奶。按下按钮，付的却是 `Cart` 的钱，里面是鸡蛋和面包。

- **两个答案，偏偏在要紧处相左**。您付了钱，买下的却是没有看见的东西；单看代码，谁也说不出两者是本该不同，还是写第二个的人根本不知道有第一个。

- **没有谁向您示警**：每个类型都照自己的测试行事，分毫不差。

## 它如何蔓延

- **下一个智能体照抄**。它去看这个程序怎样存放要买的东西，看到了两种。有一项实验：三个文件里，若有一个的写法与模型自己会写的不同，新代码便有 21% 跟着不同；若有两个，是 49%；三个都如此，则是 96%（[Zhu 等人](https://arxiv.org/abs/2610.38244)，预印本）。

- **名字越积越多**。以下这些，在当天看来个个有理：

  | 要的是 | 智能体写的是 |
  |---|---|
  | 优惠页面 | `Trolley`，在 `offers/` 里 |
  | 礼品包装 | `BasketV2`，放在 `Basket` 旁边，免得弄坏它 |
  | 手机应用 | `CartItemDTO` 和 `CartResponse`，在 `api/` 里 |
  | 结账时用的代金券 | `CheckoutCart`，外带一个 `CartTransactionManager` |
  | 两人合用的购物篮 | `ShoppingBagService`，自备一个 `BagState` |

- **一次改动，可能只改到其中一处**。您要求：不论什么东西，谁也不得订购超过十件。智能体找到其中一个类型，改了，然后如实禀告：办妥了。

- **一个词有了好几种含义**。*item*（商品）如今既是购物篮里的一行，又是货架上的一种货品，还是小票上的一行。请智能体把商品排个序，三种意思，它取哪一种都说不定。

- **自己的程序，您渐渐没了把握**。这些改动，个个是您合并的，个个合情合理。可是如今要说清买东西的人即将为哪些东西付钱，非读代码不可了。

例子是编的，毛病却不是：有个历时 27 天的真实项目，智能体前后写出八个类型，都叫 `Outcome`，分居八个模块。

## 智能体为何如此

- **它并非粗心**。它读了您的请求，里头说的是上星期买的东西；又读了存放历史订单的文件夹，里头只字未提购物篮。这两样怎样提示，它便怎样写。

- **它缺的是一句话**：*这个程序里，正打算买的东西只放在一处，就是这里*。

- **它也不可能记得**。换作春天里在这个程序上做过事的人，或许还记得。智能体每次开始会话，都不带那段记忆。

## 惯用的补救为何来得太迟

| 补救 | 它看见什么 | 它在这里漏掉什么 |
|---|---|---|
| 测试 | 代码做的，正合作者的意思 | `Cart` 也合 |
| 查找重复代码的工具 | 重复出现的文字和结构 | 名字、字段、代码行，`Basket` 与 `Cart` 没有一样相同 |
| 审查改动 | 一个整洁的新类型 | 它重复的那个类型，不在这次改动里 |
| 改名 | 名字 | `BasketAgain` 依旧是第二个 |

四者看的都是代码，缺的那样东西，偏偏不在代码里。

## 先写下什么

每个想法各有一份*词条*<sup>[📚](../lexicon.md#词条 "entry")</sup>，即文件 `CONCEPT.md`，放在这个想法的代码旁边；代码若不归您布置，便放进专收词语的文件夹。下面节录 *Basket* 的那一份（[完整格式](../reference/entry.md)），然后逐行说明它回应了上文的哪一点：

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

- **用途**（Purpose）是说给智能体听的：它刚刚受人之托，要添一种新的买法。
- **运作原理**（Operational principle）是一则短短的故事，讲这个想法怎样办事；牛奶的下落，便由它交代。
- **要避开的词**（Words to avoid），正是智能体眼看就要用上的那几个。
- **最后一行**说明这件事在哪里决定。

four-loops 沿用 [Daniel Jackson](concept-design.md) 的说法，把这样的想法称为**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>：它有一个用途，程序替它记着一样东西，再配上几个动作，来成全这个用途。*Basket* 是概念，程序凭它替您办了事。商品不是：它只是购物篮所记之物的一部分。

## 同一次编辑，有了词条

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 智能体
  participant Page as AGENTS.md 里的词汇页
  participant Code as 代码
  Agent->>Page: 会话一开始便读它
  Page-->>Agent: Basket 装的是正打算买的东西。要避开：cart
  You->>Agent: 我想把上星期买过的再买一遍
  Agent->>Code: 把上星期的商品放进购物篮
  Code-->>You: 牛奶、鸡蛋、面包：屏幕上如此，账单上也如此
```

一个类型也没有添；您看见什么，便付什么的钱。

## 写多少才够

- **有一个词便可以开头**：就挑智能体眼下总是弄错的那个。[您的第一个词](../tutorials/your-first-word.md)只要十分钟。
- **项目大多用不着超过九份词条**，前后大约花您一个钟头。
- **初稿可以让智能体来写**，也理当如此。只有一件事非您不可：看出它写的是不是您自己的想法（[为什么只有您能认可含义](why-only-you-accept.md)）。

## 它不做什么

- **点了名的，它才保护**。没有词条的想法，和从前一样无遮无拦。
- **智能体读过一个词，也未必守得住**。墙<sup>[📚](../lexicon.md#墙 "wall")</sup>和针对名字的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，就是为此而设。至于 `BasketV2`，用的恰是那个对的词，什么词表也抓不住：不妨隔些日子，便去[寻找漂移的想法](../how-to/look-for-ideas-that-drifted.md)。
- **项目初期，它最有用**；同类事物来了第二种的时候，也是如此。
- **代码的所作所为是否合乎词条，它不去比对**。那是测试的事，也是把两者都读过的人或智能体的事。

以上种种，测量过的见[它带来什么](what-it-brings.md)。

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
