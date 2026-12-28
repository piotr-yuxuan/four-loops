# 带人进入项目

照此做完，从未见过这个项目的人，代码还没读多少，便说得出每个想法有何用途，一处改动该放在哪里。请留出一个上午。您若负责一个有[词条](../reference/entry.md)的项目，想请人参与，或者请人接手，本篇便是为您写的。[智能体](#智能体)用不着这些：它自己会读词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>。

```mermaid
sequenceDiagram
  actor You as 您
  actor Them as 新人
  participant Entries as 词条
  You->>Entries: 理顺词条：four-loops check
  Them->>Entries: 逐份阅读，半小时
  Them->>You: 用自己的话复述每个用途
  You->>Them: 每个想法，问两个边界案例
  Them->>You: 由哪个想法回答，随后怎样
  Them->>Entries: 把绊住自己的地方写成提议
```

## 1. 理顺词条

文字若已不作数，只会把新人教错：

```console
$ four-loops check
...
passed; nothing awaits the owner
```

若有什么在等您，先认可<sup>[📚](../lexicon.md#认可 "accept")</sup>或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。词条<sup>[📚](../lexicon.md#词条 "entry")</sup>与代码也可能早已不符，却无人察觉：请逐份自问，程序如今还这样做吗？若已不然，便[改变概念的含义](change-what-a-concept-means.md)。

## 2. 请对方依此次序阅读

1. **词汇页**，在 `AGENTS.md` 里：每个想法一行，一分钟便看尽整个项目。
2. **每份词条**，即 `CONCEPT.md`，从别的词条提到的那些读起。八份合计约 1,400 个英文词。
3. **各个同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，项目有墙<sup>[📚](../lexicon.md#墙 "wall")</sup>时才有，只看文件名。在 `src/groceries/syncs/` 里，名为 `paying_empties_it.py` 的文件说的是：订单付了款，购物篮便清空。

请对方把靠猜的词一一记下，别的代码暂且不要打开。

## 3. 请对方复述

请对方不看原文，把想法逐个说来：倘若没有它，程序便不能再替人做什么？留心听三件事：

| 听到什么 | 说明什么 |
|---|---|
| 用途，只是换了说法 | 对方懂了 |
| 程序存了什么：“订单就是一行带日期的记录” | 对方读了 *State*（状态），漏了 *Purpose*（用途）：把这个想法怎样运作，即 *Operational principle*（运作原理）一节，讲给对方听 |
| 确有其事，却没有哪份词条提到 | 词条漏写了：记下来，留给第 5 步 |

## 4. 拿案例来问

读过总觉得是懂了，拿案例一问，便见分晓。每个想法取两个，一个在界内，一个恰在界外，都从词条的 *What it is not*（它不是什么）一节里找。以替人买菜的那个程序为例：

> Ada 付款时断了网，便又按了一次按钮。晚上她来查付了多少钱，会读到什么，由哪个想法来回答？

> Ada 的购物篮里有一盒牛奶，她又把上星期买的照样再买一遍，其中也有牛奶。她会看到几盒，由哪个想法来决定？

<details><summary>怎样才算答对</summary>

- 第一个由 *Order*（订单）回答：只付了一次，因为一张订单只付一次钱。“由 *Basket*（购物篮）回答”是常见的错，写出 `CartTransaction` 的，正是这个错。
- 第二个由 *Basket* 回答：两盒，因为上星期的商品会并入篮中已有的。

</details>

若是答错了，而词条里明明写着，便一同把那个句子读一遍。若两种回答都说得通，便是碰上了项目从未决定过的事：把它写成[提问](answer-a-question.md)。

## 5. 留下绊住对方的地方

您早已视而不见的，新人看得见，但也只在头一两天。请对方每绊住一处，便写成一份提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，放在词条旁边，即 `CONCEPT.proposed.md`。认可与否，由您决定：

```console
$ four-loops accept
```

想拿同样的事去问陌生的智能体，随时可用技能 `/cold-reader`。

## 6. 给对方第一处改动

选一处牵涉两个想法的改动，趁对方还没打开编辑器，先问：每一部分该放进哪个文件夹，两者之间又该写什么？对方可以用两条命令自行查验：

```console
$ four-loops ask result
$ four-loops check
```

第一条查一个词在这里是什么意思，哪些名字用了它；第二条查有没有导入从一个想法穿到另一个。

## 移交项目

- **用词换了人负责，却没有哪个文件会自己说出是谁**。认可的记录里有日期和您的话，名字则在带来这份记录的提交里。如今由谁负责，请写在 `AGENTS.md` 里；若[只用词语](take-the-words-alone.md)，便写在词条旁边的 `README.md` 里。
- **请新的负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>走一遍第 2 步到第 4 步，再亲手改一个句子**，改得再小也行，改完便认可。从未亲手键入过 `yes` 的人，总会把这些文字当作您的。
- **待答的提问<sup>[📚](../lexicon.md#提问 "question")</sup>，留着不答**。那些都是您没有决定的事：`four-loops question show` 会一一列出，不附推荐。

## 智能体

- **会话一开始，它便读词汇页**，前提是它读 `AGENTS.md`，或者读导入了 `AGENTS.md` 的 `CLAUDE.md`。
- **在 Claude Code 里，它一打开某个想法文件夹里的文件，便得到整份词条**，但须用编辑器自带的工具，经由 shell 打开则没有；它的子智能体 `Explore` 和 `Plan` 不读项目的指示，由[钩子](../reference/hook.md)把词汇页交给它们。若只用词语，这两样都没有。
- **别的智能体**，一句话便可交代：*阅读 `AGENTS.md`，为任何东西命名之前，先运行 `four-loops ask <word>`*。

<!-- translates b9b64e8aaaef7f207e02904eaf579aa150308b87 -->
