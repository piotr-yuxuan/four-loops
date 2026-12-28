# 找出项目的概念

与编程智能体一席谈罢，您的项目便有了几份[词条](../reference/entry.md)，每个想法一份，都等着您点头。这一席谈约需一小时。项目还没有词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，便用得着本篇，不论是新开的，还是早已堆满了代码。

三种情形，另有专篇：

- **项目已有词条，只缺一份**：[添加概念](add-a-concept.md)。
- **项目已有术语表**，例如 `docs/concepts.md`：先读下文这一席谈，再[把术语表变成词条](turn-a-glossary-into-entries.md)，那里说明您的情形有何不同。
- **代码由不得您按概念<sup>[📚](../lexicon.md#概念 "concept")</sup>安排**，譬如工作中与人共用的项目：[只用词语](take-the-words-alone.md)。

各司其职如下：

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 智能体
  participant Readers as 另外四个智能体
  participant T as 您的终端
  You->>Agent: 凭记忆写下五到十个词
  Agent->>Agent: 阅读文档和代码
  Agent->>You: 一张概念小表
  loop 至多七个案例
    Agent->>You: 一个案例，两种结局
    You->>Agent: 应当怎样
  end
  Agent->>Readers: 每份词条，仅此而已
  Readers->>Agent: 各自读出的意思
  You->>T: four-loops accept
  T->>You: 每份词条，等您答 yes 或 no
```

示例是 `groceries`，一个不大的 Python 程序，替一家人买菜。代码大半出自智能体之手，里面有哪些想法，还没有人说过。

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## 开始之前

先在项目根目录，备好 four-loops 所需的东西。若已有 `four-loops.toml`，这一步便是做过了，请直接开谈。您原有的文件，这条命令一个也不取代：

```console
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
completed: AGENTS.md
...
created: four-loops.toml
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

Rust 项目则用 `four-loops init rust`，Clojure 项目用 `four-loops init clojure`。[它给出的内容](../reference/template.md)里有设置，写明概念将放在何处；还有这一席谈用到的两个技能：`concept-design` 主持，`cold-reader` 通读所得的结果。请用 `init` 打印的那一行加入 git，然后提交。

项目若已有代码，`init` 还会说明为概念选了哪些文件夹。代码放在哪里，您的项目若自有规矩，请先把这件事定下来，做法见[在分层的项目里](in-a-project-cut-into-layers.md)。

## 开谈

在项目根目录启动 Claude Code，键入 `/concept-design`。智能体先看项目里有没有哪一处写明了自己的想法。若没有，它便不再往下读，转而问您：

> 往下看之前，先请教一句：这个项目替人做了什么，用哪五到十个词说得出来？每个词一行，写下词和用途。若您想先看我的，请直说。

## 凭记忆作答

想到什么便写什么，不要打开代码。您漏掉了什么，在哪里犹豫，对智能体都与写下的一样有用：

> - basket（购物篮）：我正打算买的东西
> - pantry（储藏柜）：家里已有的东西，免得我买重
> - checkout（收银台）：我付款的地方，也是出岔子的地方
> - shopping（采购）：以上全部

先问后读，为的是让您先听见自己的话，而不是代码漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>之后的那些说法。

## 看那张表

智能体读过文档和代码里的名字，便交来一张表。表中每一行，只须自问一句：倘若程序不再做这件事，您会若有所失吗？

| 概念 | 用途 | 文件夹 | 收拢了什么 |
|---|---|---|---|
| Basket（购物篮） | 装着正打算买的东西，所付即所见 | `src/groceries/basket/` | `cart.py` 的 `Cart` 和 `CartManager`，`offers.py` 的 `TrolleyV2`，`api.py` 的 `ShoppingBagDTO` |
| Order（订单） | 买什么、付了多少，一次定下 | `src/groceries/order/` | `checkout.py` 的 `Checkout`，`api.py` 的 `PurchaseStatus` |
| Pantry（储藏柜） | 知道家里已有什么，免得买重，也免得漏买 | `src/groceries/pantry/` | `stock.py`，`api.py` 的 `InventoryService` |

- **若并无所失，它就不是概念**。请直说。
- **某一行的意思，您若用自己的话说不出来，也请直说**：智能体须另找更好的说法。

表的下方，智能体说明哪里没有依您的说法：

> 您说的 *checkout*，在代码里指的是屏幕上的一个页面，所以下了单、付了款的，我提议叫 *order*。*Shopping* 不另立词条：说到它，无非是装满购物篮和付款，而这两件事，两份词条都已写到。

<details><summary>您有测试会列出或计量源文件</summary>

智能体把提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>写进表中的文件夹，也就是您的源文件之间，随后运行项目自己的检查<sup>[📚](../lexicon.md#检查 "check")</sup>。不是代码的文件，这样的测试可能不肯接受。智能体便让它按名字略过这几个文件，此外一个也不略过，并且告诉您。

</details>

## 一次评断一个案例

请选合乎您本意的结局<sup>[📚](../lexicon.md#结局 "ending")</sup>。词条写得如何，智能体并不问您，只问词条悬而未决的案例，一次一个，至多七个，都在 Claude 自己的选择对话框里：

```text
Ada puts a carton of milk in her basket. Last week she bought two cartons of milk and a loaf. She presses the button that buys last week's shopping again, then looks at her basket. You choose what becomes of what was there.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Three cartons and the loaf: last week's items join those that are there.
    Nothing that she chose is lost, but she may have to take a carton out.
  Two cartons and the loaf: last week's items take the place of those that are there.
    She has last week's shopping and no more, but the carton that she had chosen is gone.
```

您的意思是，凡是有人选过的东西，都不许凭空消失。回答先行记下，到这时您才读到智能体原本会推荐什么：

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

智能体随即把句子写进提议，再提出下一个案例。别的答法也行得通：

- **用自己的话**，像对同事说话那样：“加进去吧，多了我自己会拿出来。”智能体替您记下，您的话也一并留存（[回答提问](answer-a-question.md)）。
- **答“都不对”，并说明应当怎样**。缺了哪个想法，往往就此露面。
- **答“我没看懂”**。智能体便另找一个更小的案例来。
- **答“今天就到这里”**。已经定夺的都在提议里，下次再键入 `/concept-design`，便从那里接着谈。

## 在终端收尾

请读智能体的最后一条消息：您的回答改动了什么，哪些句子出自它手、并非您的话，哪些事只有您能做，都写在那里。在此之前，它已借技能 `cold-reader`，请另外四个智能体读过每份词条，此外什么也不给看。两个说出自己读到的意思，两个专找不可能同时为真的句子。凡是代码或您自己的话足以定夺的，智能体都已改好；其余的，也已问过您。

只有您能做的，便是运行检查最后一行给出的命令；若不止一条，请按次序：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

其中某份词条若还有待答的提问，您的[回答](answer-a-question.md)仍可能改动文字，所以那一行会先给出回答提问的命令，然后才是这一条。

请亲自运行。概念逐个显示，每显示一个，便问您 `yes` 还是 `no`：

- **评断词条**。词条排在最后，全文俱在，用的是平常的话。答 `yes`，便是说其中的句子正是您的本意。智能体说明是自己写的那些，请读得最仔细：没有人拿来问过您。
- **词条上方或许有论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，您不必读**。论断用 Alloy 写成，那是给程序用的语言；每条都复述词条的一个句子，写在那个句子下面。论断上方有一行，说明是否成立。若有一条不成立，什么也别键入，请智能体把案例讲给您听。

最后，运行命令末尾打印的那一行 `git` 命令，您点的头才留得下来。

## 接下来

- **项目若已有代码**，代码如今便要搬到概念之下，[一次一个](bring-existing-code-under-its-concepts.md)。
- **若是新项目**，便可交代第一件活计：智能体在 `AGENTS.md` 里找得到您的用词。
- **日后若某个想法变了**，请[改变概念的含义](change-what-a-concept-means.md)，或者只为那个概念再次启动 `/concept-design`。

<!-- translates bb49f38fca578f17e17bb1c1032fdafa53caf0b5 -->
