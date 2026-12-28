# 提问

该由负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>决定的事，以提问<sup>[📚](../lexicon.md#提问 "question")</sup>的形式送到其面前：一个小案例，两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>。负责人选定一种，之后才看到提问者推荐哪一种。其回答会保存下来。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-a-question-dark.svg">
  <img alt="question ask 发出一个提问。负责人作答，或由智能体记下负责人所说的，再由负责人确认，或另作回答。已认可的词条一旦含有其句子，回答便已落实；经智能体转答的，则要等负责人认可含有其句子的文本。已落实的提问，负责人可以重新回答。在这三种状态中，not yet 都使它重新待答。" src="../diagrams/states-of-a-question-light.svg">
</picture>

提问不论处于以上哪种状态，都可用 `question withdraw` 撤回；已有回答的，只有负责人可以撤回。

| 想知道 | 阅读 |
|---|---|
| 怎样提问 | [提问的内容](#提问的内容)，以及[就被推翻的论断提问](#被推翻的论断) |
| 提问的文件有什么内容 | [文件](#文件) |
| 负责人怎样阅读和回答 | [show](#show)、[answer](#answer)，以及[在 Claude 的对话框里](#在-claude-的对话框里) |
| 怎样撤回提问 | [withdraw](#withdraw) |
| `check` 对它说什么，还有什么事未了 | [回答之后的事](#回答之后的事) |
| 命令以什么状态退出 | [退出状态](#退出状态) |

## 提问的内容

`four-loops question ask <id>` 从标准输入读取提问，格式为 TOML：

```toml
about = "Order"
from = "checkout.py:41 and receipt.py:17 disagree"
case = """
The network fails at noon while Ada pays, so that her order shows as not paid. At one the bank, which was still at
work, says that it took the money. You choose what the list of orders says from then on."""

[[ending]]
happens = """
Not paid: what the bank says at one is refused. Whoever read it at half past twelve can rely on it, but the money
has to go back, and an order that was paid has to be paid again."""
says = "A payment that failed is never taken up again: what is said after is refused."

[[ending]]
happens = """
Paid: the last word counts. Nothing has to be paid again, but whoever read 'not paid' at half past twelve, and
placed a new order, now gets everything twice."""
says = "A payment that failed may still be said to have gone through."

[recommendation]
ending = 1
because = "Whoever read 'not paid' at half past twelve may already have placed a new order."
```

| 键 | | 内容 |
|---|---|---|
| `about` | 必填 | 主题，例如某个概念的名字 |
| `from` | 必填 | 提问从何而来 |
| `case` | 必填 | 案例，用人看得见或键入的东西来讲 |
| `[[ending]]` | 须有两个 | `happens`，即随后发生的事，其第一句就是负责人[在 Claude 的对话框里](#在-claude-的对话框里)点选的那一行；以及 `says`，即词条将会写入的句子，可以省略 |
| `[recommendation]` | 可以省略 | `ending`，即 1 或 2，以及 `because`；回答之前，没有哪条命令会显示它，但它在[文件](#文件)里是明文 |

其他任何键都会遭到拒绝，`asked` 和 `answer` 也在内：这两个键由 four-loops 来写。空无内容的文本同样会遭到拒绝：没有句子的结局，就不写 `says`。

**id** 是几个词，由提问者选定，例如 `order-paid-once`：开头是一个字母或数字，其后是字母、数字、`.`、`_` 和 `-`，全部属于 ASCII。已在使用的 id 会遭到拒绝。提问若提错了，又还没有人回答，便由提问者[撤回](#withdraw)，再用同一个 id 重新提出：[纪事](journal.md)便只计作一个提问。

命令会打印提问保存在哪里，以及负责人用来回答它的整条命令。

### 被推翻的论断

`four-loops question ask <id> --claim order.PaidOnce` 就一个[被推翻的论断](claims.md#被推翻的论断)提问：先写概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，[写法与 `accept` 相同](acceptance.md#accept)，再写论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的名字。这时标准输入可以为空，因为 four-loops 会填入以下内容：

| 键 | 内容 |
|---|---|
| `about` | 概念的标题 |
| `from` | `claim PaidOnce`，`check` 凭它得知这个论断已有提问 |
| `case` | 说明论断被推翻，附上它的句子，再附上反例，即 `check` 所打印的各行，每行自成一段 |
| `[[ending]]` | *This cannot happen: the sentence stands, and the claims lack what forbids it.*（这不可能发生：句子成立，是论断缺了禁止此事的内容。）和 *This can happen: the sentence says too much.*（这可能发生：句子说得过头了。） |

输入中若给出 `case` 和两个结局，给出的部分便取代上面相应的内容：讲成故事的案例，比原子容易评判。这时若写 `about` 和 `from`，会遭到拒绝。因一无所获而被推翻的 `run` 没有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>，预期有反例却没有找到的 `check` 也没有；上面那两个结局，对二者都无话可说，所以输入必须给出案例和两个结局。

[跨概念的论断](claims.md#跨概念的论断)，以上两种方式都不能用来提问：连接这些概念的代码若有错，两个结局便都不为真。请就含义存疑的那个概念提问。

成立的论断，或无从检验的论断，不能用来提问。一个文件若含有[表示时间的词](claims.md#两个时刻之间的动作)或[单独的回车符](claims.md#文件)，或其中的事实彼此矛盾，它的论断便一个也不检验：拒绝时会说明是其中哪一种情形。

## 文件

提问保存在 `.four-loops/questions/<id>.toml` 里：所问的内容，提问的日期（在 `asked` 中），以及给出之后的回答：

```toml
[answer]
on = 2026-12-23
choice = "1"
words = "I would have ordered again by then."
relayed = true
followed = 2026-12-24
```

| 键 | 内容 |
|---|---|
| `on` | 回答的日期 |
| `choice` | `"1"`、`"2"` 或 `"neither"` |
| `words` | 负责人自己的话，若有的话 |
| `relayed` | 若是智能体记下了负责人在对话中所说的，为 `true`，否则没有此键 |
| `followed` | 自哪一天起，这个回答再无后续的事（见[下文](#回答之后的事)） |

推荐从一开始就以明文写在那里，因此提交若含有这个文件，其差异便会把推荐显示出来。负责人先回答待答的提问，再读这样的提交。

## show

`four-loops question show <id>` 打印案例及其结局，各附上所说的句子，若有的话：`The entry would then say: "A payment that failed is never taken up again: what is said after is refused."`（词条<sup>[📚](../lexicon.md#词条 "entry")</sup>届时会说：“失败的付款绝不重新受理：此后所说的一律拒绝。”）提问得到回答之前，它不提推荐，连有没有推荐也不提；回答之后，便把回答和推荐也打印出来。提问仍在[等候负责人](#回答之后的事)时，末尾是负责人用来回答的整条命令。不带 id 时，它这样打印每一个等候负责人的提问：既有待答的，也有经智能体转答、而别处不会显示给负责人的。

## answer

`four-loops question answer <id>` 供负责人在终端上使用。它显示案例及其结局，并读取一行：先写选择，愿意的话再写几句话，例如 `1, I would have ordered again by then.`（1，到那时我早就重新下单了。）选择到哪里为止，规则与 [`accept`](acceptance.md#accept) 的 `yes` 相同：`1?` 不是回答。

| 这一行 | 结果 |
|---|---|
| `1`、`2` 或 `neither`，后面有没有话都可以 | 保存回答，然后显示推荐，若有的话。 |
| `not yet` | 让提问继续待答，或使它重新待答。 |
| 其他任何内容，空行也在内 | 什么也不改变。 |

显示推荐之后，它再读取一行。空行、输入结束、不是回答的一行，或不附话的同一选择，都保留回答和原来的话；另一个回答则取代它，连原来的话一并取代；`not yet` 使提问重新待答。

已有回答的提问，负责人可以再次回答，原来的回答显示在结局之下；这时也一样，不附话的同一选择保留原来的话。智能体转达的回答，负责人也是这样确认的：`relayed` 随即去掉。屏幕上是这样说的：

```text
The answer kept until now: 2, on 2026-12-23, as an agent wrote it down: "Two copies."

Answer `1`, `2` or `neither`, with words after it if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and anything else changes nothing.
```

**在对话中**。负责人若把回答告诉了智能体，智能体便用 `four-loops question answer <id> --choice <choice> --words "<their words>"` 记下，其中的选择是 `1`、`2`、`neither` 或 `not yet`。它不需要终端，并把回答标注为转达的。它打印智能体该告诉负责人的话，措辞与[对话框之后的通知](#在-claude-的对话框里)相同：先是回答，以其结局的标题表示，好让负责人看到它被当成了哪一个；然后是推荐，若有的话。选择若是 `not yet`，它只说提问待答。负责人亲自给出的回答，不论是在终端上还是在 Claude 的对话框里，它绝不取代。

终端上显示的内容经过转义，提示符出现之前键入的内容则丢弃，正如 [`accept`](acceptance.md#accept) 所说。

## 在 Claude 的对话框里

Claude Code 中的智能体，用 Claude 自己的选项对话框，即工具 `AskUserQuestion`，向负责人提问。它的调用只含一个提问，提问的文字就是 id，例如 `order-paid-once`，选项则任意写两个。[钩子](hook.md#智能体提出的提问)随后换上提问文件中的文字，智能体所写的一概不用：

| 部分 | 内容 |
|---|---|
| 标头 | `Question` |
| 提问 | 案例，每段占一行；提问若已有回答，再写原来的回答，以其结局的标题表示；然后是 `What then? If neither, type: neither, then what is.`（随后如何？若两者都不是，请键入 neither，再写明该是什么。） |
| 第一个选项 | `Not now`（暂且不答），其下的文字是 `Nothing changes.`（什么也不改变。） |
| 第二和第三个选项 | 各是一个结局中发生的事，按其次序：第一句是标题，其余的若有，便是标题下的文字。两者的第一句若相同，则各以全文为标题 |

那里没有任何内容说明有推荐，也不说明提问关于什么、从何而来、词条会写入哪个句子：这些由 [`show`](#show) 打印，而负责人[认可](acceptance.md#accept)含有该句子的文本时，会读到它。凡是终端会当作指令执行或无法显示的，都经过转义，正如 [`accept`](acceptance.md#accept) 所说。Claude Code 另加一行，供负责人随意键入。对子智能体，或在无人可问的会话里，它不提供这样的对话框；两个结局发生的事若相同，它也拒绝显示。

| 答复 | 结果 |
|---|---|
| 某个结局的标题 | 把这个结局保存为回答。 |
| `neither`，后面有没有话都可以 | 保存 `neither`，连同这些话。 |
| `Not now`，或没有答复 | 什么也不改变：原来的回答若有，照旧保留。什么也不说。 |
| 其他任何内容，`1`、`2` 和 `not yet` 也在内 | 什么也不改变。智能体会得知此事：负责人若已用自己的话定夺，便告诉智能体怎样把它们记为[转达](#answer)的回答，并给出 `1` 是哪个结局的标题、`2` 是哪个，二者原在第二行和第三行；负责人此前若已亲自回答过，则告诉智能体重新提出。 |

回答的保存，与在终端上相同：它是负责人自己的，不是转达的，因此能确认或取代智能体转达的回答；不附话的同一选择，保留原来的话；文件若在其间改动过，便不会覆写。对话框中的提问，若与文件给出的不再逐字相同，便什么也不保存，什么也不说。句子若在其间改动过，因为对话框并不显示它，所以不妨碍回答：负责人认可<sup>[📚](../lexicon.md#认可 "accept")</sup>时会读到它。调用只含一个提问，因此它唯一的答复就是回答，不论 Claude Code 把它归在什么文字之下；对话框若显示了别的任何内容，例如结局旁边的预览，便不是 four-loops 的对话框。

回答一经保存，便有一则通知告诉负责人保存的是哪一个，然后才说推荐的是什么，若有推荐的话：

```text
four-loops: Your answer is kept: Not paid: what the bank says at one is refused.
The recommendation was: Not paid: what the bank says at one is refused.
Its reason: Whoever read 'not paid' at half past twelve may already have placed a new order.
To change your answer, say so.
```

智能体也得到同样的内容，好在它最后一条消息里告诉负责人；此外还得到[回答之后的事](#回答之后的事)。要更改回答，便把提问再次放进对话框。

回答确实出自负责人，这一点靠的是 Claude Code：它交出的，是它的用户所选的内容。程序若代替负责人答复 Claude 的对话框，也会答复这一个，正如脚本能在终端上键入一样。

## withdraw

`four-loops question withdraw <id>` 撤回一个不再要紧，或者要重新提出的提问。已有回答的，或文件无法解读的，只有负责人可以撤回，而且要在终端上。

## 回答之后的事

回答本身不改动任何词条。`answer` 在结束时说明随后该做什么：

- 所选的结局说出了一个句子：由智能体把它写进词条的[提议](acceptance.md)，连同陈述它的论断，供负责人认可。
- 它没有说出句子：要改动的是代码，词条都不改。提问若因被推翻的论断而起，则由智能体在提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>中改正论断，或改正论断所陈述的句子。
- `neither`：随后该做什么，由负责人的话来说明。

在此之前，凡是还有事未了的提问，[`four-loops check`](commands.md#check) 各给出一行，而检查<sup>[📚](../lexicon.md#检查 "check")</sup>照样通过：

| 这一行 | 何时 |
|---|---|
| `awaiting the owner: question: order-paid-once, about Order, is open` | 还没有回答 |
| `awaiting the owner: question: order-paid-once was answered through an agent` | 回答是转达的，别处又不会显示给负责人：它没有说出句子，或者其句子早已在认可过的词条里 |
| `note: question: order-paid-once was answered, and no entry holds yet "..."` | 所选的句子不在任何词条里；有提议在等候的，以提议的文本为准 |

负责人认可了含有该句子的文本之后，回答便标注为 `followed`，此后不再提起它，即使负责人后来又认可了不含该句子的文本。负责人亲自给出的回答，若认可过的词条早已含有其句子，则立即标注。

无法解读的文件是错误。文件名不成其为 id 的，也是错误，例如文件夹同步程序留下的副本；这时，那一行会给出负责人用来撤回它的命令。

## 退出状态

| 状态 | 何时 |
|---|---|
| 0 | 完成；在终端上使用 `answer` 时，不论负责人键入什么。 |
| 1 | 拒绝：所问的不成其为提问，id 已在使用，论断成立或没有判定，`answer` 既没有终端也没有 `--choice`，智能体要取代负责人的回答，没有终端却要撤回已有回答的提问，文件无法解读或在其间改动过。 |
| 2 | 项目里没有这个名字的提问、概念或论断，或有好几个概念同用这个名字，id 或选择无法解读，或者没有项目。 |

<!-- translates e28f82e8263a9ce0e6335170dd1e397983acb1cb -->
