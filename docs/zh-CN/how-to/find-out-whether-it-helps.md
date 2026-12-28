# 弄清它是否有用

照此做完，您便能依据项目里实际发生的事，知道 four-loops 的哪些部分在那里有用，哪些只是占地方，以及该改什么。用了几个星期，手里却只有一个印象，这时便用得着本篇。其间 four-loops 一直记着纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>，其中几行，要请您来评断。别的项目里有何发现，见[它带来什么](../why/what-it-brings.md)。

示例是 `groceries`，一个 Python 项目，有概念<sup>[📚](../lexicon.md#概念 "concept")</sup>已满三个星期。

## 阅读纪事

在终端运行这条命令，仓库里的哪个位置都行：

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open
words: 21 asked
claims: 3 broken, 2 holding again; since they broke, 2 had the question answered, 2 the entry accepted
questions: 4 asked, 3 answered, 0 withdrawn, 1 open; 2 of 3 took the recommendation, 1 after seeing it
entries: 2 accepted, 1 declined
walls: 1 crossed, 1 mended
...
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
74  2026-12-21T16:45:31Z  remark kept  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
```

- **开头的每一行，是工具的一个部分**：先是那个部分说了多少次话，后是结果如何。
- **其下是最近二十个事件**，各有编号。提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>的那一行先写出名字，再在括号里写出它所含的词，以及对这个词有话要说的概念。这里缺了 73 号：它只说明曾就那条提醒问过智能体，清单便把它略去了。

<details><summary>纪事里没有提醒，或者许多提醒一直未了</summary>

没有什么需要启动：每当有事发生，各条命令和 Claude Code 的钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>就会添上一行。纪事放在 git 自己的文件夹里，即 `.git/four-loops/journal.jsonl`，所以它从不提交，别人也都没有。

但 Claude Code 须在两个时刻调用钩子：智能体写下一个名字之后，以及它那一轮结束之时。由更早的 four-loops 设置的项目，会缺其中一个，或者两个都缺；它的纪事便没有提醒，或者始终不知道提醒的下文。请再次运行 `init`，语言仍用您当初给的那个。它补上缺少的，别的一概不改：

```console
$ four-loops init python
...
completed: .claude/settings.json
...
```

请启动新的 Claude Code 会话，钩子才会生效。

</details>

## 向每个部分问一句话

所谓提醒，是智能体刚写下一个名字时，就其中某个词得到的说明。`remarks:` 那一行统计每条提醒的下文，尚未了结的称为 *open*（未了结），例如这一轮仍在继续时：

```mermaid
flowchart TD
  G["given（已给出）：告诉智能体，这个词在这里是什么意思"] --> E{"一轮结束时，那个名字怎样了？"}
  E -->|"不在了"| M["mended（已改正）"]
  E -->|"还在，智能体也说了原因"| K["kept（已保留）"]
  E -->|"还在，没有原因"| A["问智能体一次：改名，或说明为何保留"]
  A -->|"它改了名"| M
  A -->|"它说了原因"| K
  A -->|"两样都没做"| U["unanswered（未答复）"]
```

- **提醒：智能体改正那个名字了吗**？这里十五个名字中有七个，已不在提醒当初找到它们的地方。多半是因提醒而改的，但纪事说不出一个名字为何消失：也许是文件搬动了，也许是别人删去了名字。保留下来的五个并非失败：智能体给出了原因，原因是否站得住，您在[下文](#读一读名字为何保留)便可看到。为某个名字给过原因之后，若又写下同一个名字，便再计一次保留。*unanswered*（未答复）若很多，说明智能体没有听进去，便结束了一轮。
- **词语：智能体命名之前，会先问吗**？词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>要它们这样做。若这个数字一直是 0，便是没有问。
- **论断<sup>[📚](../lexicon.md#论断 "claim")</sup>：Alloy 说了“不”，之后可有什么改变**？一条论断被推翻，要您回答了它的提问，或者认可<sup>[📚](../lexicon.md#认可 "accept")</sup>了词条<sup>[📚](../lexicon.md#词条 "entry")</sup>的新文字，才算有价值。若推翻之后毫无下文，它便只是噪声，或者仍在等候。
- **提问：您是在选择，还是只在附和**？若您每次都照推荐来选，而且越来越常在看过推荐之后才改，那么作决定的就不再是您了。请少要一些提问，多问您更在意的事。
- **墙<sup>[📚](../lexicon.md#墙 "wall")</sup>：穿墙之处修复了吗**？若一处穿墙出现之后又消失，那便是有个智能体得知了自己的代码该放在哪里。

一个部分若处处是 0，它已让您付出了代价，哪怕只是词汇页上的一行，而至今什么也没有给您。

## 标注几个事件

从清单里挑几条提醒，到文件里看看那个名字，再按编号逐一标注。计数说的是提醒之后发生了什么。提醒对不对，只有您知道，因为错的提醒，智能体也很可能照办：

```console
$ four-loops journal mark 72 wrong "The shop sends a cart, and we name it as it does."
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py  wrong: The shop sends a cart, and we name it as it does.
```

写 `right`（对）或 `wrong`（错）就够了；后面的话，是留给几个星期之后的您看的。标错了？再标一次便是：以最后一次为准。这件事，智能体不能代劳。

十个标注，胜过一百个毫无标注的事件。标注之后，每个部分的那一行末尾会写出它们：

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open; you marked 10: 8 right, 2 wrong
...
```

## 读一读名字为何保留

请从纪事的文件里列出原因，因为 `four-loops journal` 不显示原因，而且只列到二十个事件为止。文件的每一行是一个事件，行末的 `said` 便是原因：

```console
$ grep . "$(git rev-parse --git-common-dir)/four-loops/journal.jsonl" | grep -n '"remark kept"'
...
74:{"at":"2026-12-21T16:45:31Z","what":"remark kept",...,"name":"CartItemDTO","word":"cart","concept":"Basket","said":"The shop calls it so."}
```

开头的数字是事件的编号，标注时用的就是它。把 `"remark kept"` 换成 `"remark given"`，同一条命令便会列出每一条提醒，最早的也在内，各附智能体当时得到的说明。

## 据此行事

- **关于某个词的提醒一错再错**。词条要避开的，是项目用得着的词。请智能体提议一份词条，[去掉这个词](change-what-a-concept-means.md)，或者加一条说明，写清它何时用得对。
- **名字一再保留，原因总是同一个**，上面的命令看得出来。这条原因应当写进词条，每个智能体都会读到它。
- **论断被推翻，却毫无下文**。用 `four-loops check` 看看什么在等候，然后[回答提问](answer-a-question.md)。
- **某个部分从来没有用**。那就不要它：概念不必有论断，词条也可以一个词都不避开。

## 另见

- [纪事](../reference/journal.md)：各种事件，以及每个计数究竟包括什么。
- [命名建议](../reference/advice.md#一轮结束时)：智能体在一轮结束时会被问到什么。

<!-- translates 4b2867fea7f7f2e96022405b1dfbbafda35e8e8e -->
