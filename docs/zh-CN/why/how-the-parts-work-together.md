# 各部分如何协作

**four-loops 由八个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>组成，凡事都从您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>过的文字起头**。智能体写代码时遇见的种种，由此而出；含义一变，生出的种种又归流于此。从头到尾，您只开口两次：一次挑选，一次认可。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="概念存放您认可过的词条。智能体动笔时所遇到的，都由此而出：词汇页、建议和墙。含义改变时，论断找到一个案例，提问把它送到您面前，认可收下您的点头，词条随之改变。纪事为发生过的事记上一行。" src="../diagrams/eight-parts-light.svg">
</picture>

第八个是 **Journal**（纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>）：每有一条提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>、一次提问<sup>[📚](../lexicon.md#提问 "question")</sup>、一条论断<sup>[📚](../lexicon.md#论断 "claim")</sup>被推翻、一次穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>、一次认可，它都记上一行，连同后来如何；这工具有没有用，您便可凭发生过的事来判断。

## 八个概念，各有用途

| 概念 | 用途 | 您看得见的部分 |
|---|---|---|
| **Concept**（概念） | 用您的话说明，项目里每个想法是做什么用的 | *词条*，即 `CONCEPT.md`，例如 `src/groceries/basket/CONCEPT.md` |
| **Page**（词汇页） | 每个智能体动笔之前，先把项目的词语交给它 | `AGENTS.md` 里每个概念一行；智能体用 Claude Code 自带的工具打开某个概念文件夹里的文件，见到的便是整份词条 |
| **Wall**（墙） | 让每个概念在代码里只占一处 | 一条错误，点明哪一处导入从一个概念的文件夹伸进了另一个，这段代码又该放在哪里 |
| **Claim**（论断） | 找出定义自相矛盾之处 | 词条里的句子，用 Alloy 写在 `CONCEPT.als` 里；还有推翻某一句的案例 |
| **Question**（提问） | 以您判断得最准的形式，把决定送到您面前 | 一个小案例，两种结局；您回答之后，才见到推荐意见 |
| **Acceptance**（认可） | 让含义始终由您说了算 | 凡与您认可过的文字有出入之处，都显示为等候您 |
| **Advice**（建议） | 智能体拿一个词来取名，便告诉它这个词在这里是什么意思 | 一条提醒，什么也不禁止；它那一轮结束时，再问一句 |
| **Journal**（纪事） | 让您知道这工具是否有用 | `four-loops journal`，由您标注对错 |

## 彼此怎样相连

- **每一个都可以单独讲明白，不必牵扯其余**。*Claim* 说：这个句子被推翻了，案例在此。*Question* 收下一个案例和两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>，谁送来的都行。
- **谁也不调用谁**。倘若提问由 *Claim* 来写，撇开其中一个，另一个便没有人看得懂、改得动了。
- **怎样相连，写在两者之间**：*论断一被推翻，便发出提问，附上推翻它的案例*。four-loops 沿用 [Daniel Jackson](concept-design.md) 的说法，称之为**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。同步各占 `src/syncs/` 里的一个文件，唯有这个文件夹可以导入所有概念。

现有的同步如下：

| 每当 | 便 | 您在哪里见到 |
|---|---|---|
| 词条新增或有改动 | *Page* 写下它那一行，连同它文件夹里的那份文件；*Wall* 把它的文件夹也算进来 | `four-loops page`，以及您在 `four-loops accept` 里点头之时 |
| | *Acceptance* 把它显示为等候您 | `four-loops check` |
| 您正要认可 | *Claim* 说出论断是否成立 | `four-loops accept` |
| 论断被推翻 | *Question* 收下推翻它的案例 | `four-loops question ask`，`check` 会让智能体去运行 |
| 您回答 | 智能体把您选中的那句话写进提议；选中的结局若没有附上句子，便修改代码或论断；您若答 `neither`，接下来怎么办，便看您自己怎么说 | Claude 的对话框，用技能 `open-questions`；或 `four-loops question answer` |
| 智能体编辑词条 | 编辑遭到拒绝，并告诉它应当提议 | Claude Code，靠项目的设置和[钩子](../reference/hook.md) |
| 子智能体启动，却没有得到项目的指令 | *Page* 把词汇页交给它 | 同一个钩子 |
| 智能体新添一个名字，里头有某个概念的词 | *Advice* 告诉它这个词在这里是什么意思 | 同一个钩子 |
| 智能体结束一轮，而这样的名字还在 | *Advice* 请它改掉这个名字，或者说明为何留着，只问一次 | 同一个钩子，以及 `four-loops keep` |
| 有人问起一个词，提醒发出，论断被推翻，墙遭穿过，提问送出，文字经认可或婉拒 | *Journal* 各记一行 | `four-loops journal` |

**命令运行，或者钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>受到调用，同步才会发生**：并没有什么东西整天醒着，替您盯着文件。每次提交之前要有 `four-loops check`，正是为此：凡有脱节，不论出自谁手，它都找得出来。

## 代码的一次编辑，从头说起

您对智能体说：*我想把上星期买过的再买一遍*。程序就是[一个想法，一个名字](one-idea-one-name.md)里的那个。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="会话一开始，词汇页便告诉智能体，Basket 装的是您正打算买的东西。智能体把 Order 导入 basket；检查点明了穿墙的那处导入；智能体写出一个同步，检查通过。" src="../diagrams/one-edit-light.svg">
</picture>

1. **智能体先读到您的词**。词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>里有一行写着 *Basket*（购物篮），智能体由此知道，正打算买的东西在这里有名字，也有位置：

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **它穿了墙**。上星期的商品在一张订单里，它便把那个类型搬到手头来用，`from groceries.order import Order`；检查<sup>[📚](../lexicon.md#检查 "check")</sup>点明这一行，也指出三条出路：

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   多了这一处导入，*Basket* 离了 *Order*，便读不懂，测不了，也改不动了。

3. **它把这一行搬到该去的地方**。*When an order is bought again, its items join the basket*（订单再买一遍，其中的商品便并入购物篮），这句话两个概念都不归，所以自成一个文件：

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

您什么也没有做。屏幕上是牛奶、鸡蛋和面包，您付的也正是这三样的钱。

### 倘若智能体偏要写一个 `CartManager`

- **什么也不会报错**。新类型不从 *Basket* 导入任何东西，便没有穿墙；词条<sup>[📚](../lexicon.md#词条 "entry")</sup>也没有改动。
- **在 Claude Code 里，编辑结果的旁边会附上一句话，说给智能体听**：

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **程序看得见词，看不见用意，所以由智能体自己判断**。它这一轮结束时，名字若还在，便请它改掉，或者说明为何留着，只问一次，例如 `four-loops keep CartManager 'The shop calls its service so.'`。
- **许多提醒并不适用**，名字留着便是。

## 含义的一次改变，从头说起

您说：*我想往付过钱的订单里再添些牛奶*。*Order*（订单）的词条里，却没有这回事。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="智能体提议：已付的订单可以再添商品；检查发现，“一张订单只付一次钱”这句话被推翻了；智能体把一个有两种结局的案例送到您面前；您回答；智能体把您那句话写进提议，由您认可。" src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **智能体提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，却不得编辑**。它在词条旁边把全文另写一遍，添上一个动作，*add (order, item)：已付的订单也收下这件商品，等候再次付款*，又用 Alloy 写了出来。其余的智能体，一律照您认可过的文字继续工作。

2. **有个句子被推翻了**。词条早已写着 *An order is paid once*（一张订单只付一次钱），求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>却找出一张订单，付过钱，如今名下一笔付款也没有：

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   智能体大可删掉那句话，错误便不费吹灰之力消失了。订单究竟*是*什么，如今悬而未决，而这件事归您决定。

3. **案例送到您面前，讲的是您自己也可能遇上的事**：

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **您回答 `2`，这才读到智能体原本想推荐什么**。有待答的提问，`check` 便说它在等候您，却不会失败。

5. **您认可文字**。`four-loops accept` 先说论断都成立，再显示改动的那一行：

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **您一点头，其余的随之而来**。提议取代词条，词汇页重新写过，命令末尾给出一行 `git`，由您去运行，这一切便保存下来。代码排在最后：不过在您见过的那个同步里添上几行。

您总共键入了两行，一行挑选，一行认可。[为什么只有您能认可含义](why-only-you-accept.md)说明为何两行都没有留给智能体，[论断的价值](what-a-claim-is-worth.md)说明求解器的话可以信到几分。

<!-- translates b46e248397419883c488144efdc489792b8a9ec6 -->
