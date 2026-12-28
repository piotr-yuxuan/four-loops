# 把术语表变成词条

照此做完，项目术语表里的定义便写进了您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的[词条](../reference/entry.md)，同一个想法不再两处各有定义，读取术语表的测试也照样通过。项目的各个想法是什么，若已有文字说明，例如 `docs/concepts.md` 这样的文件，或者 `AGENTS.md` 的某一部分，便用得着本篇。与智能体的一席谈，和[找出项目的概念](find-a-projects-concepts.md)里的并无二致；本篇只说不同之处，请先读那一篇。

示例是 `groceries`，它的 `docs/concepts.md` 给 *basket*（购物篮）、*pantry*（储藏柜）和 *order*（订单）下了定义。`AGENTS.md` 一开头，便指引每个智能体去读这个文件。

任何时候，一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都只有一段文字作数：

```mermaid
flowchart LR
  G["术语表作数，提议等候"] -->|"您认可"| E["词条作数，术语表只留链接和类型清单"]
  E -->|"它的代码搬进它的文件夹"| F["词条作数，哪些类型归它，由文件夹说明"]
```

## 请智能体把定义搬过去

与平常开谈一样，键入 `/concept-design`。智能体不会向您要词的清单，而是用术语表的原话，把定义一一搬进词条<sup>[📚](../lexicon.md#词条 "entry")</sup>的提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>；只有术语表里悬而未决、自相矛盾或缺漏的，才来问您。

词条的编排与术语表不同，各样东西如今在哪里，请照下表去找：

| 术语表里有的 | 去了哪里 |
|---|---|
| 一样东西是什么：“订单就是有人买下的东西” | *Words to use*（要用的词）之下，那个词的一行：`- order: what somebody has bought` |
| 它的用途，往往根本没有写 | 在 *Purpose*（用途）之下；若术语表从未写过，这个句子便出自智能体，它会照实告诉您 |
| 代码里类型或函数的清单 | 留在术语表里：词条里没有它的位置 |
| 一连串的情景 | 留在术语表里，只有词条要讲的那一个除外 |

## 读过删减之处，再认可

`four-loops accept` 只给您看词条，不给您看术语表，所以运行之前，请把智能体的最后一条消息与旧术语表对照着读：

- **它缩短或略去的句子**。定义冗长的，写进词条便要短些。
- **各个用途**，要读得最仔细：您可能是头一回见到。

## 从术语表里去掉定义

认可一份词条之后，请让智能体把术语表里相应的定义去掉，连同要用和要避开的词，换上指向词条的链接，此处是 `src/groceries/order/CONCEPT.md`。`AGENTS.md` 里凡是指向旧定义的行，也请它在同一次提交里改掉：它的最后一条消息已点出这些行。否则，下一个智能体想知道订单是什么，便会找到两个答案。

## 若有测试读取术语表

假设 `docs/concepts.md` 还列出了每个概念的类型，凡未列入的类型，有测试会拒绝：

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/groceries").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

请逐个概念来做，每做完一步，测试都会通过：

1. **只要 *Order* 的词条还在等候，便什么都别改**。作数的是术语表，测试照旧读它。
2. **认可之后，去掉 *Order* 的定义，留下它的类型清单**。代码还没有搬，哪些类型属于 *Order*，眼下只有那份清单说得出来，`CartTransaction` 和 `PurchaseStatus` 便在其中。
3. **等 *Order* 的代码[搬进自己的文件夹](bring-existing-code-under-its-concepts.md)，便把它的类型从清单里去掉**。这些类型归谁，如今由文件夹来说明。测试也在同一次提交里改，从此以文件夹为准：

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/groceries").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

测试只须在搬动第一个概念时这样改一次。等最后一个也搬好，术语表里剩下的，便是情景和不属于任何概念的东西。若您的代码仍旧[分层](in-a-project-cut-into-layers.md)，领域层以外的类型便一直留在清单上，术语表也就一直留着。

## 另见

- [改变概念的含义](change-what-a-concept-means.md)：您点头之后会怎样，又如何婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。
- [概念的词条](../reference/entry.md)：分哪几节，各写什么。

<!-- translates 54e43ec9f268d7fcf0db9a543d5a4f654824fb35 -->
