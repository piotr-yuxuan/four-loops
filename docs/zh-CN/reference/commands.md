# 命令

`four-loops <command> [options]`。命令作用于当前文件夹所属的项目（[项目在哪里](settings.md#项目在哪里)）；`init` 则把当前文件夹变成项目。`four-loops --help` 列出各条命令，`four-loops <command> --help` 给出一条命令的选项，`four-loops --version` 给出版本。

| 命令 | 作用 | 详见 |
|---|---|---|
| `init <rust\|python\|clojure>` | 给当前文件夹 four-loops 所需的一切，不论它是新项目，还是已有代码的项目。 | [模板](template.md) |
| `check [--fresh]` | 说明项目的概念有什么不对，以及什么在等候负责人。带 `--fresh` 时，连缓存已知的内容也重新询问 Alloy。 | [下文](#check) |
| `ask [<word or phrase>]` | 说明一个词在此处的含义，以及代码中哪些名字含有它；不带词时，列出每一个名字。 | [命名建议](advice.md#询问) |
| `keep <name> '<why>'` | 说明一个得到过提醒的名字为何保留。 | [命名建议](advice.md#说明名字为何保留) |
| `page` | 重写由词条生成的内容：词汇页、每个概念文件夹的文件、墙的配置。 | [下文](#page) |
| `accept [<concept>]` | 向负责人展示等候中的内容，或只展示一个概念，并接收 `yes` 或 `no`。 | [认可](acceptance.md#accept) |
| `decline <concept>` | 供负责人移除一个概念的提议。 | [认可](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | 向负责人提出一个提问，从标准输入读取，或关于一条被推翻的论断。 | [提问](questions.md#提问的内容) |
| `question show [<id>]` | 展示一个提问，或等候负责人的每一则，回答之前不显示其推荐。 | [提问](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | 接收负责人的回答；带 `--choice` 时，则记录负责人在对话中所说的。 | [提问](questions.md#answer) |
| `question withdraw <id>` | 移除一则不再要紧的提问。 | [提问](questions.md#withdraw) |
| `journal` | 向负责人展示 four-loops 的每个部分做了什么，结果如何。 | [纪事](journal.md#负责人读到什么) |
| `journal mark <number> <right\|wrong> [<words>]` | 供负责人把一个事件标注为对或错。 | [纪事](journal.md#标注) |
| `hook claude` | 回答 Claude Code 的钩子，从标准输入读取一个 JSON 事件。 | [钩子](hook.md) |

其中四条只归负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>，需要终端，没有终端便拒绝：`accept`、`decline`、`journal mark`，以及不带 `--choice` 的 `question answer`。`question withdraw` 所针对的提问若已有回答，或其文件无法解读，也是如此。

## 各命令写入的文件

路径从项目的根算起。不在此列的命令，不在项目里写入任何东西。

| 命令 | 写入 | 移除 |
|---|---|---|
| `init` | [模板的文件](template.md#文件)，从不顶替已有的文件 | |
| `page` | `AGENTS.md` 或[设置所指名的文件](page.md#在另一个文件里)、每个概念文件夹的 `CLAUDE.md`、`.four-loops/walls/` | |
| `accept` | 由提议而来的 `CONCEPT.md` 和 `CONCEPT.als`、`.four-loops/accepted/`、回答得到落实的日期，以及 `page` 所写入的一切 | 已认可或已婉拒的提议；已不在的概念的记录、因提议而改名的概念的旧记录，以及记录的副本 |
| `decline` | 对于仅为提议的概念，`page` 所写入的一切 | 该概念的提议 |
| `question ask`、`question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | 该文件 |
| `hook claude` | 负责人在 [Claude 的对话框](questions.md#在-claude-的对话框里) `AskUserQuestion` 里回答时，也是该文件 | |

`ask`、`keep`、`check`、`accept`、`decline`、`journal mark`、`hook`，以及 `question` 除 `show` 之外的各命令，还把[所发生的事](journal.md#记录什么)添入纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>；纪事位于 git 自己的文件夹里，不在项目的文件树里。

`check`、`accept` 和 `question ask --claim` 可能会询问 Alloy，其判定保存在项目之外，在[用户的缓存](environment.md)里。

## 退出状态

| 状态 | 含义 |
|---|---|
| 0 | 通过，或已完成，有什么在等候负责人时也是如此。 |
| 1 | 检查发现了错误，或命令拒绝了所要求的事。 |
| 2 | 命令无法运行：没有 `four-loops.toml`，设置无法解读，所给的名字查无此物，或参数无法解读。原因写入标准错误，标准输出上什么也没有，除非 `accept`、`decline` 或 `question answer` 在出错之前已向负责人展示了内容。 |
| 3 | 未决：`check` 没有发现错误，但有些论断[没有判定](claims.md#没有判定)。 |

错误优先：既有错误，又有论断<sup>[📚](../lexicon.md#论断 "claim")</sup>没有判定时，状态为 1。唯独 `hook` 从不以 2 退出（[回答](hook.md#回答)）。

读取输出的一方可以不等读完便停下，如 `four-loops ask | head -2`：余下的悄然丢弃，命令照样做完其余的工作，状态也不变。其他任何写入错误，例如磁盘已满，都会使它停止。

## check

`four-loops check` 读取每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[词条](entry.md)，找出同名的概念，把每个概念与负责人对它所[认可](acceptance.md)的内容相比较，把[词汇页](page.md)及其旁边的文件与词条<sup>[📚](../lexicon.md#词条 "entry")</sup>相比较，找出穿过[墙](walls.md)的导入和[将会](walls.md#将会穿墙的导入)穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的导入，检验每个有论断的概念的[论断](claims.md)以及[跨概念](claims.md#跨概念的论断)的论断，并查找尚有未了之事的[提问](questions.md)。它不在文件树里写入任何东西；在 git 自己的文件夹里，每有一条论断或一处导入自上次以来有了变化，[纪事](journal.md#记录什么)便添一行。有提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>在等候时，词条和论断按提议读取，词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>和墙则按没有这份提议的现状读取。

```mermaid
flowchart LR
  subgraph order["依此次序查找，并依此次序告知"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"有错误"| failed["failed（失败）：状态 1"]
  order -->|"没有错误，但有论断<br/>没有判定"| undecided["undecided（未决）：状态 3"]
  order -->|"两者皆无，不论<br/>什么在等候负责人"| passed["passed（通过）：状态 0"]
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

它依此次序打印：

1. 每项发现一行，`<level>: <area>: <message>`。级别为 `error`（错误），它使检查<sup>[📚](../lexicon.md#检查 "check")</sup>失败；或为 `awaiting the owner`（等候负责人），或为 `note`（附注），后两者都不会使检查失败。方面为 `entry`（词条）、`acceptance`（认可<sup>[📚](../lexicon.md#认可 "accept")</sup>）、`page`（词汇页）、`wall`（墙）、`claim`（论断）或 `question`（提问）。关于文件的消息，以从项目的根算起的路径指名文件，有行号时附上行号。[论断被推翻](claims.md#被推翻的论断)时，其案例跟在该行之后，各行以两个空格开头。可能隐藏文字的字符会[转义显示](acceptance.md#accept)。
2. 关于全部论断的一行：通过了多少项[检验](claims.md#各项检验)，以及 Alloy 为此用了多少毫秒，[早先的检验](claims.md#缓存)所用的也计算在内。Alloy 没有什么要重新检验时，不给出时间。带 `--fresh` 时，后面还有求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>和 Alloy 的版本，因为这时间取决于它们：`minisat with optimised natives, Alloy 6.2.0.202501090817`（minisat，用优化过的原生库）。没有论断时为 `claims: none`；Alloy 全无判定时为 `claims: not checked: whether the sentences of each text hold together is not known`（未检验：每段文字的句子能否同时成立，不得而知）。
3. 关于墙的一行，即所读内容的[计数](walls.md#计数)；在[没有墙](settings.md#只有词语没有墙)的项目里则为 `walls: none, since four-loops.toml names no folder for them`（没有墙，因为 four-loops.toml 没有为它们指名文件夹）。
4. 最后一行：`passed`（通过）；`failed:`（失败）加错误数；或 `undecided:`（未决）加有某条论断没有判定的概念数，其中 `TIES.als` 另算一个概念。没有什么等候负责人时，通过的检查会说明：`passed; nothing awaits the owner`（通过；没有什么等候负责人）。若有，则接着说明有多少，然后是处理它们的命令，按应当运行的次序：有概念在等候时是 `accept`，有提问在等候时是带第一个提问的 `question answer`。第一条命令是完整的，从任何文件夹都能运行。`accept` 在先，除非某个等候中的概念有关于它的待答的提问：这时第一则这样的提问排在它前面，因为回答可能改变要认可的文字。提问的主题若[像 `accept` 那样](acceptance.md#accept)指名一个概念，便是关于该概念的提问。被推翻的论断不计，计的是它的提问。

有概念在等候，又有关于它的待答的提问时，最后一行是：

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` 写入[词汇页](page.md)、每个概念文件夹的 `CLAUDE.md` 和[墙的配置](walls.md#没有-four-loops-的服务器上的墙)，为它所改动的每个文件打印一行，然后说明该拿它们怎么办。在[没有墙](settings.md#只有词语没有墙)的项目里，它只写词汇页。

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

所写的文件若全在 git 忽略之列，它便不提提交。与词条相符的文件不动；全都相符时，它会说明。`four-loops accept` 在每次认可之后做同样的事，负责人对仅为提议的概念说“不”之后，也是如此。

下列情形，它什么也不写，说明原因，并以 1 退出：某个 `CONCEPT.md` 无法解读；词汇页的标记<sup>[📚](../lexicon.md#标记 "marker")</sup>[不是恰好一对](page.md#词汇页的位置)；或它要写的某个文件是链接，或位于一个本身是链接的文件夹里，因为链接所指之物可能还供其他项目使用。`AGENTS.md` 若指向项目的另一个文件，[不在此列](page.md#词汇页的位置)。

<!-- translates d4f6b49906b107296c2e3b5dc90112af7a805bf1 -->
