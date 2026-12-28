# 只用词语

您的项目里有不归 four-loops 安排的代码，譬如工作中与人共用的项目。您只想让那里的智能体用上项目的词语，four-loops 的其余一概不要：不规定代码放在哪里，不提出论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，不用钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>，也不用技能。本篇便照此办理，可以只为您一人，也可以为所有人，并说明日后如何悉数撤出。

这是使用 four-loops 的[三种方式](../../../README.zh-CN.md#选择您的方式)中的第一种。若想先拿一个示例学起，请跟着[您的第一个词](../tutorials/your-first-word.md)做，十分钟即可。

```mermaid
flowchart LR
  entry["<b>您写下</b><br/>docs/words/basket/CONCEPT.md"] -->|four-loops accept| page["<b>它写出词汇页</b><br/>CLAUDE.local.md 或 AGENTS.md"]
  page --> agent["<b>智能体读到它</b><br/>会话开始之时"]
  agent -->|four-loops ask cart| code["代码，<br/>仍在原处"]
```

这里以 Python 程序 `groceries` 为例。同一样东西，智能体在这个文件里叫 *basket*（购物篮），在下一个文件里叫 *cart*；两个名字都已占用，便叫 *trolley*。

## 须备之物

- 您自己的 `PATH` 里要有 `four-loops`：[安装 four-loops](install-four-loops.md)。Java 和 Alloy 都用不着。您的同事什么也不需要。
- 您须有权这样做。若在公司里，请先问清楚：可否在那台机器上运行自己带来的程序，可否把项目的词语写进智能体会读的文件。

## 选定谁看得到

| | 为自己 | 为项目 |
|---|---|---|
| 词汇页放在 | `CLAUDE.local.md` | `AGENTS.md` |
| Git | 全部忽略 | 全部保存 |
| 须征得谁的同意 | 无须任何人 | 您的同事 |
| 谁的智能体认得这些词 | 您的，限于 Claude Code，限于这个文件夹 | 所有人的 |
| 须留意什么 | 没有历史，别的工作树和克隆里都没有，`git clean -x` 还会把它们删去 | 词条每次改动之后，须由装有 four-loops 的人运行 `four-loops page` |

若拿不定主意，先为自己做起。日后再[交给项目](#交给项目)，不过几分钟的事。

## 为自己设置

在项目根目录，让 git 不理会四个地方。这条命令所写的文件只属于您，别人看不到。各行都从仓库的根目录算起，而仓库的根目录可能在您的项目之上；空的那一行，是防您原有的最后一行没有换行，把两者隔开：

```bash
here="/$(git rev-parse --show-prefix | sed 's/[][*?\\]/\\&/g')"
cat >> "$(git rev-parse --git-path info/exclude)" <<END

${here}four-loops.toml
${here}CLAUDE.local.md
${here}docs/words/
${here}.four-loops/
END
```

若要手写，请写 `docs/words/`，不要写 `docs/words/*`。four-loops 按 git 所见的文件树寻找词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，用后一种写法，便一份也找不到。

然后写 `four-loops.toml`：

```toml
concepts = "docs/words"
page = "CLAUDE.local.md"
```

其中既没有 `syncs`，也没有 `shared`，所以项目[有词语而没有墙](../reference/settings.md#只有词语没有墙)。

最后写 `docs/words/README.md`，词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>会让智能体去读它：

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

### 团队已有 `AGENTS.md` 时

启动所在的文件夹及其上层，都没有 `CLAUDE.md`、`.claude/CLAUDE.md` 和 `CLAUDE.local.md`，Claude Code 才会自行读取 `AGENTS.md`（见[其文档](https://code.claude.com/docs/en/memory.md)，2026 年 12 月 27 日查阅）。所以，若您的团队有 `AGENTS.md` 而没有 `CLAUDE.md`，有了您的 `CLAUDE.local.md`，`AGENTS.md` 便不再读取，除非您自己的设置让 Claude Code 两者都加载。请在您的文件里添一行，把它补回来；文件里已有的内容，一概保留：

```bash
printf '\n@AGENTS.md\n' >> CLAUDE.local.md
```

four-loops 把词汇页写在那一行下面，并保留那一行。若您的团队日后才写 `AGENTS.md`，届时再添这一行。

照本篇其余各节做完之后，`git status` 里不会多出什么。下次提交之前，请看上一眼。

## 写下第一个词

挑一个您的智能体总是弄错的词，只挑一个。把这段文字复制到 `docs/words/basket/CONCEPT.md`，改成这个词在您项目里的意思。除了讲用词的那两节，其余各节都是[必需的](../reference/entry.md#名字和各节)：

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket

## What it is not

A record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

也可以由智能体替您写，写成同一文件夹里的 `CONCEPT.proposed.md`。不论由谁来写，都请您读过再认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，词汇页也会随之写好：

```console
$ four-loops accept
...
> yes
Accepted: Basket.

Git ignores .four-loops/accepted/basket.toml, CLAUDE.local.md, docs/words/basket/CONCEPT.md: no other worktree and no clone will have it.
```

## 看看智能体得到什么

智能体在会话开始时读词汇页，所以请启动一个新会话。`CLAUDE.local.md` 里如今有了[词汇页](../reference/page.md#没有墙的项目的词汇页)，最后一行便是您的那个词：

```markdown
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket). Done by it alone: deciding what somebody is about to pay for.
```

代码里哪些地方用了另一个词，智能体可以问，您也可以问：

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/__init__.py:2: Cart (class)
src/groceries/__init__.py:6: CartManager (class)
src/groceries/api.py:1: CartItemDTO (class)
```

手改过词条之后，请运行 `four-loops check`：它会说这份词条在等候您。再运行 `accept`，词汇页便会重写。

## 这里不管哪些事

- **没有什么能阻止智能体改动词条**，有的只是词汇页上的一句话，说明由谁为词条负责。词条在您认可之后若有改动，检查<sup>[📚](../lexicon.md#检查 "check")</sup>会在事后告诉您。拒绝这种编辑的钩子，要由 `four-loops init` 装上，而且在这里也只看守 `docs/words/`。
- **智能体添了什么名字，没有谁会同它说起**。没有墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的项目，即便有钩子，钩子对名字也不置一词。
- **是否有用，没有什么会告诉您**。过两个星期，请到智能体写的东西里，找一找那个要避开的词。若出现得与从前一样多，就把词语撤掉。

## 交给项目

等同事都同意了，词条也写明了由谁负责：

1. 从 `CLAUDE.local.md` 里删去词汇页，从一个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>删到另一个标记。若遗落在那里，检查是不会告诉您的。文件里若没有您的其他内容，请把文件也删去。
2. 从 git 的 `info/exclude` 里去掉那四行；若您保留 `CLAUDE.local.md`，它的那一行便留着。从 `four-loops.toml` 里去掉 `page` 那一行。
3. 运行 `four-loops page`，它会把词汇页写进 `AGENTS.md`。
4. 若项目有 `CLAUDE.md`，其中又还没有 `@AGENTS.md` 一行，请添上。
5. 提交 `four-loops.toml`、`AGENTS.md`、`docs/words/` 和 `.four-loops/`。

## 悉数撤出

```bash
rm -r four-loops.toml docs/words .four-loops
rm -rf "$(git rev-parse --git-common-dir)/four-loops"
```

第二行删去[纪事](../reference/journal.md)。纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>放在 git 自己的文件夹里，供整个仓库使用：若仓库里还有别的项目或别的工作树在用 four-loops，请略去这一行。然后从 `CLAUDE.local.md` 或 `AGENTS.md` 里删去词汇页，从一个标记删到另一个标记；`@AGENTS.md` 那一行若是您添的，也一并删去；再从 `info/exclude` 里去掉您的四行。除此之外，什么都不曾写过。

## 进而立墙

有朝一日，项目若可以由您按概念<sup>[📚](../lexicon.md#概念 "concept")</sup>安排，请在 `four-loops.toml` 里写明 `syncs` 和 `shared`，把每份词条搬到相应代码所在的文件夹，再运行 `four-loops init`，后面写上语言，即 `rust`、`python` 或 `clojure`，钩子和技能便都有了。其余的，见[把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)。

<!-- translates 9e881bd0c05b968c4412e0bc925e5c3f46d23e77 -->
