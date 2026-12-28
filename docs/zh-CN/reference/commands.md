# 命令

`four-loops <command> [options]`。命令作用于当前文件夹所属的项目（[项目在哪里](settings.md#项目在哪里)）；`init` 则把当前文件夹变成项目。`four-loops --help` 列出各条命令，`four-loops <command> --help` 列出某条命令的选项，`four-loops --version` 显示版本。

| 命令 | 作用 | 详见 |
|---|---|---|
| `init <rust\|python\|clojure>` | 为当前文件夹备齐 four-loops 所需的一切，新项目、已有代码的项目都行。 | [模板](template.md) |
| `check [--fresh]` | 说明项目的概念哪里不对，又有什么在等候负责人。加上 `--fresh`，缓存已知的也重新询问 Alloy。 | [下文](#check) |
| `ask [<word or phrase>]` | 说明某个词在这里是什么意思，代码中又有哪些名字含有这个词；不写词，则列出所有名字。 | [命名建议](advice.md#询问) |
| `keep <name> '<why>'` | 名字得到过提醒而仍要保留，说明原因。 | [命名建议](advice.md#说明名字为何保留) |
| `page` | 重写由词条生成的内容：词汇页、每个概念文件夹的文件、墙的配置。 | [下文](#page) |
| `accept [<concept>]` | 向负责人展示等候中的内容，或只展示一个概念，并接收 `yes` 或 `no`。 | [认可](acceptance.md#accept) |
| `decline <concept>` | 供负责人移除某个概念的提议。 | [认可](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | 向负责人发起提问，内容从标准输入读取，或者就某条被推翻的论断而问。 | [提问](questions.md#提问的内容) |
| `question show [<id>]` | 展示某个提问，或所有等候负责人的提问；负责人回答之前，不显示推荐。 | [提问](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | 接收负责人的回答；加上 `--choice`，则记录负责人在对话中所说的。 | [提问](questions.md#answer) |
| `question withdraw <id>` | 移除不再要紧的提问。 | [提问](questions.md#withdraw) |
| `journal` | 向负责人展示 four-loops 的每个部分做了什么，结果如何。 | [纪事](journal.md#负责人读到什么) |
| `journal mark <number> <right\|wrong> [<words>]` | 供负责人把某个事件标注为对或错。 | [纪事](journal.md#标注) |
| `hook claude` | 回答 Claude Code 的钩子，从标准输入读取一个 JSON 事件。 | [钩子](hook.md) |

其中四条只归负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>，须在终端上运行，没有终端便拒绝：`accept`、`decline`、`journal mark`，以及不带 `--choice` 的 `question answer`。提问若已有回答，或提问的文件无法解读，`question withdraw` 也是如此。

## 各命令写入的文件

路径从项目的根算起。表中没有的命令，在项目里什么也不写。

| 命令 | 写入 | 移除 |
|---|---|---|
| `init` | [模板的文件](template.md#文件)，从不顶替已有的文件 | |
| `page` | `AGENTS.md` 或[设置所指定的文件](page.md#在另一个文件里)、每个概念文件夹的 `CLAUDE.md`、`.four-loops/walls/` | |
| `accept` | 照提议写成的 `CONCEPT.md` 和 `CONCEPT.als`、`.four-loops/accepted/`、回答落实的日期，以及 `page` 所写的一切 | 已认可或已婉拒的提议；概念已不在的，移除其记录；概念因提议而改名的，移除其旧记录；记录若有副本，也移除 |
| `decline` | 概念若尚在提议，则写入 `page` 所写的一切 | 该概念的提议 |
| `question ask`、`question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | 该文件 |
| `hook claude` | 负责人若在 [Claude 的对话框](questions.md#在-claude-的对话框里) `AskUserQuestion` 里回答，也写该文件 | |

`ask`、`keep`、`check`、`accept`、`decline`、`journal mark`、`hook`，以及 `question` 除 `show` 之外的各命令，还把[所发生的事](journal.md#记录什么)记入纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>；纪事放在 git 自己的文件夹里，不在项目的文件树里。

`check`、`accept` 和 `question ask --claim` 可能会询问 Alloy；所得的判定不放在项目里，而是保存在[用户的缓存](environment.md)里。

## 退出状态

| 状态 | 含义 |
|---|---|
| 0 | 通过，或已完成；即使有什么在等候负责人，也是如此。 |
| 1 | 检查发现了错误，或命令拒绝照办。 |
| 2 | 命令无法运行：没有 `four-loops.toml`，设置无法解读，所给的名字查无此物，或参数无法解读。原因写到标准错误；标准输出上什么也没有，只有 `accept`、`decline` 或 `question answer` 出错之前已向负责人展示的内容除外。 |
| 3 | 未决：`check` 没有发现错误，但有些论断[没有判定](claims.md#没有判定)。 |

错误优先：既有错误，又有论断<sup>[📚](../lexicon.md#论断 "claim")</sup>没有判定的，状态为 1。唯独 `hook` 的退出状态从不为 2（[回答](hook.md#回答)）。

读取输出的一方可以不等读完便停下，如 `four-loops ask | head -2`：余下的悄然丢弃，命令照样做完其余的工作，状态也不变。写入时若出别的错，例如磁盘已满，命令便就此停止。

## check

`four-loops check` 读取每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[词条](entry.md)，找出同名的概念；拿每个概念与负责人所[认可](acceptance.md)的相比较，拿[词汇页](page.md)及其旁边的文件与词条<sup>[📚](../lexicon.md#词条 "entry")</sup>相比较；找出穿过[墙](walls.md)的导入，以及[将会](walls.md#将会穿墙的导入)穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的导入；概念若有[论断](claims.md)，便加以检验，[跨概念](claims.md#跨概念的论断)的论断也一并检验；最后查找尚有未了之事的[提问](questions.md)。文件树里什么也不写；论断或导入自上次以来若有变化，每一处变化，便在 git 自己的文件夹里为[纪事](journal.md#记录什么)添一行。若有提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>在等候，词条和论断按提议读取，词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>和墙则按现状读取，不计提议。

```mermaid
flowchart LR
  subgraph order["依此次序查找，也依此次序告知"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"有错误"| failed["failed（失败）：状态 1"]
  order -->|"没有错误，但有论断<br/>没有判定"| undecided["undecided（未决）：状态 3"]
  order -->|"两者皆无，不论<br/>有无等候负责人的"| passed["passed（通过）：状态 0"]
```

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
awaiting the owner: acceptance: Delivery was never accepted
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
error: claim: src/pantry/CONCEPT.als:7: not vacuous: put: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run put expect 0` says so
claims: 16 of 17 checks passed in 469 ms
walls: 7 files and 5 imports read, 1 file in no concept's folder: src/main.rs
failed: 3 errors; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

打印的内容，次序如下：

1. 每项发现一行，写作 `<level>: <area>: <message>`。级别有三：`error`（错误），检查<sup>[📚](../lexicon.md#检查 "check")</sup>便告失败；`awaiting the owner`（等候负责人）和 `note`（附注），检查都不因此失败。方面有六：`entry`（词条）、`acceptance`（认可<sup>[📚](../lexicon.md#认可 "accept")</sup>）、`page`（词汇页）、`wall`（墙）、`claim`（论断）和 `question`（提问）。消息若关乎某个文件，便写出从项目的根算起的路径，有行号的附上行号。[论断被推翻](claims.md#被推翻的论断)的，案例跟在该行之后，各行以两个空格开头。字符若可能隐藏文本，便[转义显示](acceptance.md#accept)。
2. 全部论断合为一行：通过了多少项[检验](claims.md#各项检验)，Alloy 为此用了多少毫秒，[早先的检验](claims.md#缓存)所用的也计算在内。Alloy 若没有什么要重新检验，便不写时间。加上 `--fresh`，后面还写出求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>和 Alloy 的版本，用时多少正取决于此：`minisat with optimised natives, Alloy 6.2.0.202501090817`（minisat，用优化过的原生库）。没有论断的，写作 `claims: none`；Alloy 一个判定也没有给出的，写作 `claims: not checked: whether the sentences of each text hold together is not known`（未检验：每份文本的句子能否同时成立，不得而知）。
3. 墙也占一行，即所读内容的[计数](walls.md#计数)；项目若[没有墙](settings.md#只有词语没有墙)，则写作 `walls: none, since four-loops.toml names no folder for them`（没有墙，因为 four-loops.toml 没有为墙指定文件夹）。
4. 最后一行：`passed`（通过）；`failed:`（失败），后面是错误的个数；或 `undecided:`（未决），后面是概念的个数，凡有论断没有判定的概念都计入，`TIES.als` 另算一个。检查通过而没有什么等候负责人的，会写明：`passed; nothing awaits the owner`（通过；没有什么等候负责人）。若有，则接着写出有多少，再写出处理的命令，依应当运行的先后排列：有概念在等候，便有 `accept`；有提问在等候，便有 `question answer`，带上第一个提问。第一条命令写得完整，在任何文件夹里都能运行。`accept` 在先；但等候的概念若有相关的提问待答，回答可能改变要认可的文本，所以这类提问中的第一个，要排在 `accept` 之前。提问的主题若[像 `accept` 那样](acceptance.md#accept)写出某个概念，便与那个概念相关。被推翻的论断不计入，计入的是由此而来的提问。

既有概念在等候，又有相关的提问待答，最后一行便是：

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` 写入[词汇页](page.md)、每个概念文件夹的 `CLAUDE.md` 和[墙的配置](walls.md#没有-four-loops-的服务器上的墙)，每改动一个文件，便打印一行，然后说明这些文件该如何处置。项目若[没有墙](settings.md#只有词语没有墙)，则只写词汇页。

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

所写的文件若全在 git 忽略之列，便不提“提交”二字。与词条相符的文件不动；全都相符的，会说明一声。`four-loops accept` 每次认可之后，也做同样的事；概念若尚在提议，负责人答“不”之后亦然。

遇有下列情形，什么也不写，只说明原因，并以状态 1 退出：某个 `CONCEPT.md` 无法解读；词汇页的标记<sup>[📚](../lexicon.md#标记 "marker")</sup>[不是恰好一对](page.md#词汇页的位置)；要写的某个文件是链接，或所在的文件夹是链接，而链接所指的内容，别的项目可能也在用。`AGENTS.md` 若是链接，指向项目的另一个文件，则[不在此列](page.md#词汇页的位置)。

<!-- translates d4f6b49906b107296c2e3b5dc90112af7a805bf1 -->
