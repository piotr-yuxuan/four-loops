# 把术语表变成词条

照此做完，项目术语表里的定义便写进了您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的[词条](../reference/entry.md)，没有哪个想法在两处各有定义，读取术语表的测试也照样通过。若已有一个文件，例如 `docs/concepts.md`，或者 `AGENTS.md` 的某一部分，说明了项目的各个想法是什么，便用得着本篇。与智能体的一席谈，就是[找出项目的概念](find-a-projects-concepts.md)里的那一席：请先读它，因为本篇只说不同之处。

示例是 `groceries`，它的 `docs/concepts.md` 给 *basket*（购物篮）、*pantry*（储藏柜）和 *order*（订单）下了定义。它的 `AGENTS.md` 开头几行，便让每个智能体去读那里。

任何时候，一个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都只有一段文字作数：

```mermaid
flowchart LR
  G["术语表作数，提议等候"] -->|"您认可"| E["词条作数，术语表只留链接和类型清单"]
  E -->|"它的代码搬进它的文件夹"| F["词条作数，哪些类型归它，由文件夹说明"]
```

## 请智能体把定义搬过去

像平常开谈那样，键入 `/concept-design`。智能体不向您要词的清单。它用术语表的原话，把每个定义搬进一份词条<sup>[📚](../lexicon.md#词条 "entry")</sup>的提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，只就术语表里悬而未决、自相矛盾或缺失之处来问您。

词条的布局与术语表不同，所以请到如今所在的地方去找每样东西：

| 术语表里有的 | 去了哪里 |
|---|---|
| 一样东西是什么：“订单就是某人买下的东西” | 在它那个词的一行，*Words to use*（要用的词）之下：`- order: what somebody has bought` |
| 它的用途，往往根本没有写 | 在 *Purpose*（用途）之下；若术语表从未写过，这个句子便出自智能体，它会照实告诉您 |
| 代码里类型或函数的清单 | 留在术语表里：词条没有放它的地方 |
| 一个接一个的情景 | 留在术语表里，只有词条要讲的那一个故事除外 |

## 读过删减之处，再认可

运行 `four-loops accept` 之前，请把智能体的最后一条消息与旧术语表对照着读，因为那条命令只给您看词条，不给您看术语表：

- **它缩短或略去的句子**。词条比冗长的定义要短。
- **各个用途**，请读得最仔细：它们可能是您从未见过的。

## 从术语表里去掉定义

认可一份词条之后，请让智能体把它的定义从术语表里去掉，连同要用和要避开的词，换上一个通往词条的链接，此处是 `src/groceries/order/CONCEPT.md`。在同一次提交里，`AGENTS.md` 中凡是通往旧定义的行，也请它改掉：智能体的最后一条消息已点出这些行。否则下一个智能体来问订单是什么，会找到两个答案。

## 若有测试读取术语表

假设 `docs/concepts.md` 还列出了每个概念的类型，并且有一个测试，会拒绝未列入的类型：

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/groceries").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

请一个概念一个概念地来，每一步之后测试都会通过：

1. **在 *Order* 的词条等候之时，什么都别改**。作数的是术语表，测试照旧读它。
2. **认可它之后，去掉 *Order* 的定义，留下它的类型清单**。代码还没有搬，哪些类型属于 *Order*，眼下只有那份清单说得出来，`CartTransaction` 和 `PurchaseStatus` 便在其中。
3. **当 *Order* 的代码[搬进自己的文件夹](bring-existing-code-under-its-concepts.md)时，把它的类型从清单里去掉**。它们归谁，如今由文件夹来说明。在同一次提交里改动测试，使它以文件夹所说为准：

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/groceries").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

测试只须这样改一次，在搬动第一个概念之时。等最后一个也搬好，术语表里剩下的，便是它的情景，以及不属于任何概念的东西。若您的代码留在[分层](in-a-project-cut-into-layers.md)里，领域层以外的类型便一直留在清单上，术语表也就一直留着。

## 另见

- [改变概念的含义](change-what-a-concept-means.md)：您点头之后会发生什么，以及如何婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。
- [概念的词条](../reference/entry.md)：各节，以及其中写什么。

<!-- translates 54e43ec9f268d7fcf0db9a543d5a4f654824fb35 -->
