# 词汇页

智能体动笔之前，词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>先把项目的词告知每一个智能体。词汇页写在项目根目录的 `AGENTS.md` 里，会话一开始，编程智能体便读这个文件；也可以写在[另一个文件](#在另一个文件里)里。`four-loops page` 依据各份[词条](entry.md)写成词汇页，同时写出另外两样东西：

```mermaid
flowchart LR
  entry["每个概念的<br/>CONCEPT.md"]
  entry -->|"写成一行"| page["词汇页，<br/>在 AGENTS.md 里"]
  entry -->|"整份导入"| folder["CLAUDE.md，<br/>在词条旁边"]
  entry -->|"按文件夹"| walls["墙，供<br/>import-linter 使用"]
  page --> every["每个智能体，<br/>一启动便读到"]
  folder --> there["在那里打开<br/>文件的智能体"]
  walls --> server["没有 four-loops<br/>的服务器"]
```

[供 import-linter 使用的墙](walls.md#没有-four-loops-的服务器上的墙)只用于 Python 项目。

`four-loops check` 逐样核对，看是否与 `four-loops page` 所要写的相同。词汇页从不手工编辑。[没有墙的项目](#没有墙的项目的词汇页)只有词汇页这一样。

| 想知道 | 阅读 |
|---|---|
| 词汇页在哪个文件里、哪两个标记之间 | [词汇页的位置](#词汇页的位置) |
| 它吩咐智能体做什么 | [开头](#开头)，以及[没有墙的项目的词汇页](#没有墙的项目的词汇页) |
| 它怎样介绍概念 | [概念的一行](#概念的一行)，以及[尚在提议的概念，那一行怎么写](#尚在提议的概念那一行怎么写) |
| 概念文件夹里的 `CLAUDE.md` 写些什么 | [概念文件夹里的 CLAUDE.md](#概念文件夹里的-claudemd) |
| `check` 何时判为脱节 | [脱节](#脱节) |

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
| 含有一对标记 | 在原处写入词汇页，连标记在内；其余内容，一个字节也不动 |
| 不含标记 | 在末尾加上词汇页，前面空一行 |
| 不存在 | 新建该文件，只写词汇页 |
| 是链接，指向项目内的另一个文件 | 在那个文件里照此办理，链接保留 |
| 是链接，指向项目之外，或无所指 | 链接所指的内容，别的项目可能也在读，所以什么也不写；`check` 报错，直到链接换成文件为止 |
| 只有一个标记，缺了另一个，或标记不止一对 | 什么也不写，并指出放错位置的标记在哪一行；`check` 报错 |

### 在另一个文件里

[设置](settings.md)可以为词汇页另行指定文件，例如 `page = "CLAUDE.local.md"`：这个文件 Claude Code 会读，各人则不把它交给 git。上表对 `AGENTS.md` 所说的一切，这时都适用于那个文件。four-loops 把词汇页写在那里，`AGENTS.md` 里什么也不写；[`init`](template.md) 也不会在 `CLAUDE.md` 里导入它：谁指定了这个文件，谁就负责让智能体读到它。

从前的词汇页若在 `AGENTS.md` 里留有残文，智能体照旧会读，却再没有谁来重写，检查<sup>[📚](../lexicon.md#检查 "check")</sup>因此报错：

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

检查只在 `AGENTS.md` 里找这种残文。设置从前指定过的文件里若还留着词汇页，要由您自己删去。

### 什么时候不写

只要有一份 `CONCEPT.md` 无法解读，`four-loops page` 就什么也不写，只说明错在哪里。这时 `check` 照样比对各行和各文件夹的文件，唯独略过那个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的一行和它文件夹里的文件。

## 开头

词汇页一开头，便说明智能体该如何对待这些词：

- 每个词，都按它在这里的含义使用；
- 往代码里添东西之前，先找出已含有这个想法的概念；
- 用一个词给类型或函数命名之前，先[问它是什么意思](advice.md#询问)；
- 守住[墙](walls.md)；
- 要改词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，只提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，不径自动手；已有提议的，接着往下写；
- 每次提交之前，运行 `four-loops check`。

其中写到的两个文件夹，一个放同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，一个放共享的值，都取自[设置](settings.md)。最后一句 `The concepts, each with its folder:`（各概念，连同其文件夹），后面至少跟着一行时才会出现。

## 没有墙的项目的词汇页

[设置](settings.md)若没有为墙<sup>[📚](../lexicon.md#墙 "wall")</sup>指定文件夹，词条旁边便没有代码，词汇页也就不提代码该放在哪里；只归某个概念做、别的概念都不做的事，写在 `Done by it alone:`（只由它来做）之后。词条若放在 `docs/words/` 之下，词汇页的全文便是这样：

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

那个 `README.md` 是项目自己的文件，four-loops 不写：[指南](../how-to/take-the-words-alone.md)里有一份可供抄用；若是缺了，`check` 会以附注指出。没有智能体在词条的文件夹里工作，所以词条旁边也不写 `CLAUDE.md`。

## 概念的一行

开头之后，每个有 `CONCEPT.md` 的概念各占一行，按文件夹排序：

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| 部分 | 取自 |
|---|---|
| 名字 | 词条的标题 |
| 文件夹 | 词条所在之处，从项目根目录算起 |
| 用途 | *Purpose* 的第一个句子：句点、问号或叹号之后是空格或文末，句子便到此为止；`e.g.` 和 `i.e.` 的句点不算 |
| `Avoid:` | *Words to avoid*，次序照旧；没有则略去 |
| `Done only there:` | *Done here and nowhere else*，全文 |

各段文本都并入一行，首字母改为小写；第一个单词里若另有大写字母，例如 `SQL`，则不改。

要避开的词之后，用括号写明该改说什么，再写附带的说明，词条给出哪样便写哪样：`purchase (say order)`、`status (say payment, once the order is paid)`、`rule (a claim is to be broken, not obeyed)`，或者只有 `layer`。

## 尚在提议的概念，那一行怎么写

概念的文件夹里若有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md`，这个概念便排在其他所有概念之后，彼此也按文件夹排序。这一行写出名字和文件夹，免得提议等候期间，有人给这个想法另取名字，或另找地方：

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

提议的文本还不是负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的话，所以这一行不提它说了什么。提议在，这一行才在：请把词汇页连同其中写到的提议一并提交，[`accept` 给出的那一行](acceptance.md#accept)便是这样做的；删去提议之后，请运行 `four-loops page`。克隆下来的仓库若有词汇页而没有那份提议，`check` 便报错。提议若是改动已有的词条，认可<sup>[📚](../lexicon.md#认可 "accept")</sup>之前，词汇页毫无变化。

## 概念文件夹里的 CLAUDE.md

每个概念文件夹里的 `CLAUDE.md` 都导入词条，智能体一在那里打开文件，便得到词条的全文；仅为提议的概念还没有这个文件。若没有 `CLAUDE.md`，`four-loops page` 便写一份，共两行：一行注释，说明是谁写的；一行导入：

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

`CLAUDE.md` 若是人写的，原文保留。其中只要有一行是 `@CONCEPT.md`，别无他物，便算相符；缺了这一行，`four-loops page` 会在末尾补上。

`CLAUDE.md` 若是链接，或上面有哪一级文件夹是链接，便绝不替换，也绝不改写链接所指的内容。这时若缺了那一行，`four-loops page` 什么也不写，`check` 则报错并指出那个链接，直到它换成文件或文件夹为止：

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## 脱节

`four-loops check` 逐行比对词汇页：

- 开头、标记和各行的次序，必须与 `four-loops page` 所要写的相同；
- 每个概念的一行也须如此：内容有出入，整行缺失，或概念已经不在而这一行还留着，都是脱节。

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

git 若忽略该文件，这两行便都不说提交的事。

词条若在等候负责人，不论是新写的、仅为提议、就地改动过，还是已经不在，该概念的一行和文件夹里的文件都可能脱节。这样的文件无论多少，合为一条附注，检查并不因此失败；但提议若无法解读，[还谈不上等候谁](acceptance.md#概念的状况)。其余的脱节都是错误，由 `four-loops page` 修复。保存下来的只有已认可文本的指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>，所以概念在等候时，手工改过的一行与等候中的一行，无从分辨。

`check` 只要有一行指出某个链接，不论其他各行说什么，这些文件 `four-loops page` 一个也不写，直到链接换成文件或文件夹为止。

<!-- translates 68d73d39d2d1a3d027b6dde0632c7d080192d654 -->
