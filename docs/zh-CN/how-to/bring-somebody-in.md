# 带人进入项目

照此做完，一个从未见过这个项目的人，还没读多少代码，便说得出其中每个想法的用途，也说得出一处改动该放在哪里。请留出一个上午。本篇写给这样的人：负责一个有[词条](../reference/entry.md)的项目，想请别人参与，或者接手。[智能体](#智能体)用不着这些：它自己会读词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>。

```mermaid
sequenceDiagram
  actor You as 您
  actor Them as 新人
  participant Entries as 词条
  You->>Entries: 理顺词条：four-loops check
  Them->>Entries: 逐份阅读，半小时
  Them->>You: 用自己的话复述每个用途
  You->>Them: 每个想法的边界上，两个案例
  Them->>You: 由哪个想法回答，随后怎样
  Them->>Entries: 把绊住自己的地方写成提议
```

## 1. 理顺词条

一段已经不作数的文字，只会教给新人错误的东西：

```console
$ four-loops check
...
passed; nothing awaits the owner
```

若有什么在等候您，先认可<sup>[📚](../lexicon.md#认可 "accept")</sup>或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。词条<sup>[📚](../lexicon.md#词条 "entry")</sup>也可能不知不觉便与代码不符了：请就每一份自问，程序是否仍然这样做；若已不然，便[改变概念的含义](change-what-a-concept-means.md)。

## 2. 请对方依此次序阅读

1. **词汇页**，在 `AGENTS.md` 里：每个想法一行，一分钟便看尽整个项目。
2. **每份词条**，即 `CONCEPT.md`，从别的词条提到的那些读起。八份合计约 1,400 个英文词。
3. **各个同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，项目有墙<sup>[📚](../lexicon.md#墙 "wall")</sup>时才有，只看文件名。在 `src/groceries/syncs/` 里，名为 `paying_empties_it.py` 的文件说的是：订单付了款，购物篮便清空。

请对方记下每个须靠猜的词，眼下先别打开其他代码。

## 3. 请对方复述

就每个想法，请对方不看原文，说出倘若没有它，程序便不再能替人做什么。留心听两件事：

| 您听到的 | 它说明什么 |
|---|---|
| 用途，换了说法 | 对方懂了 |
| 程序存了什么：“订单就是一行带日期的记录” | 对方读了 *State*（状态），漏了 *Purpose*（用途）：把它的故事，即 *Operational principle*（运作原理），讲给对方听 |
| 一件确实如此、却没有词条提到的事 | 词条缺了它：记下来，留给第 5 步 |

## 4. 拿案例来问

读过总觉得是懂了，拿案例一问，便见分晓。每个想法取两个，一个在其内，一个恰在其外，都从词条的 *What it is not*（它不是什么）一节里找。以替人买菜的那个程序为例：

> Ada 付款时断了网，于是她又按了一次按钮。晚上，她问自己付了多少。她会读到什么，由哪个想法来回答？

> Ada 的购物篮里有一盒牛奶，她又把上星期买过的再买一遍，其中也有牛奶。她会看到几盒，由哪个想法来决定？

<details><summary>该期待怎样的回答</summary>

- 第一个由 *Order*（订单）回答：付款一次，因为一张订单只付一次钱。“由 *Basket*（购物篮）回答”是常见的错，写出 `CartTransaction` 的，正是这个错。
- 第二个由 *Basket* 回答：两盒，因为上星期的商品会并入篮中已有的。

</details>

若回答错了，而词条确实说过，便一起读那个句子。若两种回答都说得通，您便找到了一件项目从未决定过的事：把它写成[提问](answer-a-question.md)。

## 5. 留下绊住对方的地方

您早已视而不见的，新人看得见，但也只在头一两天。请对方把每一处绊脚写成提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，放在词条旁边，即 `CONCEPT.proposed.md`。然后由您认可，或者不认可：

```console
$ four-loops accept
```

技能 `/cold-reader` 随时可以向陌生的智能体问同样的事。

## 6. 给对方第一处改动

选一处牵涉两个想法的改动，在对方打开编辑器之前先问：每一部分该放进哪个文件夹，两者之间又该写什么？对方可以用两条命令自行查验：

```console
$ four-loops ask result
$ four-loops check
```

第一条说出一个词在这里是什么意思，有哪些名字用了它。第二条说出是否有导入从一个想法穿到了另一个。

## 移交项目

- **为用词负责的人换了，而没有哪个文件会自动说出是谁**。认可的记录里有日期和您的话；名字在带来这份记录的提交里。请写明如今是谁，写在 `AGENTS.md` 里；若[只用词语](take-the-words-alone.md)，便写在词条旁边的 `README.md` 里。
- **请新的负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>走一遍第 2 步到第 4 步，再亲手改一个句子**，多小都行，并且认可它。从未亲手键入过 `yes` 的人，总会把这些文字当作您的。
- **待答的提问<sup>[📚](../lexicon.md#提问 "question")</sup>，留着不答**。那是您没有作出的决定：`four-loops question show` 会把它们列出来，不附推荐。

## 智能体

- **会话一开始，它便读词汇页**，前提是它读 `AGENTS.md`，或者读一份导入了它的 `CLAUDE.md`。
- **在 Claude Code 里，它会得到整份词条**，只要它打开某个想法文件夹里的文件时，用的是编辑器自带的工具，而不是 shell；它的子智能体 `Explore` 和 `Plan` 不读项目的指示，词汇页由[钩子](../reference/hook.md)交给它们。若只用词语，这两样都没有。
- **别的智能体**，一句话便可交代：*阅读 `AGENTS.md`，为任何东西命名之前，先运行 `four-loops ask <word>`*。

<!-- translates 9fd8281f0f9a1738de0342ab1d4af2be405b7513 -->
