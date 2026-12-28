# 只取一部分，文件夹照旧

使用 four-loops，一个文件也不必搬，也不必照单全收。从一个词开始，觉得缺了哪一部分再添哪一部分，够用便停。照此做完，您便知道该先取哪一部分，它的文件在*您的*目录树里放在何处，以及如何再把某一部分放下。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-folders-dark.svg">
  <img alt="同一个项目，画了三次。第一幅，词语放在 docs/words 里，代码没有动。第二幅，各个想法在项目原有的某一层里有了自己的文件夹。第三幅，每个想法各有文件夹，文字和代码都在其中。" src="../diagrams/your-folders-light.svg">
</picture>

## 选您所缺的那一部分

每一部分都只需要词语，不需要别的部分；也没有哪一部分要您搬动与它无关的代码。

| 您发现 | 就取 | 它要您付出 | 其余一概不变 |
|---|---|---|---|
| 智能体用好几个名字称呼一个想法 | **词语**：每个想法一段短文 | 第一个词，十分钟 | 不搬代码；不拘语言；不用 Java，也不用钩子 |
| 某个想法的规矩自相矛盾 | **论断**，只给那一个想法 | 几行 Alloy，由智能体来写，每行都在它试图推翻的句子旁边；还有 Java | 其他想法不需要论断，也不需要墙 |
| 两个想法彼此倚赖对方的内部 | **墙**，用于 Rust、Python 或 Clojure | 两者的代码，都搬到各自的文字旁边 | 旁边没有文字的代码留在原处，不受评断 |
| 智能体不经您同意便改动含义，或者您想有人帮忙找出想法 | **钩子和技能**，用于 Claude Code | `four-loops init` | 其他智能体读的，仍是同一份词汇页 |

所以，*有词语和论断<sup>[📚](../lexicon.md#论断 "claim")</sup>而没有墙*<sup>[📚](../lexicon.md#墙 "wall")</sup>，大可长久如此；*只在最要紧的两个想法周围立墙，其余代码照旧*，也是一样。

## 告诉它您的想法在哪里

`four-loops.toml` 里寥寥几行，便可使它合乎您的目录树。`concepts` 是放文字的地方。`syncs` 是放联系两个想法之物的文件夹，`shared` 则放纯粹的值，例如日期或路径：项目想要墙时，才须指明这两个。文件夹叫什么名字，由您来定。

### 什么都不搬

词语放在单独的文件夹里，代码留在原处。没有墙：

```toml
concepts = "docs/words"
```

[只用词语](take-the-words-alone.md)几分钟便可设置妥当，为自己，或为整个团队。

### 放进现有的分层里

您的项目把想法放在一层，用例放在另一层。各个想法便在前一层里有自己的文件夹：

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

您的分层，以及您自己的分层测试，都照旧：[在分层的项目里](in-a-project-cut-into-layers.md)。

### 每个想法一个文件夹

适用于新项目，或您乐意重新布局的项目：

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
```

## 一次一个想法

一个想法，文字经您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，代码又在文字旁边，周围便有了墙。代码若在所有想法的文件夹之外，便不会使任何检查<sup>[📚](../lexicon.md#检查 "check")</sup>失败，只有共享文件夹除外；所以项目可以一次一个想法，逐步归到墙后：

```mermaid
flowchart LR
  W["一个词，<br/>不搬代码"] --> S["它的文字已认可"]
  S --> M["它的代码搬进<br/>自己的文件夹"]
  M --> N["下一个想法，<br/>下星期，或永不"]
  N --> W
```

检查的 `walls:` 那一行，会数出还有多少在外面，您便看得到自己走到了哪里：

```text
walls: 40 files and 212 imports read, 31 files in no concept's folder
```

[把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)会带您走完头两次搬动。

## 两个项目，各走一路

- **一步一步来**：[static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage) 先有词语。然后它的代码分 35 次提交，搬进五个想法的文件夹，一路上没有一个回答变过。
- **一举完成**：[kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) 先把[七个想法定夺下来](../why/written-again-from-seven-ideas.md)，再据此用两天重写了一遍。

两者各得到了什么，见[它带来什么](../why/what-it-brings.md)。

## 放下某一部分

| 要放下 | 这样做 | 留下什么 |
|---|---|---|
| 墙 | 从 `four-loops.toml` 里去掉 `syncs` 和 `shared`，然后运行 `four-loops page` | 词语、它们的论断、您的文件夹 |
| 某个想法的论断 | 删去它的 `CONCEPT.als`，然后为那个想法运行 `four-loops accept`：两件事都须由您来做 | 它的文字和它的墙 |
| 钩子 | 从 `.claude/settings.json` 里去掉它的条目 | 词汇页，每个智能体仍会读到 |
| 全部 | [悉数撤出](take-the-words-alone.md#悉数撤出) | 您的代码，原样不动 |

## 另见

- [您的第一个词](../tutorials/your-first-word.md)：拿一个示例，试试最小的那一部分。
- [各部分如何协作](../why/how-the-parts-work-together.md)：看看每一部分能查出什么。

<!-- translates 56519ac2441ff7ced75a2378543bc5f4acbf55fc -->
