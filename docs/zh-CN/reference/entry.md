# 概念的词条

词条<sup>[📚](../lexicon.md#词条 "entry")</sup>用负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的话，说明项目中的一个想法作何用途。它就是概念<sup>[📚](../lexicon.md#概念 "concept")</sup>文件夹里的 `CONCEPT.md` 文件；概念的文件夹放在[设置](settings.md)中 `concepts` 所指定的文件夹之下，深浅不限。词条用寻常的 Markdown 写成，分列于固定的节标题之下，人可以手写，程序也可以读取。不设前置元数据（front matter）。

谁都可以[提议](acceptance.md)新词条，也可以提议改动已有的词条；能认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的，只有负责人。four-loops 依据词条为智能体生成什么，[概念的词汇页](page.md)中有图；词条有什么用，见[一个想法，一个名字](../why/one-idea-one-name.md)。

下面是一份完整的词条：

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when.
An order is paid once.

## State

- For each order: its items, when it was placed and, once it is paid, its payment.

## Actions

- place (items): a new order for these items waits to be paid.
- pay (order, payment): the order is paid, with this payment.

## Words to use

- order
- payment

## Words to avoid

- purchase: say order
- transaction: say payment
- status: say payment, once the order is paid

## What it is not

What somebody is still choosing, nor the delivery of what they bought.

## Done here and nowhere else

Deciding whether an order is paid.
```

## 名字和各节

第一个有内容的行是标题，也就是概念的名字。同一项目里，没有两个概念同名；只有大小写不同，也算同名。

| 节 | 内容 | |
|---|---|---|
| Purpose（用途） | 概念用来做什么 | 必需 |
| Operational principle（运作原理） | 讲它如何运作的故事 | 必需 |
| State（状态） | 它记住什么 | 必需 |
| Actions（动作） | 它可能发生什么 | 必需 |
| Words to use（要用的词） | 每个列表项写一个词或短语，有助于理解的，附上它在此处的含义 | 可以省略 |
| Words to avoid（要避开的词） | 每个列表项写一个词或短语，附上该改说什么 | 可以省略 |
| What it is not（它不是什么） | 读者可能把它误认作什么 | 必需 |
| Done here and nowhere else（只在此处做的事） | 其他概念都不做的事 | 必需 |
| Generic over（通用于） | 概念若作用于某些项，写明是哪些项 | 可以省略 |

各节次序不限，每节只出现一次，且有内容。节标题照上表的英文书写，放在 `##` 之后，大小写也须相同。其他标题，不论哪一级，一概不认：节之下不再分节。一行若只写着某个节的名字，别无他物，便不算上面那一节的文本，而是写错了的节标题，例如 `**State**` 或 `##State`；写在列表项里，如 `* state`，或写在围栏代码块里，则算文本。

## 词

列表项以行首的 `- ` 或 `* ` 开头，其后缩进的各行也属于它。其中的强调符号和代码符号一概去掉。列表项之下，不再有列表项。

每个列表项写一个词或一个短语，到第一个半角冒号为止：用字母、数字和空格，词的内部还可以有连字符、撇号、点或下划线，外面可以加双引号。其他符号，没有哪个名字会含有，所以一概拒绝；检查<sup>[📚](../lexicon.md#检查 "check")</sup>会指出第一个这样的符号。像 *I/O* 这样的词，照名字里的写法，写作 `- io`；两个词，如 *result, status*，便分作两个列表项：

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

**要用的词**，写法有二：

| 列表项 | 含义 |
|---|---|
| `- order` | 用 *order* |
| `- payment: what was paid for an order, which is final` | 用 *payment*；第一个冒号之后的全部内容，便是它在此处的含义 |

**要避开的词**，写法有四：

| 列表项 | 含义 |
|---|---|
| `- purchase: say order` | 改说 *order* |
| `- status: say payment, once the order is paid` | 改说 *payment*，并附说明，即第一个半角逗号之后的内容 |
| `- rule: a claim is to be broken, not obeyed` | 没有可替代的词，写的是避开它的原因 |
| `- layer` | 没有可替代的词，也没有要补充的话 |

## 句子

句中各词若在词条里依次相连，个个完整，大小写相同，这个句子便算在词条之中。换行、强调符号和代码符号一概不计。因此，上面的词条里有 `An order is paid once`（一张订单只付一次钱），也有 `After an order is placed`（下单之后），却没有 `paid once on`。

## 词条有什么不对

[`four-loops check`](commands.md#check) 读取每一份词条，把其中的不对之处一次全部列出，各附行号：

| 不对之处 | 所列的行 |
|---|---|
| 全文没有标题，或标题为空 | 第一行 |
| 第一节之前有文本 | 该文本所在的行 |
| 某个节标题不在上列之中 | 该节标题所在的行 |
| 某一节出现两次 | 第二次出现的行 |
| 某一节没有内容 | 该节标题所在的行 |
| 缺少某个必需的节 | 标题所在的行 |
| 某行只写着节的名字，却不是节标题 | 该行 |
| 列出词的节里，某行不属于任何列表项，或在列表项之内又另起列表项 | 该行 |
| 某个列表项无法解读：没有词，含有名字里不会有的符号，或冒号、逗号之后空无一物 | 该列表项所在的行 |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## 首次提议的概念

文件夹里若有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md`，也算概念的文件夹。词条照提议的文本检查，论断<sup>[📚](../lexicon.md#论断 "claim")</sup> `CONCEPT.proposed.als` 也是如此。负责人[认可](acceptance.md)之后，提议便成为词条。

<!-- translates 07f067d8adc8bc935c9d9136e986ac0771f1b63c -->
