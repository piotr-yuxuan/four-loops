# 命名建议

建议<sup>[📚](../lexicon.md#建议 "advice")</sup>，是智能体给某物命名的那一刻，就一个词所得知的内容。它出自各概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[词条](entry.md)，给出含义，从不给出该写的名字，也不拒绝任何东西。

| 何时 | 智能体得知 | 由谁告知 |
|---|---|---|
| 它来询问时 | 这个词是什么含义，哪些名字已经含有它 | [`four-loops ask`](#询问) |
| 它的编辑添加了类型、模块或文件的名字时 | [一条提醒](#关于名字的提醒)，只要该名字含有某个概念的词 | [钩子](hook.md#编辑工具得知的内容) |
| 它的编辑添加了类型时 | [与该类型最相近的词条](#与新类型最相近的词条) | 钩子 |
| 它结束一轮时 | [哪些提醒仍然有效](#一轮结束时)，以便逐一改正名字，或说明名字为何保留 | 钩子 |

下面的例子取自一个有概念 *Order*（订单）的项目，其词条<sup>[📚](../lexicon.md#词条 "entry")</sup>即[词条页面上的例子](entry.md)，位于 `src/order/`。

## 读取哪些名字

所读取的，是项目的 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）源文件里位于顶层的名字：在文件的根部；在 Rust 里，也包括写在文件之内、带有主体的模块的根部。

读取哪些源文件，要看是谁在问：

- [`four-loops ask`](#询问) 读取 git 在项目中看到的每一个源文件，无论位于何处：项目可能把概念放在它的某一层里，而在其他层或某个脚本里也有属于这些概念的名字。
- [钩子](hook.md)只谈及设置中 `concepts`、`syncs` 和 `shared` 这几个文件夹之下或其旁边的编辑：即[墙](walls.md#计数)所读取的文件。它不询问 git：在那里编辑 git 忽略的文件，例如生成的代码，同样会得知其中的名字。在[没有墙](settings.md#只有词语没有墙)的项目里，它对名字只字不提。

| 语言 | 类型 | 其他 |
|---|---|---|
| Rust | `struct`、`enum`、`union`、`trait`、`type` | `fn`、带主体的 `mod` |
| Python | `class`、`type X = ...`、`X: TypeAlias = ...`，以及由 `NewType`、`TypedDict`、`NamedTuple`、`namedtuple` 或 `Enum` 得来的 `X = ...` | `def` |
| Clojure | `defrecord`、`deftype`、`defprotocol`、`defschema`，以及名字以大写字母开头、含有小写字母、只由字母和数字组成的 `def`，如 `OrderLine` | `defn`、`defn-`、`defmacro`、`defmulti` |

- 在 Python 里，位于文件根部的装饰器、`if` 或 `try` 之下的名字也算。
- 在 Clojure 里，位于文件根部的读取器条件式、`do`、`let`、`when` 或 `with-test` 之下的名字也算。不论写在哪个命名空间之下，形式都一样计入：`s/defn` 就是 `defn`。
- 文件也有名字：即它自己的名字，不含扩展名；`mod.rs` 和 `__init__.py` 用其文件夹的名字；`main.rs` 和 `lib.rs` 没有名字。不带主体的 `mod` 留给它所指名的文件。
- 各项内部的名字不读：`impl`、trait 或类的成员，以及函数所声明的东西。常量、静态变量、Rust 的宏、Python 的其他赋值也不读；在 Clojure 里，其他的 `def`、`defonce`、`defmethod`、协议的方法、`(s/def ::order ...)`，以及库的宏所定义的东西，例如 `defroutes`，也都不读。
- 测试略去：在 Rust 里，是 `#[cfg(test)]`、`#[test]` 或同类属性之下的项；名为 `tests.rs`、`test_*.py`、`*_test.py` 或 `conftest.py` 的文件也在内；在 Clojure 里，是 `deftest`、扩展名之前以 `_test` 结尾的文件，以及 `test/` 文件夹里的每一个文件；不论哪种语言，`tests/` 文件夹里的每一个文件都略去。

## 名字何时含有一个词

名字在大小写变化处、下划线和连字符处以及数字的两侧拆分为词：`TransactionManager`、`transaction_manager` 和 `TRANSACTION_MANAGER` 都含有 *transaction* 和 *manager*。

- **名字含有一个词**，是指该词为其自身的词之一，大小写不论，两者各自可以是单数，也可以是复数。
- **名字含有一个短语**，是指短语的各词在其中依次相连，最后一个词单数复数均可。
- **复数**以 `s` 结尾；在 `s`、`x`、`z`、`ch`、`sh` 或 `o` 之后以 `es` 结尾；或以 `ies` 代替 `y`。
- **首字母缩写**算一个词，复数也是。因此，紧接在 `As` 或 `Is` 之前的缩写会读作复数。

| 名字 | 含有 | 不含有 |
|---|---|---|
| `order_transactions` | *transaction* | |
| `TransactionManager` | *transactions* | |
| `transactional` | | *transaction*、*transactions* |
| `NotFound` | | *notes* |
| `PurchaseIDs` | *ID* | |
| `PurchaseAsText` | *purchase* | |
| `PURCHASEAsText` | *text* | *PURCHASE* |

概念**避开**其词条在 *Words to avoid*（要避开的词）之下列出的词。它**拥有**自己的名字，以及其词条在 *Words to use*（要用的词）之下列出的词。

## 询问

`four-loops ask <word or phrase>` 说明一个词的含义，以及哪些名字已经含有它。给新类型或新函数命名之前，请先询问。

**先是避开或拥有该词的概念，每个一行**：

```text
*Order* (src/order/) avoids *transaction*, says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
*Order* (src/order/) owns *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
```

**然后是代码中含有它的名字**，各附其文件、行号、种类，以及它位于哪个概念的文件夹里或[其旁边](walls.md#文件夹旁边的代码)，若有这样的概念。最多显示二十个，然后说明还有多少个：

```text
names that hold it (methods and constants are not read):
src/order/mod.rs:12: Payment (struct, in Order)
src/report.py:3: payment_of (function)
and 14 more
```

**没有概念也没有名字含有该词时**，随后列出与它最相近的词条，最多三份：

```text
no concept and no name holds *missing items* (methods and constants are not read), so the words are free, unless your idea is one of the concepts nearest to it:
*Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice
```

没有相近的词条时，该行在括号之后便结束。

**无法解读的词条**，无从凭它的词来作答，便在末尾指名：

```text
src/pantry/CONCEPT.proposed.md does not read, and nothing of it is said here
```

**[仅为提议](entry.md#首次提议的概念)的概念**，以同样方式作答，并加以标明：它的文字还不是负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的话，但若命名时不顾及它，一旦负责人认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，这名字也许就得改。它的那一行以 `only proposed:`（仅为提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>）开头，以正在等候的文件结尾，不论该概念是含有这个词，还是与它相近：

```text
only proposed: *Pantry* (src/pantry/) avoids *stock*, says *pantry*: know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
only proposed: *Pantry* (src/pantry/): know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
```

针对现有词条的提议，不增加任何内容：在负责人认可新的文字之前，只由词条作答。[钩子](#关于名字的提醒)也不谈及提议。

短语的各词，加不加引号均可。无论找到什么，哪怕什么也没找到，退出状态都是 0；若文件夹不属于任何项目，或项目的设置无法解读，则是 2。[测试](#读取哪些名字)里的名字不显示。

### 不带词

单单一句 `four-loops ask`，便打印代码中的每一个[名字](#读取哪些名字)，供人寻找两个名字之下的同一个想法，或同一个名字之下的两个想法（[寻找漂移的想法](../how-to/look-for-ideas-that-drifted.md)）：

```text
scripts/nightly.py:1 file nightly -
scripts/nightly.py:1 function order_all -
src/basket/checkout.py:1 file checkout Basket
src/basket/checkout.py:1 function check_out Basket
src/report.py:1 file report -
src/report.py:3 function payment_of -
```

每行给出名字所在的文件和行号、它的种类、名字本身，然后是它位于哪个概念的文件夹里或其旁边，没有这样的概念则为 `-`。文件按路径排序；一个文件里的名字按行号排序，文件自身的名字在先。无论有多少，全部显示。没有源文件的项目，什么也得不到。

## 给出的含义

冒号之后的内容，按以下次序取用：

1. 概念所拥有的词，取词条中该列表项对它的说明；概念所避开的词，若其替代者是要用的词，且有自己的含义，则取替代者的列表项所作的说明；
2. 否则，取用途的第一句。

词条对要避开的词所作的说明，随之给出：

| 列表项 | 在提醒中 | 在回答中 |
|---|---|---|
| `- transaction: say payment` | *Order* avoids *transaction* and says *payment*: | avoids *transaction*, says *payment*: |
| `- status: say payment, once the order is paid` | *Order* avoids *status* and says *payment*, once the order is paid: | avoids *status*, says *payment*, once the order is paid: |
| `- rule: a claim is to be broken, not obeyed` | *Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: | avoids *rule*: a claim is to be broken, not obeyed; *Claim*: |
| `- layer` | *Wall* avoids *layer*; *Wall*: | avoids *layer*; *Wall*: |

## 关于名字的提醒

文件在编辑之后含有、在编辑之前不含有的名字，即为该编辑所添加。编辑在文件之内移动的名字，或原样留下的名字，不算添加。文件是新的，或此前空无一物时，文件自身的名字也算添加。提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>针对的是类型、模块或文件的名字。

编辑一经完成，[钩子](hook.md#编辑工具得知的内容)便给出提醒，智能体在编辑的结果旁边读到它们。未曾完成的编辑，得不到提醒。

名字若含有某个概念所避开的词，不论其文件在哪个文件夹，都会得到一条提醒：

```text
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
```

名字若含有某个概念所拥有的词，则在其文件位于另一个概念的文件夹里，或不在任何已声明的文件夹里时，得到一条提醒；已声明的文件夹，即概念、同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>和共享值的文件夹：

```text
`CheckoutPayment` (src/basket/checkout.py): *payment* is a word of *Order*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). If it means that, it belongs in src/order/ or, for a reaction, in src/syncs/; if it means something else, choose another word.
```

该词若是概念自己的名字，提醒的开头有所不同，后面则一样：

```text
`OrderReport` (src/basket/checkout.py) holds the name of the concept *Order*: ...
```

下列情形没有提醒：

- 函数的名字，[询问](#询问)时照样找得到；
- 没有词条含有的词；
- 概念所拥有的词，出现在该概念自己的文件夹里、其旁边的文件里（`src/order/` 旁边是 `src/order.rs`）、同步里（同步的名字本就由概念的词组成），或共享值的文件夹里（`OrderId` 这样的标识本就属于那里）；
- 代表已声明文件夹的文件的名字：概念的、同步的或共享值的。

一个名字，就每个概念最多得到一条提醒，若含有要避开的词，便针对该词。由相同的词组成的名字，如 `session.rs` 与它所声明的 `Session`，算作一个名字，`sessions.rs` 与 `Session` 也是如此。一次编辑最多得到三条提醒，针对要避开的词的在先。

### 一轮结束时

提醒一直有效，直到名字改正，或智能体说明名字为何保留。智能体若带着一条有效的提醒结束一轮，或即将以一次调用给出回答，[钩子](hook.md#一轮的结束)便让它继续工作，每条提醒只此一次，并询问：

```text
1 remark still stands. Rename it, or say why it stays:
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
four-loops keep TransactionManager '<why it stays>'
```

若有几条，它说 `<number> remarks still stand. For each, rename it, or say why it stays:`（仍有若干条提醒有效。请逐条改名，或说明为何保留），最多给出其中十条，然后是 `and <number> more`（另有若干条），这些留待再次结束一轮时询问。会话若不在该项目的任何文件夹里，命令便以转到该项目的 `cd` 开头。

```mermaid
stateDiagram-v2
  direction LR
  [*] --> open: 给出一条提醒
  open --> mended: 名字不见了
  open --> kept: 有人说明了原因
  open --> asked: 一轮结束，<br/>名字仍在
  asked --> mended: 名字不见了
  asked --> kept: 有人说明了原因
  asked --> unanswered: 再次<br/>结束一轮
```

提醒后来如何，从它的文件里读出，以一轮结束时的样子为准，不论文件在哪个工作树里，也不论提交与否。[纪事](journal.md#记录什么)把它记下：

| 文件里的情形 | 提醒的状态 |
|---|---|
| 名字不见了，或文件不见了 | *mended*（已改正） |
| 名字还在，且该智能体或先前的另一个说明了原因 | *kept*（已保留） |
| 名字还在，且尚未问过该智能体 | *asked*（已询问），这一轮继续 |
| 名字还在，且此前问过该智能体 | *unanswered*（未答复），这一轮结束 |

只有给出过的提醒才可能有效。shell 命令所写的名字，钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>不提，一轮结束时也不提。提醒属于得到它的那个智能体：会话的一轮结束时，不过问子智能体所得知的内容，那要在子智能体自己结束时询问。项目已不在，或其设置无法解读，便什么也不问；文件无法读取，或与会话的文件夹不在同一个仓库，也不过问：提醒便一直未了结。

仍有两处会弄错，因为文件只说得出名字后来如何，说不出是谁所为：

- 文件移动后，其中的名字便离开了提醒所给的位置，这也算作已改正。
- 工作树若在一轮结束之前合并并移除，提醒便一直未了结；那个名字如今在另一份检出里，却没有人会受到询问。

### 说明名字为何保留

`four-loops keep <name> '<why>'` 在当前文件夹所属的项目及其所有工作树里，了结关于该名字的每一条尚未了结的提醒。它为每条打印一行：

```console
$ four-loops keep TransactionManager 'The bank calls it so.'
kept: `TransactionManager` (src/basket/checkout.py)
```

名字即提醒所给出的名字；若是文件的名字，则为不含扩展名的文件名。原因请写在单引号之间：若写在双引号之间，shell 会把反引号之间的内容拿去运行。

原因一经说明，长久有效。同一个名字若再次添加到同一个文件，含有同一个概念的同一个词，该编辑仍会再次得到提醒，但一轮结束时什么也不问，纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>则再记一次该提醒已保留，原因相同。

它不看文件：名字即使其间已经移除，关于它的提醒只要尚未了结，同样记为已保留。没有 shell 的智能体无法运行它：它可以给名字改名，也可以再次结束一轮，任提醒未答复。

下列情形以 1 退出，原因写入标准错误：没有关于该名字的有效提醒（`` no remark stands on `TransactionManager` ``），例如在提醒未答复而一轮已经结束之后；原因为空；以及纪事无法读取或写入。

### 提醒有多准

提醒是供人权衡的一个含义，不是命令。程序看得见词，看不见本意，所以许多提醒并不适用：智能体保留名字，并说明原因。

## 与新类型最相近的词条

对于新类型，还会展示与它共有的词最多的词条，各附其用途的第一句，不论是否给出了提醒：

```text
`Voucher` is a new type; the concepts nearest to it: *Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

这样的一行，不重复同一次编辑的提醒或前面某一行已经给出的用途。上文关于 `TransactionManager` 的提醒引用了用途，所以在它之后，只指名概念：

```text
`TransactionManager` is a new type; the concepts nearest to it: *Order* (src/order/). Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

类型的词，是其名字的词以及其字段或变体的词；若是 Clojure 的 `def`，则是其中第一个 `[:map ...]` 的各个键。词条的词，取自其名字、要用的词和要避开的词、状态和动作。三份或更多词条都含有的词不计。词条若共有两个或更多的词，便予以展示，最多三份，最相近的在先。文件所在文件夹的概念不展示。一次编辑若添加许多类型，只为其中头三个有相近词条的类型给出这一行。

两条提醒可能各自给出同一个用途：只有关于最相近词条的行才会略去它。

<!-- translates d678464b0eba9260be2c1a8aa1e71646f6b75e44 -->
