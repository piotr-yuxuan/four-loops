# 认可

负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>看过展示出来的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>文字，即[词条](entry.md)和[论断](claims.md)，在终端键入 `yes`，便是认可<sup>[📚](../lexicon.md#认可 "accept")</sup>。four-loops 记下所认可的内容；此后若有任何改动，便等候负责人，检查<sup>[📚](../lexicon.md#检查 "check")</sup>却不因此失败。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="只写下 CONCEPT.proposed.md，概念便仅为提议；写下 CONCEPT.md，便是从未认可。一声 yes，两者都成为已认可。此后，有人另作提议，便是有提议，直到 yes；文件若仍如认可时那样，no 也行。有人就地改动文件，便是认可后有改动，直到 yes。词条移除，便是已不在，由一声 yes 了结。" src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **除*已认可*之外，每种状态都等候负责人**，[`check` 各有一行说明](#概念的状况)。
- **谁都可以提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，只有负责人能认可**（[为什么](../why/why-only-you-accept.md)）。
- **`no` 移除提议**，概念的状况便以现有文件为准。概念若仅为提议，则什么也不留下。

## 文件

| 文件 | 内容 | 由谁写入 |
|---|---|---|
| `CONCEPT.md`、`CONCEPT.als` | 词条及其论断的现状 | 负责人，或由 `four-loops accept` 依提议写入 |
| `CONCEPT.proposed.md`、`CONCEPT.proposed.als` | 提议，即旁边那个文件的完整新文字 | 任何人 |
| `.four-loops/accepted/<name>.toml` | 某个概念中，负责人所认可的内容 | `four-loops accept` |

文件夹里有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md`，便是首次提议一个概念。

一个文件同时只有一份提议在等候。后来的提议者须接着它写：若只从词条<sup>[📚](../lexicon.md#词条 "entry")</sup>写起，新的文字便顶替了它，负责人就永远看不到它提的是什么。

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

- **记录的名字**取自概念的名字：标题转为小写，字母和数字以外的字符，每一串并为一个连字符。*Shopping list* 得 `shopping-list.toml`。两个概念的标题若得出同一个文件，便算同名，而同名是错误。每个概念一份记录，所以两个分支唯有都认可了同一个概念，才会冲突。
- **`words`**，负责人附了话才有。
- **指纹**<sup>[📚](../lexicon.md#指纹 "digest")</sup>取自文件内容，行尾的 `\r\n` 按 `\n` 计。
- **文件夹不作记录**，所以搬动它无须劳动负责人。
- **git 即使忽略这些记录，记录照样算数**，[提问](questions.md#文件)也一样。
- **名字以 `.` 开头的文件**，例如编辑器留下的锁文件，既不是记录，也不是提问。
- **名字不是 four-loops 所起的文件**，算作无法解读，例如两台机器写了同一份记录，在机器之间复制文件夹的程序所留下的副本。

## 概念的名字

概念的名字就是其 `CONCEPT.md` 的标题。没有词条，提议的标题才算数。提议若改了标题，答一次 `yes`，便写下新名字的记录，并移除旧名字的记录。

## 概念的状况

凡等候负责人的概念，`four-loops check` 各记一行，检查照样通过：

| 行 | 何时 |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | 没有以它为名的记录 |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | 另有错误也指名这份记录，并说明原因 |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | 某个文件与其指纹不符，或新出现，或不见了 |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | 有提议在等候，无论文件状况如何 |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | 有记录，却没有以它为名的词条或提议 |

若有提议在等候，检查按提议读取词条和论断<sup>[📚](../lexicon.md#论断 "claim")</sup>：有提议的读提议的文字，没有提议的读文件的现状。词条无法解读，是错误，修复之前不等候任何人。

记录无法解读，例如夹着合并冲突符号，是错误，并指明用来修复的命令。这样的记录不算认可：`accept` 会重新展示全文，并重写记录。若没有概念以该文件为名，例如它只是副本，负责人答了 `yes`，这条命令便把它移除。认可并不因此终止，这样的文件本来就不算认可。

## accept

`four-loops accept [<concept>]` 供负责人在终端使用，把等候负责人的内容逐个概念过一遍，已不在的概念在先。写了名字，便只过那一个概念：标题或文件夹均可作名字，文件夹只写最后一段亦可，大小写不限，如 `Order`、`order`、`src/order`。文件夹优先于标题，标题优先于文件夹的最后一段。名字若为几个概念所共有，则遭拒绝，并列出各自的文件夹。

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

此处若没有什么等候负责人，它便照此说明，并列出仓库中另有内容等候负责人的各个工作树，附上该在那里运行的命令。负责人若指名了概念，它只就那一个作答：`Nothing of Pantry awaits you here.`（此处没有 Pantry 的内容等候您），因为别的概念也许还在等候。

### 它展示什么

每个概念都依下列次序展示：

1. 概念、它的文件夹，以及总共有几个。
2. 按将要认可的文字，论断是否成立：`With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`（按提议，论断成立：没有找到与之相反的案例。论断引用了其中 2 个句子）；没有提议，则为 `As it stands, ...`（按现状……）。数字指文字中有 `check` 引用的句子数，引全句或引部分均算，每句只计一次：其余的句子未曾试过。若有论断被推翻，便指名是哪些，并写明检查的结果：`its sentences may not all hold together (PaidOnce)`（它的句子也许不能同时成立）。论断被推翻也好，没有 Alloy 可用来检验也好，都不妨碍负责人认可。
3. 概念为何等候负责人。若有相关的[提问](questions.md)待答，便有一行指名第一个，须先行回答：`A question about it is open, one-pantry: answer it first, since your answer may change this text.`（有一个相关的提问待答，即 one-pantry：请先作答，您的回答可能改变这段文字）。负责人仍可照样认可。
4. 负责人所认可的内容：

   | 所涉 | 展示给负责人的 |
   |---|---|
   | 提议，其文件仍如上次所认可 | 有改动的行：去掉的行前标 `-`，新增的行前标 `+`；每组改动置于所属节的标题之下，在论断里则置于上方最近一个没有缩进的行之下 |
   | 同上，但这些行中有节的标题或围栏代码块的符号，或在论断里含有花括号或注释符号 `/*`、`*/` | 先列有改动的行，再列文件全文：上方的行一改，留下的行含义也可能随之不同；新文件不在此列，例如第一批论断，各行都已列出 |
   | 已不在的概念 | 只说明它已不在 |
   | [无法解读的记录](#概念的状况)，且没有概念以它为名 | 原因，然后是 `No concept bears its name, and it accepts nothing.`（没有概念以它为名，它也不算认可） |
   | 其他任何情形 | 每个文件的全文 |

   论断排在词条文字的上方，自有标题，说明这是写给求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的，负责人不必读。提议若只改动论断，标题便不这样说。
5. 文字可能占满几屏，所以紧靠负责人键入的那一行上方，再说一次：先是第二项所说的内容，只是“论断成立”不再重复；然后是 `The lines above the text say more.`（文字上方的几行说得更详细），以及提问待答的那一行。

### 负责人键入什么

每段文字之后读取一行，以第一个词为准，大小写不限。遇到空格，或 `,` `.` `:` `;` `!` 之一，这个词便到此为止：

| 行 | 作用 |
|---|---|
| `yes`，其后有无附言均可 | 认可所展示的内容。每份提议取代对应的文件，指纹连同日期和附言一并记录。概念若已不在，则终止对它的认可：`Ended: the acceptance of Run.`（已终止：对 Run 的认可）。记录若无法解读，又没有概念以它为名，则只移除那一个文件：`Removed: .four-loops/accepted/run-1.toml.`（已移除该文件） |
| `no`，有无理由均可 | 移除提议，并把理由原样打印出来；理由不存入项目的任何文件，只记入[纪事](journal.md)。若没有提议在等候，则不改动任何文件，文字仍等候负责人。 |
| 其他任何内容，空行在内 | 什么也不改，转到下一个概念。`not yet`、`no-one asked` 和 `yes?` 既不是 `yes`，也不是 `no`。 |
| 输入结束，即 Ctrl-D | 什么也不改，这一趟就此结束。此前所认可的照旧保留，给 git 的那一行照样给出。后面若还有概念在等候，提示符会说明。 |

键入的一行，回答的是其上方展示的文字：提示符出现之前键入或粘贴的一概丢弃。

展示给负责人的是什么，认可的便是什么：负责人阅读期间，概念的文件若有改动，则既不算认可，也不算婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>，并告知负责人。

### 概念何时不呈给负责人

遇到下列情形，只打印原因，不展示文字：

- 它的词条无法解读；
- Alloy [拒绝它的论断](claims.md#检查结果的写法)，例如无法解析的论断，或论断里有单独的回车符；
- 提议给它起的名字已属另一个概念，或属于一个已不在的概念，而负责人尚未终止对后者的认可。两份提议若同名，负责人先认可哪一份，名字便归哪一份，另一份随即遭拒绝。

`four-loops decline` 仍可移除这样的提议。

### 认可之后

所认可的词条若含有负责人在[一则回答](questions.md)里选定的句子，该回答便标为已落实。

每次认可之后，由词条生成的内容都会重写，与 [`four-loops page`](commands.md#page) 所做的相同。若无法重写，例如另一份词条无法解读，便会说明，认可依然有效。

### 给 git 的那一行

`accept` 最后给出一行命令，把所认可的内容和随之写下的内容存入 git，不论暂存区里有什么。提交之前，其他工作树都没有这些内容。

- **提交信息**。概念若不止一个，标题写明数目，正文列出名字。因无法解读而移除的记录不算概念：提交信息写作 `Remove a record that does not read`（移除一份无法解读的记录），若仅此一事，写在标题里，否则写在正文里。
- **这一行连词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>所指名的内容一并带上**。重写的内容涉及项目的每个概念；词汇页到了哪里，它所指名的词条若没有跟到，`check` 便在哪里失败。所以，上一次提交尚未包含的其他概念，这一行都加上词条和论断；概念若仅为提议，则加上提议。这不算认可：这些概念照旧等候负责人，只是如今在每个工作树里都等候着。提交信息的正文会指名，如 `Add what the page names too: Refund`（一并加入词汇页所指名的内容：Refund）。除此之外别无其他：改动词条的提议不在其内，提交之后又编辑过的词条也不在其内。
- **git 忽略而又未跟踪的文件，这一行一概略去**，否则 git 会拒绝。这些文件，其他工作树和克隆里都不会有，所以这一行上方有一句话把它们列出：`Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.`（git 忽略这些文件：其他工作树和克隆里都不会有）。写下的内容若全在 git 忽略之列，便只有这句话，没有那一行。
- **这一趟因错误而中止**，那一行也照样给出。
- **合并、变基或拣选（cherry-pick）尚未完成时**，这一行把上述内容全部加进去，但不提交：留待结束该操作的那次提交来保存。git 若没有这样的提交要做，例如变基停在 `break`，则由负责人提交所加入的内容，这一行上方有一句话说明。

### 转义显示的内容

终端会当作指令执行的字符、不显示任何东西的字符，以及会重排一行次序的字符，一律显示为 `\u{1b}` 这样的形式；此处如此，`check` 和各种拒绝所打印的内容也如此：换行符和制表符以外的每个控制字符；不显示任何东西的字符，即 Unicode 列为 `Default_Ignorable_Code_Point` 的，例如软连字符、变体选择符和标签字符；方向符号，U+202A 至 U+202E 以及 U+2066 至 U+2069；分隔符 U+2028 和 U+2029；注释符号，U+FFF9 至 U+FFFB。

所展示的一行就是文字的一行，只以 `\n` 结尾。紧靠其前的回车符是 Windows 的习惯，不改变什么：提议若只在这一点上不同，则显示 `(no line changes)`（没有改动的行）。回车符若在别处，便留在行内，显示为 `\u{d}`。Alloy 在那里也会断行，负责人以为余下的仍是注释，它却当真照办：论断若含有这种回车符，[会遭到拒绝](claims.md#文件)。

## decline

`four-loops decline <concept>` 供负责人在终端使用，立即移除概念的提议；git 若跟踪过这份提议，则打印把此事存入 git 的那一行。概念若仅为提议，[词汇页](page.md#尚在提议的概念那一行怎么写)便去掉它的那一行，与答 `no` 之后相同：由词条生成的内容随即重写，与认可之后相同。若没有提议在等候，则什么也不改，只说明概念的状况。

## 退出状态

| 状态 | 何时 |
|---|---|
| 0 | 无论负责人键入什么；没有什么等候负责人，亦然。 |
| 1 | 标准输入不是终端：什么也不展示，什么也不改。或者，某个概念无法呈给负责人，或在负责人阅读期间有了改动。 |
| 2 | 项目中没有这个名字或这个文件夹的概念，或不止一个，或者根本没有项目。 |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
