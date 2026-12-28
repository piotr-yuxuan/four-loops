# 找出项目的概念

与编程智能体一席谈罢，您的项目便有了几份[词条](../reference/entry.md)，每个想法一份，都等着您点头。这一席谈约需一小时。项目还没有词条<sup>[📚](../lexicon.md#词条 "entry")</sup>时，用得着本篇，不论它是新的，还是早已堆满了代码。

有三种情形，另有专篇：

- **项目已有词条，只缺一份**：[添加概念](add-a-concept.md)。
- **项目已有术语表**，例如 `docs/concepts.md`：先读下文这一席谈，再[把术语表变成词条](turn-a-glossary-into-entries.md)，那里说明您的情形有何不同。
- **您无法按概念<sup>[📚](../lexicon.md#概念 "concept")</sup>安排它的代码**，譬如工作中与人共用的项目：[只用词语](take-the-words-alone.md)。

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
  Agent->>Readers: 每份词条，别无其他
  Readers->>Agent: 它们读出的意思
  You->>T: four-loops accept
  T->>You: 每份词条，等您答 yes 或 no
```

示例是一个不大的 Python 程序 `groceries`，它替一家人买菜。代码大半出自智能体之手，至于它有哪些想法，还没有人说过。

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## 开始之前

在项目根目录，把 four-loops 所需的东西交给项目。若已有 `four-loops.toml`，这一步便已做过，请直接开谈。这条命令不会取代您的任何文件：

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

Rust 项目则用 `four-loops init rust`，Clojure 项目用 `four-loops init clojure`。在[它给出的内容](../reference/template.md)里，有写明概念将放在何处的设置，还有这一席谈用到的两个技能：`concept-design` 主持，`cold-reader` 阅读所得的结果。用 `init` 打印的那一行把它们加入 git，然后提交。

若项目已有代码，`init` 还会说明它为概念选了哪些文件夹。若您的项目对代码放在哪里自有规矩，请先把这件事定下来：[在分层的项目里](in-a-project-cut-into-layers.md)说明了做法。

## 开谈

在项目根目录启动 Claude Code，键入 `/concept-design`。智能体先看项目是否在某处陈述过自己的想法。若没有，它便不再往下读，转而问您：

> 在我继续往下看之前，请问：哪五到十个词，说得出这个项目替人做了什么？每个词一行，写下词和它的用途。若您想先看我的，请直说。

## 凭记忆作答

想到什么便写什么，不要打开代码。您漏掉了什么，在哪里犹豫，对智能体都与写下的一样有用：

> - basket（购物篮）：我正打算买的东西
> - pantry（储藏柜）：家里已有的东西，免得我买重
> - checkout（收银台）：我付款的地方，也是出岔子的地方
> - shopping（采购）：以上全部

它先问后读，是为了让您先听见自己的话，而不是代码漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>之后的那些说法。

## 看那张表

智能体读过文档和代码里的名字，会带着一张表回来。对表中每一行只问一件事：倘若程序不再做它，您会若有所失吗？

| 概念 | 用途 | 文件夹 | 它收拢了什么 |
|---|---|---|---|
| Basket（购物篮） | 装着某人正打算买的东西，使其所付即所见 | `src/groceries/basket/` | `cart.py` 的 `Cart` 和 `CartManager`，`offers.py` 的 `TrolleyV2`，`api.py` 的 `ShoppingBagDTO` |
| Order（订单） | 某人买什么、付了多少，一次定下 | `src/groceries/order/` | `checkout.py` 的 `Checkout`，`api.py` 的 `PurchaseStatus` |
| Pantry（储藏柜） | 知道家里已有什么，免得买重，也免得漏买 | `src/groceries/pantry/` | `stock.py`，`api.py` 的 `InventoryService` |

- **若并无所失，它就不是概念**。请说出来。
- **若您无法用自己的话说出某一行的意思，也请说出来**：智能体须另找更好的说法。

表的下方，智能体说明它在哪里没有照您的话做：

> 您说了 *checkout*。代码用它称呼屏幕上的一个页面，所以我提议用 *order* 来指下了单、付了款的东西。*Shopping* 没有自己的词条：说到它，无非是装满购物篮和付款，而这两件事，两份词条都已写到。

<details><summary>您有一个测试，会列出或计量源文件</summary>

智能体把提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>写进表中的文件夹，也就是您的源文件之间，随后运行项目自己的检查<sup>[📚](../lexicon.md#检查 "check")</sup>。这样的测试，可能不接受不是代码的文件。智能体便会让它按名字略过这几个文件，此外一个也不略过，并且告诉您。

</details>

## 一次评断一个案例

选出合您本意的结局<sup>[📚](../lexicon.md#结局 "ending")</sup>。智能体不问您觉得词条写得如何，只问词条悬而未决的案例，一次一个，至多七个，都在 Claude 自己的选择对话框里：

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

在这里，您的意思是：凡是有人选过的东西，都不许凭空消失。您的回答已经记下，到这时您才读到智能体原本会推荐什么：

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

智能体随即把句子写进提议，再提出下一个案例。别的答法也行得通：

- **用自己的话**，像对同事说话那样：“加进去吧，多了我自己会拿出来。”智能体替您记下，连同您的话（[回答提问](answer-a-question.md)）。
- **答“都不对”，并说明应当怎样**。缺了哪个想法，往往就此露面。
- **答“我没看懂”**。智能体回去另找一个更小的案例。
- **答“今天就到这里”**。已经定夺的都在提议里，下次再键入 `/concept-design`，便从那里接着谈。

## 在终端收尾

读智能体的最后一条消息：它说明您的回答改动了什么，哪些句子出自它而不是您，以及哪些事只有您能做。在此之前，它已借技能 `cold-reader`，把每份词条交给另外四个智能体读过，它们除此之外什么也看不到。两个说出自己读到的意思，两个寻找不可能同时为真的句子。凡是代码或您自己的话足以定夺的，智能体都已修复；其余的，它已问过您。

只有您能做的，便是检查最后一行给出的那条或那几条命令，请按次序：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

若关于其中某份词条还有待答的提问，那一行会先给出回答提问的命令，然后才是这一条：您的[回答](answer-a-question.md)仍可能改动文字。

请亲自运行它。它逐一显示各个概念，每次都问您 `yes` 还是 `no`：

- **评断词条**。它排在最后，全文俱在，用的是平常的话。您的 `yes` 表示，其中的句子正是您的本意。智能体称为它自己写的那些，请读得最仔细：没有人就它们问过您。
- **词条上方或许有论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，您不必读**。它们用 Alloy 写成，那是给程序用的语言；每条论断都写在它所复述的那个句子下面。论断上方有一行，说明它们是否成立。若它说某一条不成立，什么也别键入，请智能体把案例讲给您听。

最后，运行命令末尾打印的那一行 `git` 命令，您点的头才留得下来。

## 接下来

- **项目若已有代码**，代码如今便要搬到概念之下，[一次一个](bring-existing-code-under-its-concepts.md)。
- **若是新项目**，便可交代第一件活计：智能体在 `AGENTS.md` 里找得到您的用词。
- **日后若某个想法变了**，请[改变概念的含义](change-what-a-concept-means.md)，或者只为那个概念再次启动 `/concept-design`。

<!-- translates bb49f38fca578f17e17bb1c1032fdafa53caf0b5 -->
