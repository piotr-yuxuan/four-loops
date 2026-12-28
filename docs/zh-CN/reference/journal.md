# 纪事

纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>记录 four-loops 的每个部分做了什么，以及结果如何。负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>用 `four-loops journal` 读它，并把事件标注为对或错，以便[弄清 four-loops 是否有用](../how-to/find-out-whether-it-helps.md)。

| 想知道 | 阅读 |
|---|---|
| 它是哪个文件，由谁共享 | [它在哪里](#它在哪里) |
| 一行的各个键含有什么 | [一行](#一行)，以及[回答和标注的键](#回答和标注的键) |
| 记录哪些事件，何时记录 | [记录什么](#记录什么) |
| `four-loops journal` 打印什么，每个计数含有什么 | [负责人读到什么](#负责人读到什么) |
| 如何标注一个事件 | [标注](#标注)，凭[其编号](#事件的编号) |
| 文件如何写入，其中什么会略过 | [一行如何写入](#一行如何写入)、[无法解读的行](#无法解读的行) |

## 它在哪里

纪事是文件 `four-loops/journal.jsonl`，位于 git 仓库的公共文件夹里，即 `git rev-parse --git-common-dir` 所打印的那一个：在普通的克隆里是 `.git/four-loops/journal.jsonl`。因此它从不提交；一份克隆的各工作树共享它，其中一个移除之后，它依然留存。子模块有自己的纪事。什么也不会发送到任何地方。

在 git 之外没有纪事，什么也不记录。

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
| 只属于某一个 `what` 值的键 | 它们跟在其后，见[下文](#回答和标注的键) |
| `session` | 编程智能体的会话，已知时才有：即告知[钩子](hook.md)的那个会话；若是命令，则为变量 `CLAUDE_CODE_SESSION_ID` 所指的会话，Claude Code 在其 shell 中设置该变量 |
| `agent` | 子智能体，由子智能体所为时才有 |
| `root` | 项目在其工作树中的绝对路径 |
| `file` | 文件，从 `root` 算起，以 `/` 分隔 |
| `line` | 该文件中的行号，从 1 起 |
| `name` | 所涉的名字：代码中的名字、论断的名字或提问的名字 |
| `word` | 名字所含有的词，或所询问的词 |
| `concept` | 概念，以其标题指称；[跨概念](claims.md#跨概念的论断)的论断则略去 |
| `said` | 提醒、原因、反例，或负责人的话 |

## 记录什么

`what` 的第一个词，是工具的一个部分，纪事按它计数。

| `what` | 何时 |
|---|---|
| `remark given` | 智能体就其所添加的名字得到[一条提醒](advice.md#关于名字的提醒)；`said` 是该提醒。同一条提醒若在了结之前再次给予同一个智能体，例如名字取走后又写回，便另留一行，但仍是一条提醒：只[计](#负责人读到什么)一次。 |
| `remark asked` | 智能体的一轮结束时，要求它改正名字，或说明名字为何保留。 |
| `remark mended` | 智能体的一轮结束时，名字已不在其文件里。 |
| `remark kept` | 智能体[说明了](advice.md#说明名字为何保留)名字为何保留；`said` 是原因。 |
| `remark unanswered` | 已经问过智能体，而它再次结束一轮时，名字还在，也没有原因。 |
| `word asked` | 有人[询问](advice.md#询问)一个词的含义；`word` 是该词或短语。[列出每一个名字](advice.md#不带词)并不询问任何词，不予记录。 |
| `claim broken` | 一条此前未被推翻的[论断](claims.md)被推翻；`name` 是该论断，`said` 是反例。 |
| `claim holds` | 一条曾被推翻的论断重新成立。 |
| `question asked` | 向负责人提出[一个提问](questions.md)，或以 `not yet` 收回一则回答；`name` 是其 id，`concept` 是其主题，`said` 是其来由。 |
| `question answered` | 负责人作了回答；`said` 是负责人的话。对同一个提问的另一则回答，另占一行。 |
| `question withdrawn` | 提问已移除。 |
| `entry accepted` | 负责人认可了一个概念的文字；`said` 是负责人的话。 |
| `entry declined` | 负责人婉拒了它；`said` 是负责人的话。 |
| `wall crossed` | 一处导入穿过了一堵此前未穿过的[墙](walls.md)；`name` 是所导入的东西，`concept` 是该文件所在文件夹的概念，若是共享文件夹里的文件，则是所导入的概念。 |
| `wall mended` | 一处穿墙已不在。 |
| `mark` | 负责人标注了一个事件；`said` 是负责人的话。 |

`remark mended`、`remark kept` 和 `remark unanswered` 了结一条提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>。每条了结的提醒各有自己的一行，哪怕一个原因了结了好几条。凡是接续一条提醒的行，都重复说明该提醒的键，即 `agent`、`root`、`file`、`line`、`name`、`word` 和 `concept`；其 `session` 是该提醒的会话，唯有 `remark kept` 不同，它给出的是说明原因的那一方的会话。

`four-loops check` 在论断<sup>[📚](../lexicon.md#论断 "claim")</sup>或导入有变化时记录，而不是每次运行都记录：一条论断连续三天处于被推翻的状态，其间检查<sup>[📚](../lexicon.md#检查 "check")</sup>运行了五十次，也只是一个事件。什么有了变化，根据同一工作树里关于该论断的最后一行来判断，或关于该文件中该导入的最后一行。因此，一条论断在两个工作树里被推翻，是两个事件，而[计数](#负责人读到什么)只当作一次推翻。

纪事无法写入时，做了应记之事的一方照常继续，一声不响：钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>、`ask`、`check`、`question`、`accept` 和 `decline` 都是如此。

### 回答和标注的键

| `what` | 键 | 内容 |
|---|---|---|
| `question answered` | `choice` | `"1"`、`"2"` 或 `"neither"` |
| | `recommended` | 所选的是否为所推荐的结局；没有推荐时略去 |
| | `replaced` | 展示推荐之后，若以此选择取代了另一选择，则为 `true`，否则略去 |
| | `relayed` | 若由智能体记录负责人在对话中所说的，则为 `true`，否则略去 |
| | `claim` | 因被推翻而引出该提问的论断，若有的话 |
| `mark` | `event` | 所标注事件的[编号](#事件的编号) |
| | `mark` | `"right"`（对）或 `"wrong"`（错） |

## 一行如何写入

一行以一次写入整行追加，因此几个会话可以同时写入，而不丢失任何东西。文件夹和文件若不存在，便予以创建。换行符在行之前，而不在行之后：一行若被截断，例如因为磁盘已满，便独自留在那里，下一个事件不会与它连在一起。因此文件以一个空行开头，且不以换行符结尾。文件从不从头重写：没有事件会更改或移除。

## 无法解读的行

无法解读的行会略过，并留在文件里：或是被截断的行；或是另一版本的 four-loops 所写的行，其 `what` 的值为本版本所不识，例如 `remark dropped`，早先的一个版本这样记录关于一次从未完成的编辑的提醒：该提醒于是显示为未了结。`four-loops journal` 会说明有多少这样的行。不认识的键也会略过，而它所在的行照样计数。

## 事件的编号

事件的编号，是它那一行从文件开头数起的位次，从 1 起。空行没有位次；其他每一行都有，标注和无法解读的行也在内。行只在末尾添加，因此编号永不改变。

## 标注

标注与别的行一样，也是一行，以编号指名它的事件。一个事件以最后一次标注为准。标注所指的编号若不属于任何事件，例如属于另一条标注，则不作数。

`four-loops journal mark <number> <right|wrong> [<words>]` 标注一个事件，并把它连同标注一起展示。它只归负责人：它需要终端，而且[钩子](hook.md#shell-命令遭到的拒绝)拒绝智能体使用它。下列情形以 1 退出，原因写入标准错误：编号不属于任何事件；在 git 之外；以及纪事无法读取或写入。

## 负责人读到什么

`four-loops journal` 先打印计数，再打印最近的二十个事件，取自当前文件夹所在的 git 仓库。该仓库不必是 four-loops 的项目。就上面那些行，它打印：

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

- **第一行**给出第一个事件的日期和事件的数目，标注不计在内。若有些行无法解读，便以其数目结尾：`since 2026-12-22: 8 events; not read: 2 lines`（自 2026-12-22 起：8 个事件；无法解读：2 行）。没有任何事件时，它是 `no event yet`（尚无事件），其后除无法解读的行之外什么也没有，如 `no event yet; not read: 2 lines`。
- **每个部分一行**，从未有过动静的也在内。负责人若标注过该部分的事件，该行便以标注了多少、如何标注来结尾。标注两次的事件只计一次。
- **最近的二十个事件**，最早的在先：编号、`at`、`what`、名字，没有名字则为词，再没有则为概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，然后是文件，以及标注连同负责人的话。提醒所涉的名字之后，圆括号里是它所含有的词，以及避开或拥有该词的概念。`-` 代表不存在的主题或文件。`remark asked` 略去，因为其中没有什么可供评判，其编号也随之跳过。所说的话不显示：文件中的那一行以 `said` 保存着它。

| 部分 | 其计数说明什么 |
|---|---|
| `remarks` | 给出的提醒，以及每一条如何了结。*Open*（未了结）是尚未了结的：这一轮还在继续，或已经中断，或工作树已不在。一条提醒曾经询问过，这件事在文件里，既不在计数里，也不在列表里。 |
| `words` | 所询问的词。 |
| `claims` | 论断被推翻了多少次，重新成立了多少次。然后，在这些推翻之中，有多少次之后，该论断所引出的提问得到了回答，又有多少次之后，同一概念的词条得到了认可。没有论断被推翻时，这后一半略去。 |
| `questions` | 每则提问只计一次，按其 id 和最后发生在它身上的事：只是提出而再无下文的，为 *open*（待答）。然后，对于有推荐的提问，在其回答之中，有多少选了所推荐的，其中又有多少是在负责人看到推荐之后，取代了另一则回答。没有这样的回答时，这后一半略去。 |
| `entries` | 所认可的词条，以及所婉拒的提议。 |
| `walls` | 新出现的穿墙，以及已消失的穿墙。 |

论断的一次推翻，或一个文件中一处导入的穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，不论检查在多少个工作树里发现它，都只计一次：从说到它的第一个事件起，直到检查在其中任何一个工作树里发现该论断重新成立，或该穿墙已不在。因此，在一个工作树里修复了的，若有一个新的工作树创建于改动到达其分支之前，又发现了它，便再计一次。检查若在一个工作树里运行，而那里从未发现过这次推翻，则什么也不记录，也不了结它。

有两件事，计数分辨不出：

- **同一仓库的两个项目**，各有自己的 `four-loops.toml`，合在一起计数。一条论断、一处导入或一个提问，若在两者中名字都相同，便算作一个：概念 *Order*（订单）的 `PaidOnce` 先在一个项目里被推翻，后在另一个项目里被推翻，算一次推翻。
- **留在一个已丢弃的工作树里的推翻**，在那里永远不会修复。同一条论断过了几个星期，因别的原因再次被推翻时，后一次会当作头一次，计数不会增加。如此下去，直到该论断在某个检查曾发现它被推翻的工作树里得到修复为止。穿墙也是如此。

在 git 之外，它打印 `no journal: this folder is in no git repository`（没有纪事：此文件夹不在任何 git 仓库里），状态为 0。

<!-- translates b4e98725305a1505bd9ebfae727c480fe429b300 -->
