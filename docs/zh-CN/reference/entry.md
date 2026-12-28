# 概念的词条

词条<sup>[📚](../lexicon.md#词条 "entry")</sup>用负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>的话，说明项目中一个想法的用途。它是概念<sup>[📚](../lexicon.md#概念 "concept")</sup>文件夹里的文件 `CONCEPT.md`，该文件夹位于[设置](settings.md)中 `concepts` 所指名的文件夹之下，深浅不限。它是寻常的 Markdown，置于固定的节标题之下，因此人可以手写，程序可以读取。没有前置元数据（front matter）。

谁都可以[提议](acceptance.md)一份词条，或提议改动它；只有负责人能认可<sup>[📚](../lexicon.md#认可 "accept")</sup>。four-loops 由它为智能体生成什么，[概念的词汇页](page.md)中有图；它有什么用途，见[一个想法，一个名字](../why/one-idea-one-name.md)。

这是一份完整的词条：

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

标题，即第一个有内容的行，是概念的名字。同一项目的两个概念绝不同名，大小写不论。

| 节 | 内容 | |
|---|---|---|
| Purpose（用途） | 概念用来做什么 | 必需 |
| Operational principle（运作原理） | 展示它如何起作用的故事 | 必需 |
| State（状态） | 它记住什么 | 必需 |
| Actions（动作） | 它可能发生什么 | 必需 |
| Words to use（要用的词） | 每个列表项一个词或短语，有助理解时附上它在此处的含义 | 可以省略 |
| Words to avoid（要避开的词） | 每个列表项一个词或短语，附上改说什么 | 可以省略 |
| What it is not（它不是什么） | 读者可能把它误认作什么 | 必需 |
| Done here and nowhere else（只在此处做的事） | 其他概念都不做的事 | 必需 |
| Generic over（通用于） | 概念若作用于某些项，是哪些项 | 可以省略 |

各节次序不限。每节只出现一次，且有内容。节标题照上表的英文书写，置于 `##` 之后，大小写也须一致。其他任何标题一概不认，不论级别：节没有自己的小节。某行若只有一个节的名字而别无他物，便不是上方那一节的文字，而是写错的节标题，例如 `**State**` 或 `##State`。在列表项里，如 `* state`，以及在围栏代码块里，它则是文字。

## 词

列表项在行首以 `- ` 或 `* ` 开头，并延续到其后缩进的各行。其中的强调符号和代码符号会去掉。列表项没有自己的子列表项。

每个列表项给出一个词或一个短语，到其第一个半角冒号为止：字母、数字和空格，词的内部还可以有连字符、撇号、点或下划线。它可以放在双引号之间。其他任何符号一概拒绝，因为永远不会找到含有它的名字；检查<sup>[📚](../lexicon.md#检查 "check")</sup>所发现的结果会指名第一个这样的符号。像 *I/O* 这样的词，照名字里的写法来写，即 `- io`；两个词，如 *result, status*，便是两个列表项：

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

**要用的词**，采用下列形式之一：

| 列表项 | 含义 |
|---|---|
| `- order` | 用 *order* |
| `- payment: what was paid for an order, which is final` | 用 *payment*，它在此处的含义是第一个冒号之后的全部内容 |

**要避开的词**，采用下列形式之一：

| 列表项 | 含义 |
|---|---|
| `- purchase: say order` | 改说 *order* |
| `- status: say payment, once the order is paid` | 改说 *payment*，并附说明，即第一个半角逗号之后的内容 |
| `- rule: a claim is to be broken, not obeyed` | 没有什么替代它，这里写的是避开它的原因 |
| `- layer` | 没有什么替代它，也没有什么要补充 |

## 句子

一个句子的各词若在词条中依次相连、完整无缺、大小写相同，该句子便在词条之中。换行、强调符号和代码符号一概不计。因此 `An order is paid once`（一张订单只付一次钱）在上面的词条之中，`After an order is placed`（下单之后）也在，而 `paid once on` 不在。

## 词条有什么不对

[`four-loops check`](commands.md#check) 读取每一份词条，把其中不对之处一次全部给出，各附行号：

| 不对之处 | 所给的行 |
|---|---|
| 文字没有标题，或标题为空 | 第一行 |
| 第一节之前有文字 | 该文字所在的行 |
| 某个节标题不在上列之中 | 该节标题所在的行 |
| 某一节出现两次 | 第二次出现的行 |
| 某一节没有内容 | 其节标题所在的行 |
| 缺少某个必需的节 | 标题所在的行 |
| 某行只有一个节的名字，却不是节标题 | 该行 |
| 在列出词的节里，某行不在任何列表项中，或在一个列表项之内另起一个列表项 | 该行 |
| 某个列表项无法解读：没有词，有名字不会含有的符号，或冒号、逗号之后空无一物 | 该列表项所在的行 |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## 首次提议的概念

文件夹里有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md`，也是一个概念的文件夹。它的词条按提议检查，它的论断<sup>[📚](../lexicon.md#论断 "claim")</sup> `CONCEPT.proposed.als` 也是如此。负责人[认可](acceptance.md)之后，它便成为词条。

<!-- translates 07f067d8adc8bc935c9d9136e986ac0771f1b63c -->
