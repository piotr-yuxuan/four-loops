# 概念的论断

论断<sup>[📚](../lexicon.md#论断 "claim")</sup>用 Alloy 写明词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里的一句话，让求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>可以设法推翻它。一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的论断，就是其文件夹里、[词条](entry.md)旁边的文件 `CONCEPT.als`；概念也可以没有论断。检查<sup>[📚](../lexicon.md#检查 "check")</sup>论断的是 [`four-loops check`](commands.md#check)。几个概念共同守住的句子，另在一个文件 `TIES.als` 里提出论断，详见[跨概念的论断](#跨概念的论断)。

```mermaid
flowchart LR
  file["CONCEPT.als"] --> reads{"Alloy 读得懂，<br/>且不含表示<br/>时间的词"}
  reads -->|是| consistent{"有实例满足<br/>每个事实"}
  consistent -->|是| rest{"其他检验<br/>各自找到<br/>要找的东西"}
  rest -->|是| pass["通过"]
  rest -->|"未及时得到答案"| undecided["未决<br/>（undecided）"]
  consistent -->|"未及时得到答案"| undecided
  rest -->|否| error["错误"]
  consistent -->|"否：其余的<br/>不再尝试"| error
  reads -->|"否：别的<br/>一概不试"| error
```

有两种情形，要找的没有找到，却不是错误：论断被推翻，而关于它的提问待答，这时它[等候负责人](#被推翻的论断)；谓词是 Alloy [无法搜索](#各项检验)的，这时得到一条附注。

| 想知道 | 阅读 |
|---|---|
| `CONCEPT.als` 可以包含什么 | [文件](#文件)、[论断的句子](#论断的句子)、[两个时刻之间的动作](#两个时刻之间的动作) |
| 检查些什么，在哪个范围内 | [各项检验](#各项检验) |
| `check` 的一行说的是什么 | [检查结果的写法](#检查结果的写法)、[被推翻的论断](#被推翻的论断)、[没有判定](#没有判定) |
| 怎样为几个概念共同守住的事提出论断 | [跨概念的论断](#跨概念的论断) |
| 运行什么，保存什么 | [求解器](#求解器)、[缓存](#缓存) |
| 一个成立的论断价值几何 | [论断的价值](../why/what-a-claim-is-worth.md) |

以下是概念 *Order*（订单）的论断，其词条全文见[概念的词条](entry.md)：

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o and post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
-- Any action of the concept.
pred step[pre, post: State] {
  (some o: Order | place[pre, post, o]) or (some o: Order, p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4

-- "After an order is placed and paid for, whoever asks later is told what was paid for it"
run Story {
  some disj a, b, c: State, o: Order | place[a, b, o] and pay[b, c, o, Voucher]
} for 4
```

## 文件

- 文件按 Alloy 6.2 书写，每个概念一个模块。它不打开项目里的任何其他文件，只有 [`TIES.als`](#跨概念的论断) 才这样做：Alloy 单独读它，所以能打开的只有 Alloy 自带库里的模块，如 `util/ordering`。论断若打开在磁盘别处找到的文件，会遭到拒绝。
- 行以 `\n` 或 `\r\n` 结尾。单独一个回车符是错误，查出它用不着 Alloy：对 Alloy 而言，它结束一行，因而也结束一条注释；对读这个文件的人，却不是如此。U+0085、U+2028 和 U+2029 这几个别的行分隔符同样是错误，Alloy 在它们那里，比多数编辑器多数出一行。
- 文件里的每个 `run` 和每个 `check` 都是一个论断。`run` 期望有一个实例，`check` 期望没有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>；`expect 0` 和 `expect 1` 则另作规定。
- 论断以其命令的名字为名：`check PaidOnce` 的是 `PaidOnce`，`Again: check PaidOnce` 的是 `Again`，`run Story { ... }` 的是 `Story`。没有名字的命令 `check { ... }` 照样检查，只是谁也不能指名就它提问。
- 几条命令可以写明同一个论断，如 `check PaidOnce for 4` 和 `check PaidOnce for 8`。其中一条推翻它，它便被推翻；否则，只要其中一条没有判定，它就[没有判定](#没有判定)。
- 没有命令检查的 `assert` 段落是错误：它从没有拿去问过，看上去却会像一个成立的论断。
- 有 `CONCEPT.proposed.als` 等候负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的[认可](acceptance.md)时，检查的是它里面的论断。

## 论断的句子

论断在紧靠其上的注释行里，引用它所写明的那句词条：`check` 若指名了一个 `assert` 段落，就在该段落上方，否则在命令上方。

- 注释行是以 `--` 或 `//` 开头、紧接声明的那些行，其间没有空行，也没有别的文字。块注释 `/* ... */` 里没有引文可言。
- 引文从这些行里的第一个双引号起，到最后一个双引号止。注释的符号去掉，各行以一个空格相连，所以长句可以分作几行。句子内部的双引号属于句子本身。
- 一个论断引用一句话。

这句话必须出现在词条里，[按词语比对](entry.md#句子)。若不在，论断与词条便已漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>开来，这是错误：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

若只是[提议](acceptance.md)的词条里没有这句话，则是一条附注，这样负责人的回答便不会使任何东西失败：提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>改了句子，`CONCEPT.proposed.als` 应当写明新的句子。什么也没有引用的 `check`，也得到一条附注：

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## 两个时刻之间的动作

论断是静态的：它们不知时间为何物。动作是关于两个时刻的谓词，即动作之前的状态和之后的状态，如上面的 `place` 和 `pay`。给两者取名 `pre` 和 `post` 很合适，因为 Alloy 6 把 `before`、`after` 和撇号留作己用。

- 无论发生什么都始终为真的事，应就任意动作提出论断，即上面的 `step`，而不是就某一个动作。
- 运作原理是对几个有名字的时刻的一次 `run`，即上面的 `Story`。
- 关系的变化用 `++`，它替换一个值。在 `lone` 的字段上，`+` 会使第二个值成为不可能，而不是成为错误，论断便会空洞地成立。
- `var`、撇号，以及时间运算符 `always`、`eventually`、`after`、`before`、`historically`、`once`、`until`、`releases`、`since`、`triggered` 和 `;`，不论出现在哪里都是错误，各注明所在的行。即使没有任何 `var`，Alloy 也接受这些运算符，而那时它们的意思并非作者的本意。该文件的论断因此不再检查。

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## 各项检验

除了文件自己的论断，four-loops 还从它的声明里推导出四项检验<sup>[📚](../lexicon.md#检验 "check")</sup>。谁也不必动手去写。

| 检验 | 对象 | 何时通过 | 运行次数 |
|---|---|---|---|
| consistent（一致） | 全部论断，作为整体 | 有一个实例满足每个事实 | 一次；范围内一个也容不下时，以 `confirm_scope` 再一次；那里也没有时，在同样的两个范围内，为每个事实各一次或两次，以找出互相冲突的事实 |
| not vacuous（非空） | 每个可以为空的签名、每个字段、每个无参数的函数 | 有某个实例使它非空 | 合起来一次；只有这一次一无所获时，才每个对象一次 |
| | 每个带参数、且没有 `run` 指名的谓词 | 有某些值满足它 | 每个谓词一次 |
| distinct（相异） | 类型相同的字段、无参数函数或子集签名，每两个一对 | 有某个实例使两者取值不同 | 先前的实例已经区分开的一对，不运行；此后每轮一次，直到再没有实例能区分余下的任何一对 |
| independent（独立） | 每个字段，以及每个子集签名的外延 | 其他每一个都不变时，它可以变化；唯子集签名的字段除外，它们随其原子一同变化 | 每个对象一次 |
| asserted（已提出） | 文件里的每个 `run` 和每个 `check` | 它找到所期望的 | 各一次，在自己的范围内 |
| | 每个没有 `check` 指名的 `assert` 段落 | 从不 | 不运行 |

- 推导的检验在[设置](settings.md)给出的范围<sup>[📚](../lexicon.md#范围 "scope")</sup>内运行，默认为 3。在那里失败的，以 `confirm_scope`（默认为 5）再试一次，仍然失败才算失败，因为小范围里可能缺少会让它通过的原子。
- 文件自身的命令，范围照所写的取用，而只有 `run` 才会显出范围太小。`check` 的范围若小到无可尝试，如 `check PaidOnce for 0`，便找不到反例，一声不响地通过。
- **一致性的检验一旦失败，其余的便都停下**：既然一个实例也没有，其他每个判定就都是空的。它列出在两个范围内都没有实例能同时满足的那些事实，其中每一个都不可或缺。声明，以及跟在声明之后、写在花括号里的事实，自始至终有效，不予列出：

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  若一个事实也不需要，则以 `the declarations alone allow none`（单凭声明便一个也不容许）结尾。搜寻这些事实若超过 `timeout`，列出的可能多于必需，也可能说 `which facts conflict was not found in time`（哪些事实互相冲突，未能及时找出）。
- *distinct*（相异）失败，意味着一个想法声明了两次：两处声明，留其一。
- **永远不可能发生的动作**，会使关于它的每个论断都空洞地成立，所以谓词也要检验。有 `run` 指名的谓词，如 `run pay for 6` 所指的，则交给那条命令及其范围：六个时刻的故事，五个里放不下。`run` 只在自己的块里用到的谓词，不算它所指名的。若要特意说明一个谓词永不成立，请写 `run <name> expect 0`。
- 有些谓词，`check` 可以用，Alloy 却无法搜索其值，例如对集合作量化的谓词。这时有一条附注指出该谓词，并给出 Alloy 的理由；其他每项检验照常运行，没有什么因此失败。
- *independent*（独立）通过，意思是**没有证明它可由别处推出**：一个对象，若只在这些范围之外才由某个事实固定下来，仍可能通过。失败则意味着其他声明已把该对象固定：它应当写进函数，不然就是固定它的那个事实说得过头了。`sig Reserved in Item { to: one Shopper }` 的每个原子都有一位 shopper，这并不固定什么：一件商品被预留，或不再被预留，都是连同它的 `to` 一起。

## 检查结果的写法

检验失败是错误，没有判定则是附注。先是路径，以及论断或谓词所在的行，其后依次是检验、对象和所发现的内容：

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

Alloy 拒绝的论断，或因解析不通，或因某条命令要求了 Alloy 无法运行的东西，都是一个错误，其中有 Alloy 给出的行和列；这时该文件的任何检验都没有判定：

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

不在 Alloy 自带库里的模块，在打开它的那一行遭到拒绝，按那里所写的名字：

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Alloy 的消息若提到这个文件，给出的是论断相对于项目根目录的路径。

Alloy 留作己用的词，如 `since`、`set` 或 `open`，若被当作名字，检查结果会先指出这个词，再给出 Alloy 的消息；后者只说那里可以出现哪些符号：

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

单独的回车符也是错误，别的行分隔符亦然，位置是读者看到它的那一行和那一列：

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

Alloy 接受了论断、却觉得其中有异样时，便有一条附注，用 Alloy 自己的话，附上它给出的位置：例如没有谁用到的变量，或永远为空的项。这里 `payment` 之前漏写了状态，本意是 `s.placed.(s.payment)`。这个 `assert` 段落成立，却是空洞地成立，唯有附注透露此事：

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

没有判定的命令这样写：

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## 被推翻的论断

被推翻的论断，会显示它的句子，以及推翻它的案例。`pay` 里若没有 `and no pre.payment[o]`，一张订单便可能付两次钱：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$1, post = State$2, o = Order$0
  State$1: placed Order$0; payment Order$0 -> Voucher$0
  State$2: placed Order$0; payment Order$0 -> Card$0
  Order$0: items Item$0
  State$0: placed nothing; payment nothing
  Item$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
```

- 第一行指出 `assert` 段落或 `run`，并注明它所在的行。
- 接着是论断的各个变量及其值。以 `some` 开头的 `assert` 段落没有变量可显示，这一行便省去。值有好几个，或一个也没有时，写在花括号里：`{Order$0, Order$1}`。
- 再往下，变量所指的每个原子各占一行，依照同一次序：先是它的子集签名，如 `in Reserved`，然后是它的各个字段，空的写作 `nothing`。没有变量指到的原子，照此接在后面；最后，既无字段又无子集的原子合写在一行。
- 没有哪个原子会省去，因为推翻论断的可能是其中任何一个。`all o: Order | lone of.o` 说一张订单至多付一次钱，其中没有变量指到这张订单的两笔付款。`all s: State - last | s.done in s.next.done` 说做完的事始终算是做完，其中没有变量指到 `s` 之后的时刻。因此有些原子可能与案例无关：这里的 `State$0`，只是 Alloy 为填满范围而添的一个时刻。
- 最后一行是一条命令，用来把案例[作为提问](questions.md#被推翻的论断)交给负责人。它以概念文件夹的最后一段来称呼概念；若那一段指的是另一个概念或好几个概念，则用整个文件夹，即 `src/order.PaidOnce`。没有名字的论断没有这条命令：这一行说明如何给它命名。

本该一无所获的 `run`，即 `expect 0`，以同样的方式显示它找到的东西。

`run` 没有找到实例，便没有案例可显示。它的各行给出在哪个范围内一无所获，以及该怎么办。`Story` 指名了三个时刻，所以 `for 2` 时没有什么能满足它：

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

错的几乎总是范围：请写 `for 4`，或 `for 2 but 3 State`。若仍然一无所获，那么这个 `run` 讲的，便是动作所禁止的故事。只有当这件事该不该发生，除了负责人谁也说不准时，才去问负责人；那时[案例](questions.md#被推翻的论断)要由您来讲。

以 `expect 1` 结尾的 `check`，是说它的 `assert` 段落为假，要的是一个反例。若没有找到，它的各行便会说明，例如这里的 `check PaidOnce for 4 expect 1`：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

被推翻的论断是错误，直到有人就它提问为止。提问待答期间，检查说它等候负责人，并不因它而失败：

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

提问一经回答或撤回，论断若仍被推翻，便又是错误。

## 跨概念的论断

有些句子，单靠一个概念守不住。*Later*（稍后再买）的词条讲的是搁在一边的商品，其中说“What is brought back is as it was”（取回来的，与当初一样）；而这样一件商品所在的各个购物篮，是否与当初一样，取决于连接 *Later* 与 *Basket* 的代码如何处置它们。这样的句子，在文件 `TIES.als` 里提出论断；文件以系住各概念的纽带为名，放在[设置](settings.md)以 `syncs` 指明的文件夹里，与那段代码为邻。一个项目有一个这样的文件，或者没有；放在任何别处的 `TIES.als` 不予读取；[没有墙](settings.md#只有词语没有墙)的项目没有指明这样的文件夹，因而也没有这个文件。它不等候任何人的认可<sup>[📚](../lexicon.md#认可 "accept")</sup>：只有它引用的句子属于负责人。本页关于论断文件所说的一切，对它同样适用，但下列各条除外。

- **它打开各概念的论断**，每一个都按其在 `concepts` 之下的文件夹。路径的每一段在那里都以大写字母开头，`-` 则写作 `_`：`src/basket` 的论断以 `open Basket as B` 打开，其签名 `Item` 便称作 `B/Item`；`src/kept/for-later` 的，以 `open Kept/For_later as L` 打开。因此文件夹 `run` 可以打开，尽管 `run` 是 Alloy 留作己用的词。若这样得不出一个合乎 Alloy 的名字，文件夹便打不开，如 `int`、`string` 和 `2024`。两个文件夹若得出同一个名字，如 `for-later` 和 `for_later`，只打开其中一个，一声不响。没有论断的概念，没有什么可打开。
- 有 `CONCEPT.proposed.als` 等候负责人时，它打开的是那一个。`four-loops accept` 只试该概念自身的论断，`check` 则连 `TIES.als` 的也试。
- **检验与任何论断的检验相同**，依据的是文件自身所声明的东西。它打开的东西，不在那里再检查一遍：那是其所属概念的事。它打开之物的事实，在它之中也成立，所以它可能与其中某一个相冲突。这时检查结果会列出 `TIES.als` 中互相冲突的事实；若冲突用不着其中任何一个，则说明还该往哪里看：

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **论断的句子须出现在某个概念的词条里**，至于是哪一个，无处说明。没有词条含有它，是错误；只有某份提议改动了它，则是附注：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **被推翻的论断一直是错误，直到它成立为止**。不就它提问，因为有可能每份词条都对，错在连接概念的代码：`question ask --claim` 只受理单个概念的论断。案例显示每个概念的东西，用的是文件打开该概念时所取的名字；最后一行说明该往哪里看：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- 一无所获的 `run` 没有案例，也不归咎于代码。可能是它的范围太小。若它略去代码所做的某件事，为的是显示某个许诺会因此落空，那么一无所获，就是说文件里没有什么需要那件略去的事：

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- 它打不开的东西会遭到拒绝，并附上它打得开的名字。某个概念的论断里已经没有的词，在 `TIES.als` 用到它的那一行，是错误；Alloy 拒绝的论断，是其概念的错误；`TIES.als` 若打开它们，则同为该文件的错误：

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

没有什么拿这个文件与它所讲的代码相比对：谁改了那段代码，谁就改这个文件。[如何写一个](../how-to/state-a-claim.md#为几个概念共同守住的句子提出论断)，以 *Basket* 和 *Later* 为例作了演示。

## 没有判定

有些论断既不能说成立，也未被推翻：这时检查说 `undecided`（未决），若没有发现错误，其[退出状态](commands.md#退出状态)为 3。

- 某条命令超过了时限，即[设置](settings.md)里的 `timeout`。其他命令照样运行，除非超时的是检验 *consistent*（一致）的命令，它会终止其余的；有四条超时之后，four-loops 便放弃该文件，并在原本给出判定之处说明。其他概念照样检查。
- Java 未及回答便停了。附注引用它写下的最后几行。
- 没有 Alloy 可问：没有 Alloy 6.2 的 jar，没有 Java，或者所给的优化求解器文件夹并非这样的文件夹（[环境](environment.md)）。

## 求解器

- 所有必须检查的文件，Alloy 都在同一个 JVM 里依次处理；只有某条命令超过时限，或内存耗尽，才使 four-loops 重新启动它。`check --fresh` 的 `claims:` 一行，写明运行的是哪个求解器，其原生库是否经过优化（[让 Alloy 更快](../how-to/speed-up-alloy.md)）。设置所指的求解器加载不了时，由较慢的 SAT4J 代替，并有一条附注说明。
- Pardinus 的符号界限是关掉的：Alloy 6.2 给每个字段都加上它，使耗时随关系的数目按平方增长（[Alloy 为什么慢，或快](../why/why-alloy-is-slow-or-fast.md)）。

## 缓存

对一个文件的判定，存放在[用户的缓存](environment.md)里，以一个指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>为键，凡决定这些判定的都计算在内：论断的文字、设置、检验的代码、jar 和求解器；就 `TIES.als` 而言，还有它所指名的各概念的论断。其中存有行号而没有路径，所以同一份文字不论放在哪里，判定都相同。以上各项若无一改变，检查便不启动 JVM，在任何工作树或克隆里都一样。`four-loops check --fresh` 会重新去问 Alloy。下列情形，对文件的判定不予保存：某条命令超过时限，致使其中缺了一项判定；搜寻互相冲突的事实时，因时限而中止；SAT4J 代替了设置所指的求解器。

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
