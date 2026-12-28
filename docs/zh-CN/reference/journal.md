# 纪事

纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>记录 four-loops 的每个部分做了什么，以及结果如何。负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>用 `four-loops journal` 来读，并标注事件是对是错，以便[弄清 four-loops 是否有用](../how-to/find-out-whether-it-helps.md)。

| 想知道 | 阅读 |
|---|---|
| 存在哪个文件里，由谁共享 | [它在哪里](#它在哪里) |
| 每行各个键的内容 | [一行](#一行)，以及[回答和标注的键](#回答和标注的键) |
| 记录哪些事件，何时记录 | [记录什么](#记录什么) |
| `four-loops journal` 打印什么，每项计数包括什么 | [负责人读到什么](#负责人读到什么) |
| 如何标注事件 | [标注](#标注)，凭[其编号](#事件的编号) |
| 文件如何写入，哪些内容会略过 | [每行如何写入](#每行如何写入)、[无法解读的行](#无法解读的行) |

## 它在哪里

纪事存为文件 `four-loops/journal.jsonl`，位于 git 仓库的公共文件夹里，即 `git rev-parse --git-common-dir` 所打印的那一个：普通的克隆里便是 `.git/four-loops/journal.jsonl`。所以它从不提交；一份克隆的各工作树共享同一份纪事，移除其中一个，纪事依然留存。子模块有自己的纪事。任何内容都不向外发送。

git 之外没有纪事，什么也不记录。

## 一行

每个事件占一行，是一个 JSON 对象：

```json
{"at":"2026-12-22T14:03:11Z","what":"remark given","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here."}
{"at":"2026-12-22T14:09:40Z","what":"remark asked","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order"}
{"at":"2026-12-22T14:10:02Z","what":"remark kept","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"The bank calls it so."}
{"at":"2026-12-22T15:20:00Z","what":"claim broken","root":"/home/me/groceries","name":"PaidOnce","concept":"Order","said":"An order is paid at noon, and again at one."}
{"at":"2026-12-22T15:24:30Z","what":"question asked","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"claim PaidOnce"}
{"at":"2026-12-23T08:02:19Z","what":"question answered","choice":"1","recommended":true,"claim":"PaidOnce","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"I would have ordered again by then."}
{"at":"2026-12-23T08:31:07Z","what":"entry accepted","root":"/home/me/groceries","concept":"Order"}
{"at":"2026-12-23T08:31:44Z","what":"claim holds","root":"/home/me/groceries","name":"PaidOnce","concept":"Order"}
{"at":"2026-12-23T18:00:05Z","what":"mark","event":1,"mark":"wrong","said":"The word is the bank's."}
```

各键依此次序出现，没有值的键略去：

| 键 | 内容 |
|---|---|
| `at` | 何时，以世界时计，精确到秒 |
| `what` | 发生了什么，为[下文](#记录什么)所列的值之一 |
| 某个 `what` 值独有的键 | 跟在 `what` 之后，见[下文](#回答和标注的键) |
| `session` | 编程智能体的会话，已知才有：即[钩子](hook.md)获知的那个会话；若是命令，则为变量 `CLAUDE_CODE_SESSION_ID` 所指的会话，该变量由 Claude Code 在其 shell 中设置 |
| `agent` | 若由子智能体所为，即该子智能体 |
| `root` | 项目在其工作树中的绝对路径 |
| `file` | 文件，从 `root` 算起，以 `/` 分隔 |
| `line` | 该文件中的行号，从 1 起 |
| `name` | 所涉的名字：代码中的名字、论断的名字或提问的名字 |
| `word` | 名字所含的词，或所询问的词 |
| `concept` | 概念，以其标题指称；[跨概念](claims.md#跨概念的论断)的论断则略去 |
| `said` | 提醒、原因、反例，或负责人的话 |

## 记录什么

`what` 的第一个词指工具的某个部分，纪事即按部分计数。

| `what` | 何时 |
|---|---|
| `remark given` | 智能体添加名字，因而得到[一条提醒](advice.md#关于名字的提醒)；`said` 是提醒的文字。提醒了结之前，若再次给予同一个智能体，例如名字删去后又写回，便另记一行，但仍是一条提醒：只[计](#负责人读到什么)一次。 |
| `remark asked` | 智能体一轮结束时，要求它改正名字，或说明名字为何保留。 |
| `remark mended` | 智能体一轮结束时，名字已不在文件里。 |
| `remark kept` | 智能体[说明了](advice.md#说明名字为何保留)名字为何保留；`said` 是原因。 |
| `remark unanswered` | 已经问过智能体，它再次结束一轮时，名字仍在，也没有说明原因。 |
| `word asked` | 有人[询问](advice.md#询问)词的含义；`word` 是该词或短语。[列出每一个名字](advice.md#不带词)，并没有询问哪个词，不予记录。 |
| `claim broken` | 此前未被推翻的[论断](claims.md)被推翻；`name` 是论断，`said` 是反例。 |
| `claim holds` | 曾被推翻的论断重新成立。 |
| `question asked` | 向负责人提出[一个提问](questions.md)，或以 `not yet` 收回回答；`name` 是其 id，`concept` 是其主题，`said` 是其来由。 |
| `question answered` | 负责人作了回答；`said` 是负责人的话。同一提问再次回答，另占一行。 |
| `question withdrawn` | 提问已移除。 |
| `entry accepted` | 负责人认可了某个概念的文字；`said` 是负责人的话。 |
| `entry declined` | 负责人婉拒了某个概念的文字；`said` 是负责人的话。 |
| `wall crossed` | 有导入穿过了此前未穿过的[墙](walls.md)；`name` 是所导入的内容，`concept` 是文件所在文件夹的概念，文件若在共享文件夹里，则是所导入的概念。 |
| `wall mended` | 某处穿墙已不在。 |
| `mark` | 负责人标注了某个事件；`said` 是负责人的话。 |

`remark mended`、`remark kept` 和 `remark unanswered` 都表示提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>了结。每了结一条，各记一行，即使好几条是同一个原因了结的。一条提醒的后续各行，都重复用来说明它的键，即 `agent`、`root`、`file`、`line`、`name`、`word` 和 `concept`；`session` 也沿用提醒的会话，唯有 `remark kept` 记的是说明原因者的会话。

论断<sup>[📚](../lexicon.md#论断 "claim")</sup>或导入有了变化，`four-loops check` 才记录，并非每次运行都记录：论断被推翻，三天未曾改正，其间检查<sup>[📚](../lexicon.md#检查 "check")</sup>运行了五十次，也只是一个事件。有无变化，以同一工作树里该论断的最后一行为准，或以该文件中该导入的最后一行为准。所以论断在两个工作树里被推翻，便是两个事件，[计数](#负责人读到什么)却只当作一次推翻。

纪事即使无法写入，该做的事也照常做下去，不作提示：钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>、`ask`、`check`、`question`、`accept` 和 `decline` 都是如此。

### 回答和标注的键

| `what` | 键 | 内容 |
|---|---|---|
| `question answered` | `choice` | `"1"`、`"2"` 或 `"neither"` |
| | `recommended` | 所选的是否即所推荐的结局；没有推荐则略去 |
| | `replaced` | 展示推荐之后才改选此项，则为 `true`，否则略去 |
| | `relayed` | 由智能体记下负责人在对话中所说的，则为 `true`，否则略去 |
| | `claim` | 提问若因论断被推翻而起，即该论断 |
| `mark` | `event` | 所标注事件的[编号](#事件的编号) |
| | `mark` | `"right"`（对）或 `"wrong"`（错） |

## 每行如何写入

每行都一次写完，整行追加，所以几个会话同时写入，也不会丢失什么。文件夹和文件若不存在，便予创建。换行符在行之前，不在行之后：磁盘已满之类的缘故若使某行截断，这一行便独自留在那里，下一个事件不会与它相连。所以文件以空行开头，末尾没有换行符。文件从不从头重写：事件既不更改，也不移除。

## 无法解读的行

无法解读的行会略过，但仍留在文件里：或是截断的行；或是另一版本的 four-loops 所写，`what` 的值为本版本所不识，例如 `remark dropped`：编辑若终未做成，早先某个版本便这样记下关于它的提醒，这条提醒如今便显示为未了结。`four-loops journal` 会说明这样的行有多少。不认识的键也会略过，所在的行照样计数。

## 事件的编号

事件的编号，即其所在行从文件开头数起的位次，从 1 起。空行不计位次，其他各行都计，标注和无法解读的行也在内。新行只添在末尾，所以编号永不改变。

## 标注

标注与别的行一样，也是一行，以编号指明所标的事件。同一事件以最后一次标注为准。所写的编号若不属于任何事件，例如属于另一条标注，标注便不作数。

`four-loops journal mark <number> <right|wrong> [<words>]` 标注事件，并把事件连同标注一起展示。这条命令只归负责人：须在终端上使用，智能体若要使用，[钩子](hook.md#拒绝哪些-shell-命令)便会拒绝。下列情形以 1 退出，原因写入标准错误：编号不属于任何事件；在 git 之外；纪事无法读取或写入。

## 负责人读到什么

`four-loops journal` 先打印计数，再打印最近的二十个事件，取自当前文件夹所在的 git 仓库。这个仓库不必是 four-loops 的项目。以上面那些行为例，打印如下：

```text
since 2026-12-22: 8 events
remarks: 1 given, 0 mended, 1 kept, 0 unanswered, 0 open; you marked 1: 0 right, 1 wrong
words: 0 asked
claims: 1 broken, 1 holding again; since they broke, 1 had the question answered, 1 the entry accepted
questions: 1 asked, 1 answered, 0 withdrawn, 0 open; 1 of 1 took the recommendation, 0 after seeing it
entries: 1 accepted, 0 declined
walls: 0 crossed, 0 mended
1  2026-12-22T14:03:11Z  remark given  TransactionManager (transaction, Order)  src/basket/checkout.py  wrong: The word is the bank's.
3  2026-12-22T14:10:02Z  remark kept  TransactionManager (transaction, Order)  src/basket/checkout.py
4  2026-12-22T15:20:00Z  claim broken  PaidOnce  -
5  2026-12-22T15:24:30Z  question asked  order-paid-once  -
6  2026-12-23T08:02:19Z  question answered  order-paid-once  -
7  2026-12-23T08:31:07Z  entry accepted  Order  -
8  2026-12-23T08:31:44Z  claim holds  PaidOnce  -
```

- **第一行**写明第一个事件的日期和事件的数目，标注不计在内。若有无法解读的行，末尾注明行数：`since 2026-12-22: 8 events; not read: 2 lines`（自 2026-12-22 起：8 个事件；无法解读：2 行）。若一个事件也没有，则为 `no event yet`（尚无事件），其后至多注明无法解读的行数，如 `no event yet; not read: 2 lines`。
- **每个部分一行**，从未有过动静的也在内。负责人若标注过该部分的事件，行末便注明标注了多少，对错各几。标注两次的事件只计一次。
- **最近的二十个事件**，最早的在先：依次为编号、`at`、`what`、名字（没有名字则写词，再没有则写概念<sup>[📚](../lexicon.md#概念 "concept")</sup>）、文件，以及标注连同负责人的话。提醒所涉的名字之后，圆括号里是名字所含的词，以及避开或拥有该词的概念。主题或文件若不存在，写作 `-`。`remark asked` 没有什么可供评判，所以略去，编号也随之跳过。说了什么，这里不显示，见文件中那一行的 `said`。

| 部分 | 计数说明什么 |
|---|---|
| `remarks` | 给出的提醒，以及每一条如何了结。*Open*（未了结）指尚未了结的：这一轮或还在继续，或已经中断，或工作树已不在。提醒可曾问过，文件里写着，计数和列表里都没有。 |
| `words` | 所询问的词。 |
| `claims` | 论断被推翻了多少次，重新成立了多少次。后一半说明：这些推翻当中，有多少次在事后回答了论断所引出的提问，又有多少次在事后认可了同一概念的词条。若没有论断被推翻，后一半略去。 |
| `questions` | 每个提问只计一次，以其 id 和最后一次变动为准：提出之后再无下文的，为 *open*（待答）。后一半说明：提问若有推荐，其回答当中有多少选了所推荐的，这些回答里又有多少是负责人看到推荐之后才改选的。若没有这样的回答，后一半略去。 |
| `entries` | 所认可的词条，以及所婉拒的提议。 |
| `walls` | 新出现的穿墙，以及已消失的穿墙。 |

论断的一次推翻，或同一文件中同一导入的穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，不论检查在多少个工作树里发现，都只计一次：从首次记下它的事件起，到检查在其中任一工作树里发现论断重新成立或穿墙已不在为止。所以，某个工作树里虽已修复，若有新的工作树在改动到达其分支之前便已创建，又发现了它，便再计一次。从未发现过这次推翻的工作树，在那里运行检查，什么也不记录，也不算了结。

有两种情形，计数分辨不出：

- **同一仓库的两个项目**，虽各有自己的 `four-loops.toml`，仍合在一起计数。论断、导入或提问，在两者中名字若都相同，便算作一个：概念 *Order*（订单）的 `PaidOnce` 先在一个项目里被推翻，后在另一个项目里被推翻，只算一次推翻。
- **推翻若留在已丢弃的工作树里**，便永远不会在那里修复。过了几个星期，同一个论断因别的原因再次被推翻，后一次便当作头一次，计数不会增加。如此下去，直到论断在某个曾经发现它被推翻的工作树里修复为止。穿墙也是如此。

在 git 之外，这条命令打印 `no journal: this folder is in no git repository`（没有纪事：此文件夹不在任何 git 仓库里），状态为 0。

<!-- translates b4e98725305a1505bd9ebfae727c480fe429b300 -->
