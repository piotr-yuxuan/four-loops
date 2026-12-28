# 概念的论断

论断<sup>[📚](../lexicon.md#论断 "claim")</sup>用 Alloy 写明词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里的一句话，供求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>设法推翻。概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的论断写在其文件夹的 `CONCEPT.als` 里，与[词条](entry.md)并排；没有论断也可以。论断由 [`four-loops check`](commands.md#check) 检查<sup>[📚](../lexicon.md#检查 "check")</sup>。几个概念共同守住的句子，论断另写在文件 `TIES.als` 里，详见[跨概念的论断](#跨概念的论断)。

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

有两种情形，要找的没有找到，却不算错误：论断虽被推翻，就它所作的提问尚未回答，便[等候负责人](#被推翻的论断)；谓词若是 Alloy [无法搜索](#各项检验)的，只记一条附注。

| 想知道 | 阅读 |
|---|---|
| `CONCEPT.als` 里可以写什么 | [文件](#文件)、[论断的句子](#论断的句子)、[两个时刻之间的动作](#两个时刻之间的动作) |
| 检查什么，范围多大 | [各项检验](#各项检验) |
| `check` 的每一行是什么意思 | [检查结果的写法](#检查结果的写法)、[被推翻的论断](#被推翻的论断)、[没有判定](#没有判定) |
| 怎样为几个概念共同守住的事提出论断 | [跨概念的论断](#跨概念的论断) |
| 运行什么，保存什么 | [求解器](#求解器)、[缓存](#缓存) |
| 论断成立，价值几何 | [论断的价值](../why/what-a-claim-is-worth.md) |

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

- 文件按 Alloy 6.2 书写，每个概念一个模块。它不打开项目里的其他文件（会这样做的只有 [`TIES.als`](#跨概念的论断)）：Alloy 单独读它，能打开的只有 Alloy 自带库里的模块，如 `util/ordering`。论断若要打开磁盘上别处的文件，则遭拒绝。
- 每行以 `\n` 或 `\r\n` 结尾。单独出现的回车符是错误，不靠 Alloy 也查得出：在 Alloy 看来，一行到此为止，注释也到此为止，在读文件的人眼里却不然。另外几个行分隔符 U+0085、U+2028 和 U+2029 同样是错误：每遇到一个，Alloy 数出的行便比多数编辑器多一行。
- 文件里的每个 `run` 和每个 `check` 都是一个论断。`run` 期望找到实例，`check` 期望没有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>；写了 `expect 0` 或 `expect 1` 的，则以所写为准。
- 论断随命令得名：`check PaidOnce` 名为 `PaidOnce`，`Again: check PaidOnce` 名为 `Again`，`run Story { ... }` 名为 `Story`。命令没有名字，如 `check { ... }`，也照样检查，只是无从指名提问。
- 同一个论断可以由几条命令写明，如 `check PaidOnce for 4` 和 `check PaidOnce for 8`。只要有一条推翻它，论断便被推翻；否则，只要有一条没有判定，论断就[没有判定](#没有判定)。
- `assert` 段落若没有命令检查，便是错误：从未拿去求证，看上去却与成立的论断无异。
- 若有 `CONCEPT.proposed.als` 在等候负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>[认可](acceptance.md)，检查的便是其中的论断。

## 论断的句子

论断写明的是词条里的哪一句，就在紧靠其上的注释行里引用哪一句：`check` 若指名了 `assert` 段落，引在该段落上方，否则引在命令上方。

- 注释行以 `--` 或 `//` 开头，紧接声明，中间没有空行，也没有别的文字。写在块注释 `/* ... */` 里的，不算引文。
- 引文从这些行的第一个双引号起，到最后一个双引号止。注释符号先去掉，各行再以一个空格相连，所以长句可以分几行写。句中的双引号算作句子的一部分。
- 一个论断引用一句话。

这句话必须出现在词条里，[按词语比对](entry.md#句子)。若不在，便是论断与词条已经漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>，算作错误：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

若只是[提议](acceptance.md)的词条里没有这句话，则只记一条附注，负责人无论怎样回答，都不致引出失败：提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>改了句子，`CONCEPT.proposed.als` 应当写明新的句子。`check` 若什么也没有引用，同样记一条附注：

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## 两个时刻之间的动作

论断是静态的，不知时间为何物。动作写成两个时刻之间的谓词，一是动作之前的状态，一是动作之后的状态，如上面的 `place` 和 `pay`。Alloy 6 把 `before`、`after` 和撇号留作己用，两个时刻不妨就叫 `pre` 和 `post`。

- 无论发生什么都始终为真的事，论断要就任意动作提出，即上面的 `step`，而不是只就某一个动作。
- 运作原理写成一个 `run`，其中几个时刻各有名字，即上面的 `Story`。
- 改变关系用 `++`，以新值替换旧值。字段若是 `lone`，用 `+` 只会使第二个值根本不可能出现，而不是出现了便算错，论断于是空洞地成立。
- `var`、撇号，以及时间运算符 `always`、`eventually`、`after`、`before`、`historically`、`once`、`until`、`releases`、`since`、`triggered` 和 `;`，不论出现在哪里都是错误，并逐一注明所在的行。没有 `var`，Alloy 也照样接受这些运算符，意思却已不是作者的本意。文件里一有这些，其中的论断便不再检查。

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## 各项检验

除文件自身的论断外，four-loops 还从其中的声明推导出四项检验<sup>[📚](../lexicon.md#检验 "check")</sup>，无须动手去写。

| 检验 | 对象 | 何时通过 | 运行次数 |
|---|---|---|---|
| consistent（一致） | 全部论断合在一起 | 有实例满足每个事实 | 一次；范围内一个实例也容不下，便以 `confirm_scope` 再运行一次；仍然没有，就在这两个范围内为每个事实各运行一次或两次，找出互相冲突的事实 |
| not vacuous（非空） | 每个可以为空的签名、每个字段、每个无参数的函数 | 有实例使之非空 | 合起来一次；只有这一次一无所获，才每个对象各一次 |
| | 每个带参数、且没有 `run` 指名的谓词 | 有值满足它 | 每个谓词一次 |
| distinct（相异） | 类型相同的字段、无参数函数或子集签名，每两个一对 | 有实例使两者取值不同 | 先前的实例已经区分开的，不运行；此后每轮一次，直到余下的各对再没有实例能区分 |
| independent（独立） | 每个字段，以及每个子集签名的外延 | 其他各个都不变时，它仍可变化；唯子集签名的字段除外，随其原子一同变化 | 每个对象一次 |
| asserted（已提出） | 文件里的每个 `run` 和每个 `check` | 找到了所期望的 | 各一次，用自身的范围 |
| | 每个没有 `check` 指名的 `assert` 段落 | 从不 | 不运行 |

- 推导的检验在[设置](settings.md)给出的范围<sup>[📚](../lexicon.md#范围 "scope")</sup>内运行，默认为 3。小范围里可能缺少使检验通过的原子，所以失败的会以 `confirm_scope`（默认为 5）再试一次，仍然失败才算失败。
- 文件自身的命令，范围写多大就用多大；写得太小，只有 `run` 显得出来。`check` 的范围若小到无可尝试，如 `check PaidOnce for 0`，便找不到反例，不作提示就通过了。
- **一致性检验一旦失败，其余的便都停下**：实例既然一个也没有，别的判定便全是空话。检查结果会列出一组事实，缺一不可，两个范围内都没有实例能同时满足。声明，以及跟在声明之后、写在花括号里的事实，自始至终有效，不予列出：

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  若用不着任何事实便已冲突，则以 `the declarations alone allow none`（单凭声明便一个也不容许）结尾。搜寻这些事实若超过 `timeout`，列出的可能多于必需，也可能说 `which facts conflict was not found in time`（哪些事实互相冲突，未能及时找出）。
- *distinct*（相异）失败，说明同一个想法声明了两次：两处声明，留其一。
- **动作若永远不可能发生**，凡涉及它的论断便都空洞地成立，所以谓词也要检验。`run` 已经指名的谓词，如 `run pay for 6`，则交给那条命令及其范围：一段经过有六个时刻，五个里放不下。谓词若只在 `run` 的块里用到，不算指名。若要特意说明某个谓词永不成立，请写 `run <name> expect 0`。
- 有些谓词，`check` 可以用，Alloy 却无法搜索其值，例如对集合作量化的谓词。这时以附注指出该谓词，并附上 Alloy 的理由；其他检验照常运行，检查也不因此失败。
- *independent*（独立）通过，只表示**没有证明对象可由别处推出**：某个事实若要到这些范围之外才把对象固定下来，检验仍可能通过。失败则说明其他声明已把对象固定：它应当写进函数，不然就是固定它的那个事实说过了头。`sig Reserved in Item { to: one Shopper }` 的每个原子都有一位 shopper，这并不固定什么：商品预留也好，不再预留也好，总是连同它的 `to` 一起。

## 检查结果的写法

检验失败是错误，没有判定则是附注。开头是路径，以及论断或谓词所在的行，其后依次是检验、对象和查出的结果：

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

论断若遭 Alloy 拒绝，或因解析不通，或因某条命令 Alloy 无法运行，合记为一个错误，附 Alloy 给出的行和列；这时该文件的各项检验都没有判定：

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

模块若不在 Alloy 自带库里，则遭拒绝，错误记在打开它的那一行，名字照那里所写：

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Alloy 的消息若提到这个文件，给出的是论断相对于项目根目录的路径。

若拿 Alloy 留作己用的词当名字，如 `since`、`set` 或 `open`，检查结果会先指出这个词，再附上 Alloy 的消息；那消息只说此处可以出现哪些符号：

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

单独出现的回车符也是错误，别的行分隔符亦然，行和列以读者所见为准：

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

论断虽被接受，Alloy 仍觉得某处可疑，例如变量从未用到，或某一项永远为空，便记一条附注，原样引用 Alloy 的话，并附它给出的位置。下例在 `payment` 之前漏写了状态，本意是 `s.placed.(s.payment)`。这个 `assert` 段落虽然成立，却是空洞地成立，唯有附注道破此事：

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

命令没有判定时，写法如下：

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## 被推翻的论断

论断被推翻，便列出它的句子和推翻它的案例。`pay` 里若没有 `and no pre.payment[o]`，一张订单便可能付两次钱：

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
- 再往下，变量所指的原子各占一行，次序与变量相同：先写子集签名，如 `in Reserved`，再写各个字段，空的写作 `nothing`。没有变量指到的原子，照此接在后面；最后，既无字段又无子集的合写在一行。
- 推翻论断的可能是任何一个原子，所以一个也不省去。`all o: Order | lone of.o` 说一张订单至多付一次钱，订单的两笔付款却没有变量指到。`all s: State - last | s.done in s.next.done` 说做完的事始终算是做完，`s` 之后的时刻也没有变量指到。有些原子因此可能与案例无关：这里的 `State$0`，只是 Alloy 为填满范围而添的一个时刻。
- 最后一行是把案例[作为提问](questions.md#被推翻的论断)交给负责人的命令。命令里以概念文件夹的最后一段称呼概念；若那一段指的是另一个概念，或不止一个概念，则写整个文件夹，即 `src/order.PaidOnce`。论断没有名字，便没有这条命令：这一行改为说明如何命名。

写了 `expect 0` 的 `run` 本该一无所获，若有所获，也照此显示。

`run` 没有找到实例，便没有案例可显示，只说明在多大的范围内一无所获，以及该怎么办。`Story` 指名了三个时刻，`for 2` 便无从满足：

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

错的几乎总是范围：请写 `for 4`，或 `for 2 but 3 State`。若仍然一无所获，便是这个 `run` 所写的经过，为动作所禁止。这样的事该不该发生，唯有负责人才说得准的，才去问负责人；那时[案例](questions.md#被推翻的论断)要由您来写。

`check` 以 `expect 1` 结尾，是说它的 `assert` 段落为假，要找的正是反例。若没有找到，便照此说明，例如这里的 `check PaidOnce for 4 expect 1`：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

论断被推翻，在就它提问之前一直是错误。提问待答期间，检查只说它等候负责人，并不因此失败：

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

提问一经回答或撤回，论断若仍被推翻，便又是错误。

## 跨概念的论断

有些句子，单靠一个概念守不住。*Later*（稍后再买）的词条讲的是搁在一边的商品，其中说“What is brought back is as it was”（取回来的，与当初一样）；而商品原在的各个购物篮是否一如当初，要看连接 *Later* 与 *Basket* 的代码如何处置。这样的句子，论断写在文件 `TIES.als` 里；文件名取自系住各概念的纽带，放在[设置](settings.md)以 `syncs` 指明的文件夹里，与那段代码为邻。一个项目至多有一个这样的文件，放在别处的 `TIES.als` 一概不读；[没有墙](settings.md#只有词语没有墙)的项目不指明这样的文件夹，也就没有这个文件。它无须等谁认可<sup>[📚](../lexicon.md#认可 "accept")</sup>：其中属于负责人的，只有引用的句子。除下列各条外，本页关于论断文件的说明对它同样适用。

- **它打开各概念的论断**，按各概念在 `concepts` 之下的文件夹称呼。路径的每一段在这里都以大写字母开头，`-` 则写作 `_`：`src/basket` 的论断以 `open Basket as B` 打开，其签名 `Item` 便称作 `B/Item`；`src/kept/for-later` 的，以 `open Kept/For_later as L` 打开。所以 `run` 虽是 Alloy 留作己用的词，文件夹 `run` 仍可打开。照此若得不出 Alloy 能用的名字，文件夹便打不开，如 `int`、`string` 和 `2024`。两个文件夹若得出同一个名字，如 `for-later` 和 `for_later`，只打开其中一个，不作提示。概念没有论断，便无可打开。
- 若有 `CONCEPT.proposed.als` 在等候负责人，打开的便是那一份。`four-loops accept` 只试该概念自身的论断，`check` 则连 `TIES.als` 的也试。
- **检验与别处的论断相同**，由文件自身的声明推导而来。打开的论断不在这里再检查一遍：那是其所属概念的事。那些论断里的事实在这里同样有效，所以 `TIES.als` 可能与其中某一个冲突。这时检查结果会列出 `TIES.als` 中互相冲突的事实；若用不着其中任何一个便已冲突，则说明还该往哪里看：

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **论断的句子须出现在某个概念的词条里**，但不注明是哪一个。哪份词条里都没有，是错误；只是某份提议改动了它，则是附注：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **论断被推翻，在它成立之前一直是错误**。这里不就它提问：词条可能份份都对，错在连接概念的代码，所以 `question ask --claim` 只受理单个概念的论断。案例显示各概念的东西，都冠以文件打开该概念时所取的名字；最后一行说明该往哪里看：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- `run` 若一无所获，既没有案例，也不归咎于代码。可能是范围太小。它若略去代码所做的某件事，以显出某个许诺会因此落空，一无所获便说明文件里没有哪一处用得着那件事：

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- 打不开的一概拒绝，并附上打得开的名字。某个词若已不在概念的论断里，错误记在 `TIES.als` 用到它的那一行；论断若遭 Alloy 拒绝，错误记在其概念名下，`TIES.als` 若打开了它，也另记一个：

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

这个文件与它所讲的代码是否相符，并无检查把关：谁改了那段代码，谁就改这个文件。[如何写一个](../how-to/state-a-claim.md#几个概念共守的句子)，有 *Basket* 和 *Later* 的示例。

## 没有判定

有些论断既未成立，也未被推翻：这时检查写的是 `undecided`（未决）；若没有发现错误，[退出状态](commands.md#退出状态)为 3。

- 某条命令超过了时限，即[设置](settings.md)里的 `timeout`。其他命令照样运行；唯有检验 *consistent*（一致）的命令一超时，其余便都终止；超时满四条，four-loops 便放弃该文件，在原该写判定之处说明。其他概念照样检查。
- Java 未及回答便停了。附注引用它最后写下的几行。
- 没有 Alloy 可问：没有 Alloy 6.2 的 jar，没有 Java，或者所指的优化求解器文件夹名不副实（[环境](environment.md)）。

## 求解器

- 凡须检查的文件，Alloy 都在同一个 JVM 里依次处理；只有命令超过时限，或内存耗尽，four-loops 才重新启动它。`check --fresh` 的 `claims:` 一行，写明运行的是哪个求解器，其原生库是否经过优化（[给 Alloy 提速](../how-to/speed-up-alloy.md)）。设置所指的求解器若加载不了，便由较慢的 SAT4J 代替，并以附注说明。
- Pardinus 的符号界限已经关掉：Alloy 6.2 给每个字段都加上它，耗时便随关系数目的平方增长（[Alloy 何以时快时慢](../why/why-alloy-is-slow-or-fast.md)）。

## 缓存

文件的判定存放在[用户的缓存](environment.md)里，以指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>为键，凡左右判定的都计算在内：论断的文字、设置、检验的代码、jar 和求解器；`TIES.als` 则连它所指名的各概念的论断也算上。缓存里有行号而没有路径，所以同一份文字不论放在哪里，判定都相同。以上各项若无一改变，检查便不启动 JVM，在哪个工作树或克隆里都一样。`four-loops check --fresh` 会重新去问 Alloy。有下列情形之一，文件的判定不予保存：某条命令超过时限，因而缺了一项判定；寻找互相冲突的事实，到时限而中止；SAT4J 代替了设置所指的求解器。

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
