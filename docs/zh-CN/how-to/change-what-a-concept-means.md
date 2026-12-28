# 改变概念的含义

照此做完，一份您曾认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的[词条](../reference/entry.md)便改了说法，有您点头为凭，并已存进 git。项目的某个想法变了，便用得着本篇。若那个想法还没有词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，请看[添加概念](add-a-concept.md)；若是智能体来问您，两种含义要哪一种，请[回答提问](answer-a-question.md)。

新的文字由智能体提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，由您在终端认可或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>：

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 智能体
  participant T as 您的终端
  You->>Agent: 用自己的话说，应当怎样
  Agent->>You: 一份提议在词条旁边等候
  Note over You,Agent: 您认可之前，词条照旧作数
  You->>T: four-loops accept
  T->>You: 会改动哪几行
  alt 您键入 yes
    T->>You: 提议成为词条，并给出一行提交命令
  else 您键入 no
    T->>You: 提议删去，词条照旧
  end
```

您也可以[自己编辑词条](#或者自己编辑词条)，不用智能体。

示例是概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（购物篮），出自一个不大的程序 `groceries`：您正打算买的东西，都装在里面。星期三店里没有香菜，到下一次下单，您的购物篮便一声不响地把它丢了。

## 请智能体提议改动

用自己的话告诉智能体，应当怎样：

> 店里缺货的商品，我还是想要。留在购物篮里，下一张订单带上。

它把改后的全文写在词条旁边，即 `src/groceries/basket/CONCEPT.proposed.md`。概念若有[论断](../reference/claims.md)，又为改动所及，它便连 `CONCEPT.proposed.als` 一并写好。词条本身，它无权编辑：有 `four-loops init` 给项目的设置和[钩子](../reference/hook.md)在，Claude Code 会拒绝。写罢，它运行检查<sup>[📚](../lexicon.md#检查 "check")</sup>：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

检查通过：提议眼下还不作数，其他智能体一律照原来的词条行事。

## 看看将会改动什么

最后一行给出的命令，请在您自己的终端里运行。改动的几行会显示出来，各在所属的一节之下：

```console
$ cd '/home/me/groceries' && four-loops accept

Basket, in src/groceries/basket/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Operational principle
- pay for. An item that the shop has run out of is taken out, and named.
+ pay for. An item that the shop has run out of is not paid for. It stays in the basket, marked so, and the next order
+ takes it.

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
>
```

要问的是两句话：这是您的本意吗？改动的只有这些吗？概念若有论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，命令还会说明论断是否成立。

## 认可，或者婉拒

**要认可**，键入 `yes`，理由附不附都行。您的话会随这次认可一同保留：

```console
> yes, I do want the coriander
Accepted: Basket.
```

提议取代词条；若概念的那一行变了，`AGENTS.md` 里的词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>也会重写。

**要婉拒**，键入 `no`。请说明缘由，也告诉智能体：您的理由只保留在[纪事](find-out-whether-it-helps.md)里，而它不读纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>。

```console
> no, say it without speaking of the shop
Declined: the proposal of Basket is removed, and it stands as you last accepted it. Your reason: say it without speaking of the shop
```

若不必再读一遍，运行 `four-loops decline basket` 也是一样。

**若还拿不定主意**，按 Enter。什么都不会变，提议继续等候。

## 提交

命令末尾给出一行，请复制下来运行。提交之前，别的工作树里都没有您的认可。这一行只提交命令所写的内容，连同词汇页提到的新概念；您另外暂存的东西，一概不碰：

```console
This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Basket' -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md'
```

代码至此一字未动，接着请智能体照新的含义改过来。

## 或者自己编辑词条

直接写 `CONCEPT.md` 就是，它本来就是您的。假设您在代码里看腻了 `CheckoutManager`，便给 *Order*（订单）要避开的词添上一行：

```markdown
- checkout: say order
```

检查看得出，这段文字已不是您认可的那一段。它无从知道是谁改的，于是来问：

```console
$ four-loops check
awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

旧文字只留下了指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>，所以这时 `four-loops accept order` 会显示全文；改了什么，请看 `git diff`。键入 `yes`，再用命令打印的那一行提交。若不是您改的，按 Enter，再用 git 恢复旧文字。

## 另见

- [认可](../reference/acceptance.md)：每一种情形，以及会记下什么。
- [为什么只有您能认可含义](../why/why-only-you-accept.md)。

<!-- translates 945ccfc3af33748fcb5ee1fb1c134ad638232bbb -->
