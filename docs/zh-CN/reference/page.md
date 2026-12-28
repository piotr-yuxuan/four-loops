# 词汇页

智能体动笔之前，词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>先把项目的词告知每一个智能体。它在项目根目录的 `AGENTS.md` 里，编程智能体在会话开始时会读这个文件；也可以在[另一个文件](#在另一个文件里)里。`four-loops page` 依据各份[词条](entry.md)写出它，同时写出另外两样东西：

```mermaid
flowchart LR
  entry["每个概念的<br/>CONCEPT.md"]
  entry -->|"写成一行"| page["词汇页，<br/>在 AGENTS.md 里"]
  entry -->|"整份导入"| folder["CLAUDE.md，<br/>在词条旁边"]
  entry -->|"按其文件夹"| walls["墙，供<br/>import-linter 使用"]
  page --> every["每个智能体，<br/>一启动便读到"]
  folder --> there["在那里打开<br/>文件的智能体"]
  walls --> server["没有 four-loops<br/>的服务器"]
```

[供 import-linter 使用的墙](walls.md#没有-four-loops-的服务器上的墙)只用于 Python 项目。

`four-loops check` 把每一样与 `four-loops page` 会写出的内容相比。谁也不手工编辑词汇页。[没有墙的项目](#没有墙的项目的词汇页)只得到词汇页一样。

| 想知道 | 阅读 |
|---|---|
| 词汇页在哪个文件里、哪两个标记之间 | [词汇页的位置](#词汇页的位置) |
| 它吩咐智能体做什么 | [开头](#开头)，以及[没有墙的项目的词汇页](#没有墙的项目的词汇页) |
| 它怎样说一个概念 | [概念的一行](#概念的一行)，以及[仅为提议的概念的一行](#仅为提议的概念的一行) |
| 概念文件夹里的 `CLAUDE.md` 有什么内容 | [文件夹的文件](#文件夹的文件) |
| `check` 何时认为它们脱节 | [脱节](#脱节) |

## 词汇页的位置

词汇页夹在两个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>之间，每个标记独占一行：

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
...
<!-- /four-loops:page -->
```

开头的标记，是以 `<!-- four-loops:page` 起头的一行，后面写什么都可以。结尾的标记，就是 `<!-- /four-loops:page -->` 这一行。

| `AGENTS.md` | `four-loops page` 做什么 |
|---|---|
| 含有一对标记 | 在原处写入词汇页，连标记在内；其余每个字节都保持原样 |
| 不含标记 | 在末尾加上词汇页，前面空一行 |
| 不存在 | 创建它，其中只有词汇页 |
| 是链接，指向项目内的另一个文件 | 在那个文件里照此办理，链接保留 |
| 是链接，指向项目之外，或指向不存在之处 | 什么也不写，因为链接所指的内容，别的项目可能也在读；`check` 报错，直到有一个文件取代链接 |
| 只有一个标记而缺另一个，或有不止一对 | 什么也不写，并指出位置不当的标记在哪一行；`check` 报错 |

### 在另一个文件里

[设置](settings.md)可以为词汇页指定另一个文件，例如 `page = "CLAUDE.local.md"`：Claude Code 会读它，各人则自行把它留在 git 之外。上表就 `AGENTS.md` 所说的一切，这时便适用于那个文件。four-loops 把词汇页写在那里，在 `AGENTS.md` 里什么也不写；[`init`](template.md) 也不在 `CLAUDE.md` 里加上对它的导入：谁指定了这个文件，谁就负责让智能体读到它。

从前的词汇页留在 `AGENTS.md` 里的内容，会使检查<sup>[📚](../lexicon.md#检查 "check")</sup>报错，因为智能体仍会继续读它，却再也没有什么会重写它：

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

检查只在 `AGENTS.md` 里寻找这种内容。设置从前指定过的文件里若还留有词汇页，要由您自己删去。

### 何时什么也不写

只要有一份 `CONCEPT.md` 无法解读，`four-loops page` 就什么也不写，并说明它错在哪里。这时 `check` 仍比对其他各行，唯独不比对那个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的一行；也仍比对各文件夹的文件，唯独不比对它的。

## 开头

词汇页一开头，便说明智能体该如何对待这些词：

- 每个词，都按它在这里的含义使用；
- 往代码里添东西之前，先找已经装着这个想法的概念；
- 用一个词给类型或函数命名之前，先[问它是什么意思](advice.md#询问)；
- 守住[墙](walls.md)；
- 要改动词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，就提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，不可径自改动；已有提议的，接着它往下写；
- 每次提交之前，运行 `four-loops check`。

其中写出的文件夹，即同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>的文件夹和共享值的文件夹，取自[设置](settings.md)。最后一句 `The concepts, each with its folder:`（各概念，连同其文件夹），只有后面跟着至少一行时才会出现。

## 没有墙的项目的词汇页

[设置](settings.md)若没有为墙<sup>[📚](../lexicon.md#墙 "wall")</sup>指定文件夹，词条旁边便没有代码。词汇页于是不提代码该放在哪里；只由某个概念来做、别的概念都不做的事，写在 `Done by it alone:`（只由它来做）之后。一个项目的词条若在 `docs/words/` 之下，整个词汇页便是这样：

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
## The words of this project

Each word below names one idea of this project. Its entry, the `CONCEPT.md` in the folder named beside it, says
what it means.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you name a type or a function after one of them, or change what it does, read its entry.
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
- Where `four-loops` is installed, `four-loops ask <word>` says what a word means here and which names hold it.
- Only whoever answers for the words, whom `docs/words/README.md` names, changes an entry. To propose a change, write
  the whole new text to `CONCEPT.proposed.md` in the same folder, and tell them. Where such a file is there
  already, go on from it.

The words, each with the folder of its entry:

- **Pantry** (`docs/words/pantry/`): know what is at home, so that nothing is bought twice. Avoid: stock (say pantry). Done by it alone: deciding what is at home.
<!-- /four-loops:page -->
```

four-loops 不写那个 `README.md`，它是项目自己的文件：[指南](../how-to/take-the-words-alone.md)给出一份供您抄用，缺了它，`check` 会以附注指出。词条旁边也不写 `CLAUDE.md`，因为没有智能体在那个文件夹里工作。

## 概念的一行

开头之后，每个有 `CONCEPT.md` 的概念各占一行，按文件夹排序：

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| 部分 | 来自 |
|---|---|
| 名字 | 词条的标题 |
| 文件夹 | 词条所在之处，从项目的根算起 |
| 用途 | *Purpose* 的第一个句子，到第一个后面是空格或文末的句点、问号或叹号为止，但 `e.g.` 或 `i.e.` 的句点不算 |
| `Avoid:` | *Words to avoid*，按其次序；没有时略去 |
| `Done only there:` | *Done here and nowhere else*，全文 |

各段文本都写在一行之内。其首字母改为小写，除非第一个单词里另有大写字母，例如 `SQL`。

要避开的词之后，用括号写明该改说什么，再写附带的说明，词条给出哪样便写哪样：`purchase (say order)`、`status (say payment, once the order is paid)`、`rule (a claim is to be broken, not obeyed)`，或者只有 `layer`。

## 仅为提议的概念的一行

文件夹里有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md` 的概念，排在所有其他概念之后，也按文件夹排序。它的一行给出名字和文件夹，好让提议等候期间，没有人给这个想法另取一个名字，或另找一个地方：

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

这一行不提文本说了什么，因为那还不是负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的话。提议在，这一行才在：请把词汇页连同它所写出的提议一并提交，[`accept` 给出的那一行](acceptance.md#accept)便是这样做的；删去一份提议之后，请运行 `four-loops page`。某个克隆若有词汇页而没有那份提议，`check` 便报错。改动已有词条的提议，在认可<sup>[📚](../lexicon.md#认可 "accept")</sup>之前，不会使词汇页有任何改变。

## 文件夹的文件

每个概念文件夹里的 `CLAUDE.md` 都导入词条，智能体在那里打开文件时，便得到词条的全文；仅为提议的概念还没有这个文件。没有这个文件时，`four-loops page` 写出一份，共两行，一行是注释，说明由谁所写，一行是导入：

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

`CLAUDE.md` 若是人写的，其文本保留。其中只要有一行恰为 `@CONCEPT.md`，别无他物，它便是相符的；缺了这一行，`four-loops page` 会在末尾加上。

`CLAUDE.md` 若是链接，或位于本身是链接的文件夹之下，则绝不替换，链接所指的内容也绝不写入。它若缺了那一行，`four-loops page` 什么也不写，`check` 则报错并指出那个链接，直到有一个文件或文件夹取代它：

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## 脱节

`four-loops check` 逐行比对词汇页：

- 开头、标记和各行的次序，必须与 `four-loops page` 会写出的相同；
- 每个概念的一行也必须相同：与之不同，或者缺了，或者概念已经不在而这一行还留着，都是脱节。

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

git 若忽略该文件，这两行便都不提提交。

词条在等候负责人的概念，不论它是新的、仅为提议、就地改动过，还是已经不在，都可能使自己的一行和文件夹的文件脱节。所有这样的文件合为一条附注，不使检查失败；但提议无法解读的概念，[还谈不上等候谁](acceptance.md#概念的状况)。其他任何脱节都是错误，由 `four-loops page` 修复。概念在等候时，手工改过的一行与等候中的一行，无从分辨，因为保存下来的只有已认可文本的指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>。

`check` 只要有一行指出某个链接，`four-loops page` 就不写这些文件中的任何一个，不论其他各行说什么，直到有一个文件或文件夹取代链接。

<!-- translates 68d73d39d2d1a3d027b6dde0632c7d080192d654 -->
