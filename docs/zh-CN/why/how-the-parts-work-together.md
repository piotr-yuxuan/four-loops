# 各部分如何协作

**four-loops 是八个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，一切都从您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>过的文字开始**。智能体写代码时所遇到的，由此而出；含义改变时所发生的，归流于此。从头到尾，您只开口两次：一次挑选，一次认可。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="概念存放您认可过的词条。智能体动笔时所遇到的，都由此而出：词汇页、建议和墙。含义改变时，论断找到一个案例，提问把它送到您面前，认可收下您的点头，词条随之改变。纪事为发生过的事记上一行。" src="../diagrams/eight-parts-light.svg">
</picture>

第八个，**Journal**（纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>），为每一条提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>、每一次提问<sup>[📚](../lexicon.md#提问 "question")</sup>、每一条被推翻的论断<sup>[📚](../lexicon.md#论断 "claim")</sup>、每一次穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>和每一次认可记上一行，连同后来如何；这样您判断这工具是否有用，凭的是发生过的事。

## 八个概念，各有用途

| 概念 | 用途 | 您看得见的部分 |
|---|---|---|
| **Concept**（概念） | 用您的话，说出项目的每个想法是做什么用的 | *词条*，即 `CONCEPT.md`，例如 `src/groceries/basket/CONCEPT.md` |
| **Page**（词汇页） | 在每个智能体动笔之前，把项目的词交给它 | 在 `AGENTS.md` 里，每个概念一行；智能体用 Claude Code 自带工具打开某个概念文件夹里的文件时，则是整份词条 |
| **Wall**（墙） | 让每个概念在代码里只有一处 | 一条错误，点明哪一处导入从一个概念的文件夹伸进另一个，以及这段代码该放在哪里 |
| **Claim**（论断） | 找出定义在哪里自相矛盾 | 词条里的句子，用 Alloy 写在 `CONCEPT.als` 里，以及推翻某一句的案例 |
| **Question**（提问） | 把决定送到您面前，用您最好下决心的形式 | 一个有两种结局的小案例；推荐意见，在您回答之后才来 |
| **Acceptance**（认可） | 让含义始终是您的 | 凡与您认可过的文字有出入的，都显示为等候您 |
| **Advice**（建议） | 智能体把一个词用进名字时，告诉它这个词在这里是什么意思 | 一条什么也不禁止的提醒，以及它那一轮结束时的一句问话 |
| **Journal**（纪事） | 让您知道这工具是否有用 | `four-loops journal`，由您标注对错 |

## 把它们连起来的

- **每一个都可以撇开其余的来解释**。*Claim* 说：这个句子被推翻了，案例在此。*Question* 收下一个案例和两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>，谁送来的都行。
- **谁也不调用谁**。倘若由 *Claim* 来写提问，那么撇开其中一个，另一个就谁也看不懂、改不动了。
- **连接它们的，写在它们之间**：*论断一被推翻，便发出提问，附上推翻它的案例*。four-loops 沿用 [Daniel Jackson](concept-design.md) 的说法，称之为**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。每个同步是 `src/syncs/` 里的一个文件，唯有这个文件夹可以导入每个概念。

如今的同步有这些：

| 每当 | 便 | 您在何处遇见 |
|---|---|---|
| 一份词条新增或改动 | *Page* 写下它的那一行，以及它文件夹的那一份文件；*Wall* 把它的文件夹计算在内 | `four-loops page`，以及您在 `four-loops accept` 里的点头 |
| | *Acceptance* 把它显示为等候您 | `four-loops check` |
| 您正要认可 | *Claim* 说出论断是否成立 | `four-loops accept` |
| 一条论断被推翻 | *Question* 收下推翻它的案例 | `four-loops question ask`，由 `check` 告诉智能体去运行 |
| 您回答 | 智能体把您选的那句话写进提议；那个结局若没有给出句子，它便修改代码或论断；您答的若是 `neither`，接下来如何，由您自己的话来说 | Claude 的对话框，经由技能 `open-questions`，或 `four-loops question answer` |
| 智能体编辑词条 | 编辑遭到拒绝，智能体得知应当提议 | Claude Code，经由项目的设置和[钩子](../reference/hook.md) |
| 子智能体启动时没有项目的指令 | *Page* 把词汇页交给它 | 同一个钩子 |
| 智能体新添一个名字，里头有某个概念的词 | *Advice* 告诉它这个词在这里是什么意思 | 同一个钩子 |
| 智能体结束一轮，而这样的名字还在 | *Advice* 请它改掉这个名字，或者说明为何留着，只问一次 | 同一个钩子，以及 `four-loops keep` |
| 有人问起一个词，发出一条提醒，推翻一条论断，穿过一堵墙，送出一次提问，认可或婉拒一份文字 | *Journal* 为它记上一行 | `four-loops journal` |

**同步发生在命令运行或钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>得到调用之时**，因为没有什么东西一直醒着，替您盯着文件。每次提交之前都有 `four-loops check`，缘故就在这里：凡是脱节的，不论是谁弄的，它都找得出来。

## 跟着代码的一次编辑走一遍

您对智能体说：*让我把上星期买过的再买一遍*。程序就是[一个想法，一个名字](one-idea-one-name.md)里的那个。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="会话一开始，词汇页便告诉智能体，Basket 装的是您正打算买的东西。智能体把 Order 导入 basket；检查点明了穿墙的那处导入；智能体写出一个同步，检查通过。" src="../diagrams/one-edit-light.svg">
</picture>

1. **智能体先读到您的词**。词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>有 *Basket*（购物篮）的一行，所以智能体知道，正打算买的东西在这里有名字，也有位置：

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **它穿了墙**。上星期的商品在一张订单里，于是它把那个类型带到自己正在写的地方，`from groceries.order import Order`；检查<sup>[📚](../lexicon.md#检查 "check")</sup>点明了这一行，以及三条出路：

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   单凭这一处导入，*Basket* 离了 *Order*，便再也无法阅读、测试或改动。

3. **它把这一行搬到该去的地方**。*When an order is bought again, its items join the basket*（订单再买一遍时，其中的商品并入购物篮），这句话不属于两个概念中的任何一个，所以它有自己的文件：

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

您什么也没有做，屏幕上显示的是牛奶、鸡蛋和面包，您付的也正是它们的钱。

### 倘若智能体偏要写一个 `CartManager`

- **什么也不会报错**。一个新类型，若不从 *Basket* 导入任何东西，便没有穿墙，词条<sup>[📚](../lexicon.md#词条 "entry")</sup>也没有改动。
- **在 Claude Code 里，智能体会在编辑结果的旁边得到告知**：

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **判断由它来做，因为程序看得见词，看不见用意**。到它这一轮结束时，名字若还在，便请它改掉，或者说明为何留着，只问一次，例如 `four-loops keep CartManager 'The shop calls its service so.'`。
- **许多提醒并不适用**，那么名字就留着。

## 跟着含义的一次改变走一遍

您说：*我已经付了钱的订单，让我再添些牛奶*。*Order*（订单）的词条里，没有这回事。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="智能体提议：已付的订单可以再添商品；检查发现，“一张订单只付一次钱”这句话被推翻了；智能体把一个有两种结局的故事送到您面前；您回答；智能体把您那句话写进提议，由您认可。" src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **智能体提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，却不得编辑**。它在词条旁边把全文重写一遍，多出一个动作，*add (order, item)：已付的订单也收下这件商品，并等候再次付款*，还用 Alloy 同样写出。其余的智能体，一律照您认可过的文字继续工作。

2. **一个句子被推翻了**。词条早就说了 *An order is paid once*（一张订单只付一次钱），求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>却找到一张付过钱、如今却没有任何付款的订单：

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   智能体大可把那句话删掉，不费吹灰之力，错误便消失了。一张订单*是*什么，如今成了未决之事，而这件事归您。

3. **您收到案例，讲的是您自己也可能遇上的事**：

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **您回答 `2`，到这时才读到智能体原本会推荐什么**。有待答的提问时，`check` 会说它在等候您，但不会失败。

5. **您认可文字**。`four-loops accept` 说论断都成立，然后显示改动的那一行：

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **其余的，都随您的点头而来**。提议取代词条，词汇页重新写过，命令最后给出一行 `git`，把这一切保存下来，由您去运行。代码排在最后：就在您见过的那个同步里，添几行而已。

您总共只键入了两行，一行挑选，一行认可。[为什么只有您能认可含义](why-only-you-accept.md)说明为何两行都没有留给智能体，[论断的价值](what-a-claim-is-worth.md)说明求解器的话可以信到几分。

<!-- translates b46e248397419883c488144efdc489792b8a9ec6 -->
