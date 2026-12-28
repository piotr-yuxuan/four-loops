# 认可

认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，是负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>对展示给自己的一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的文字，即[它的词条](entry.md)和[它的论断](claims.md)，在终端键入的一声 `yes`。four-loops 记下负责人所认可的内容；此后若有任何改动，便等候负责人，但不会使检查<sup>[📚](../lexicon.md#检查 "check")</sup>失败。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="只写下 CONCEPT.proposed.md 时，概念仅为提议；写下 CONCEPT.md 时，从未认可。一声 yes，二者都成为已认可。此后，有人提议，它便有提议，直到 yes，若文件仍如所认可，则 no 亦可；或文件就地改动，它便是认可后有改动，直到 yes；或词条移除，它便已不在，由一声 yes 了结。" src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **除*已认可*之外，每种状态都等候负责人**，[`check` 为每一种都备有一行](#概念的状况)。
- **谁都可以提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，只有负责人能认可**（[为什么](../why/why-only-you-accept.md)）。
- **`no` 移除提议**，概念的状况随即如其文件所示。仅为提议的概念，则什么也不留下。

## 文件

| 文件 | 内容 | 由谁写入 |
|---|---|---|
| `CONCEPT.md`、`CONCEPT.als` | 词条及其论断的现状 | 负责人，或由 `four-loops accept` 依提议写入 |
| `CONCEPT.proposed.md`、`CONCEPT.proposed.als` | 一份提议，即旁边那个文件的完整新文字 | 任何人 |
| `.four-loops/accepted/<name>.toml` | 负责人对一个概念所认可的内容 | `four-loops accept` |

文件夹里有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md`，便是首次提议一个概念。

一个文件同时只有一份提议在等候。后来的提议者须接着它写：若只从词条<sup>[📚](../lexicon.md#词条 "entry")</sup>写起，新的文字就会顶替它，负责人便永远看不到它所求为何。

### 记录

```toml
# What the owner accepted, written by `four-loops accept` at a terminal. An edit here accepts nothing.
concept = "Order"
on = 2026-12-22
words = "Milk added to a paid order is a new order."

[files]
"CONCEPT.als" = "sha256:..."
"CONCEPT.md" = "sha256:..."
```

- **它的名字**取自概念的名字：标题转为小写，每一串字母和数字以外的字符并为一个连字符。*Shopping list* 得 `shopping-list.toml`。两个概念的标题若得出同一个文件，便算同名，而同名是错误。每个概念一份记录，因此两个分支只有在都认可了同一个概念时才会冲突。
- **`words`** 只在负责人附了话时才有。
- **指纹**<sup>[📚](../lexicon.md#指纹 "digest")</sup>是文件内容的指纹，其中行尾的 `\r\n` 按 `\n` 计。
- **文件夹不作记录**，因此搬动它无须劳动负责人。
- **即使 git 忽略这些记录，它们照样算数**，[提问](questions.md#文件)也一样。
- **名字以 `.` 开头的文件**，例如编辑器留在那里的锁文件，既不是记录，也不是提问。
- **名字不是 four-loops 所起的文件**，例如两台机器写了同一份记录时，在机器之间复制文件夹的程序所留下的副本，算作无法解读。

## 概念的名字

概念的名字就是其 `CONCEPT.md` 的标题。只有在没有词条时，提议的标题才算数。提议若改了标题，一声 `yes` 便写下新名字的记录，并移除旧名字的记录。

## 概念的状况

`four-loops check` 为每个等候负责人的概念给出一行，检查照样通过：

| 行 | 何时 |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | 没有记录用它的名字 |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | 另有一个错误也点名这份记录，并说明原因 |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | 某个文件与其指纹不符，或新出现，或不见了 |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | 有提议在等候，无论文件状况如何 |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | 有记录，却没有词条或提议用它的名字 |

有提议在等候时，检查按提议读取词条和论断<sup>[📚](../lexicon.md#论断 "claim")</sup>：有提议的读提议的文字，没有提议的读文件的现状。无法解读的词条是错误，修复之前不等候任何人。

无法解读的记录，例如夹着合并冲突符号的，是一个错误，错误里会点明修复它的命令。这样的记录不认可任何东西：`accept` 会重新展示全文，并重写记录。若没有概念用该文件的名字，例如它是一份副本，那么负责人说了 `yes`，这条命令便把它移除。这并不终止任何认可，因为这样的文件本来就不认可任何东西。

## accept

`four-loops accept [<concept>]`，供负责人在终端使用，把等候负责人的内容全部走一遍，一个概念接一个概念，已不在的概念在先。给出名字时只走一个概念，以其标题或文件夹指称，文件夹只写最后一段亦可，大小写不限：`Order`、`order`、`src/order`。文件夹优先于标题，标题优先于文件夹的最后一段。名字若为几个概念所共有，则拒绝，并列出每个概念的文件夹。

```console
$ four-loops accept

Order, in src/order/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Words to use
- - status
  ## Words to avoid
+ - status: say payment

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
> yes, a status is what the van has
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Order' -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' 'src/order/CONCEPT.proposed.md'
```

此处没有什么等候负责人时，它会说明，并列出仓库中其他每个有内容等候负责人的工作树，附上在那里该运行的命令。负责人若指名了一个概念，它只就那一个作答，`Nothing of Pantry awaits you here.`（此处没有 Pantry 的内容等候您），因为可能还有别的概念在等候。

### 它展示什么

对每个概念，依此次序：

1. 概念、它的文件夹，以及总共有几个。
2. 其论断，以将要认可的文字而论，是否成立：`With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`（按提议，它的论断成立：没有找到与之相反的案例。它们引用了其中 2 个句子）；没有提议时则为 `As it stands, ...`（按现状……）。这个数字，是文字中由某个 `check` 引用的句子数，全句或部分引用均算，每句只计一次：其余的句子未曾试过。若有论断被推翻，它会指名是哪些，以及检查发现了什么：`its sentences may not all hold together (PaidOnce)`（它的句子也许不能同时成立）。论断被推翻，或没有 Alloy 可用来检验它们，都不妨碍负责人认可。
3. 概念为何等候负责人。若有关于它的待答的[提问](questions.md)，便有一行指名第一则，须先行回答：`A question about it is open, one-pantry: answer it first, since your answer may change this text.`（关于它有一则待答的提问，即 one-pantry：请先回答它，因为您的回答可能改变这段文字）。负责人仍可照样认可。
4. 负责人所认可的内容：

   | 所涉 | 展示给负责人的 |
   |---|---|
   | 一份提议，而其文件仍如上次所认可 | 有改动的行：去掉的行前标 `-`，新增的行前标 `+`；每组改动置于所属节的标题之下，在论断里则置于上方最近的、没有缩进的那一行之下 |
   | 同上，但这些行中有节的标题或围栏代码块的符号，或在论断里含有花括号或注释符号 `/*`、`*/` | 先是有改动的行，再是文件的全文，因为上方的行一改，留下的行含义也可能随之不同；新文件不在此列，例如第一批论断，其所有的行都已在其中 |
   | 已不在的概念 | 仅此一点 |
   | [无法解读的记录](#概念的状况)，且没有概念用它的名字 | 原因，然后是 `No concept bears its name, and it accepts nothing.`（没有概念用它的名字，它也不认可任何东西） |
   | 其他任何情形 | 每个文件的全文 |

   论断排在词条文字的上方，自有标题，说明它们是写给求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的，负责人不必读。提议若只改动论断，标题便不这样说。
5. 在负责人键入的那一行的正上方，再说一次，因为文字可能占满几屏：先是第二项所说的内容，但“论断成立”不再重复；然后是 `The lines above the text say more.`（文字上方的几行说得更详细），以及关于待答的提问的那一行。

### 负责人键入什么

每段文字之后，它接收一行，由其第一个词决定，大小写不限。空格或 `,` `.` `:` `;` `!` 之一即为该词的结尾：

| 行 | 作用 |
|---|---|
| `yes`，其后有无附言均可 | 认可所展示的内容。每份提议取代其对应的文件，指纹连同日期和附言一并记录。对于已不在的概念，则终止其认可：`Ended: the acceptance of Run.`（已终止：对 Run 的认可）。对于无法解读、且没有概念用其名字的记录，只移除那一个文件：`Removed: .four-loops/accepted/run-1.toml.`（已移除该文件） |
| `no`，有无理由均可 | 移除提议，并把理由原样打印出来；项目中没有文件保存这理由，但[纪事](journal.md)会。没有提议在等候时，不改动任何文件，文字仍等候负责人。 |
| 其他任何内容，空行在内 | 什么也不改，转到下一个概念。`not yet`、`no-one asked` 和 `yes?` 既不是 `yes`，也不是 `no`。 |
| 输入的结尾，即 Ctrl-D | 什么也不改，并结束这一趟。此前所认可的保留不变，给 git 的那一行照样给出。若此概念之后还有别的在等候，提示符会说明。 |

一行所回答的，是其上方展示的文字：提示符出现之前键入或粘贴的内容一概丢弃。

展示给负责人的是什么，认可的便是什么：若概念的某个文件在负责人阅读期间有了改动，则既不认可也不婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>任何东西，并告知负责人。

### 概念何时不呈给负责人

遇到下列情形，只打印原因，不展示文字：

- 它的词条无法解读；
- Alloy [拒绝它的论断](claims.md#检查结果的写法)，例如无法解析的论断，或论断里有单独的回车符；
- 提议给它的名字属于另一个概念，或属于一个已不在的概念，而负责人尚未终止后者的认可。两份同名的提议，负责人先认可的那一份得到这个名字，另一份随即遭到拒绝。

`four-loops decline` 仍可移除这样的提议。

### 认可之后

所认可的词条若含有负责人在[一则回答](questions.md)里选定的句子，该回答便标为已落实。

每次认可之后，由词条生成的内容都会重写，与 [`four-loops page`](commands.md#page) 所做的相同。若无法重写，例如另一份词条无法解读，它会说明，而认可依然有效。

### 给 git 的那一行

`accept` 以一行命令结尾，把所认可的内容和随之写下的内容存入 git，不论暂存了什么。提交之前，其他工作树都没有这些内容。

- **提交信息**。涉及几个概念时，提交的标题写明数目，正文列出名字。因无法解读而移除的记录不算概念：提交会写 `Remove a record that does not read`（移除一份无法解读的记录），仅此一事时写在标题里，否则写在正文里。
- **这一行会带上词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>所指名的内容**。重写的内容说到项目的每个概念；词汇页到了哪里，而它所指名的词条没有到，`check` 便会在哪里失败。因此，凡是上一次提交尚未包含的其他概念，这一行都加上其词条和论断；仅为提议的概念，则加上其提议。这不认可任何东西：这样的概念照旧等候负责人，只是如今在每个工作树里都如此。提交的正文会指名它，如 `Add what the page names too: Refund`（一并加入词汇页所指名的内容：Refund）。此外这一行不含别的：既没有改动词条的提议，也没有提交之后又编辑过的词条。
- **凡是 git 忽略且未跟踪的内容，这一行都略去**，因为 git 会拒绝它。这时上方有一句话列出这些文件，因为其他工作树和克隆都不会有它们：`Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.`（git 忽略这些文件：其他工作树和克隆都不会有）。若所写的内容全在 git 忽略之列，便只有这句话，没有那一行。
- **这一趟因错误而中止**，那一行也照样给出。
- **合并、变基或拣选（cherry-pick）尚未完成时**，这一行把上述内容全部加进去，但不提交：由结束该操作的那次提交来保存。若 git 没有这样的提交要做，例如停在 `break` 的变基，则由负责人提交所加入的内容，这一行的上方有一句话说明。

### 转义显示的内容

凡是终端会遵从的字符、不显示任何东西的字符，或会重排一行次序的字符，都显示为 `\u{1b}` 这样的形式，在此处如此，在 `check` 和各种拒绝所打印的一切里也如此：除换行符和制表符之外的每个控制字符；不显示任何东西的字符，即 Unicode 列为 `Default_Ignorable_Code_Point` 的，例如软连字符、变体选择符和标签字符；方向符号，U+202A 至 U+202E 以及 U+2066 至 U+2069；分隔符 U+2028 和 U+2029；注释符号，U+FFF9 至 U+FFFB。

所展示的一行就是文字的一行，只以 `\n` 结尾。紧靠其前的回车符是 Windows 的习惯，不改变什么：只在这一点上不同的提议，显示 `(no line changes)`（没有改动的行）。在其他任何位置，回车符都留在行内，显示为 `\u{d}`。Alloy 在那里也会断行，把负责人以为是注释余下部分的内容当真照办：含有这种回车符的论断[会遭到拒绝](claims.md#文件)。

## decline

`four-loops decline <concept>`，供负责人在终端使用，立即移除一个概念的提议；git 若跟踪过该提议，则打印把这件事存入 git 的那一行。该概念若仅为提议，[词汇页](page.md#仅为提议的概念的一行)便去掉它的那一行，与答 `no` 之后相同：由词条生成的内容随即重写，与认可之后相同。没有提议在等候时，它什么也不改，并说明概念的状况。

## 退出状态

| 状态 | 何时 |
|---|---|
| 0 | 无论负责人键入什么；以及没有什么等候负责人时。 |
| 1 | 标准输入不是终端：什么也不展示，什么也不改。或者，某个概念无法呈给负责人，或在负责人阅读期间有了改动。 |
| 2 | 项目中没有用这个名字或在这个文件夹里的概念，或有好几个，或者根本没有项目。 |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
