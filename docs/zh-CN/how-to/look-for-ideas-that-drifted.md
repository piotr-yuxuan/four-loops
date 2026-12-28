# 寻找漂移的想法

照此做完，您便知道项目的代码在哪里背离了词条<sup>[📚](../lexicon.md#词条 "entry")</sup>的含义，而名字上全看不出来：一个想法两个名字，两个想法共用一个名字，或者某个想法哪份词条也没有写到。词条已有定论的，当即修复；至多五个提问，留待您来回答。本篇只在有事时用得着：

- 某样东西之外，又添了同类的第二样，譬如自用的购物篮之外，又有了两人共用的；
- 迁移刚刚结束，其间新旧代码曾并存过；
- 您读着代码或程序的消息，已认不出词条里的那些想法。

不要养成习惯：若当作例行公事，这样通读一遍所得无几，不过是些辅助函数和重复的行。若只想知道哪些名字用了某个词，`four-loops ask <word>` 立时可答。four-loops 只读 Rust、Python 和 Clojure 里的名字，所以代码须用其中一种写成；代码要与词条对照，所以项目还须有词条。若还没有，请先[找出项目的概念](find-a-projects-concepts.md)。

示例是 `groceries`，原本只有一个购物篮，最近才可以两人共用。智能体唯恐弄坏原有的 `Basket`，便在旁边另写了 `BasketV2`：没有哪个词用错，也没有谁穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，可是同一个想法，如今有了两个类型。

## 启动

提交您的工作，在项目根目录启动 Claude Code，键入：

```text
/reader-of-meaning
```

项目若设置得早，那时还没有这个技能，Claude Code 便不认识，`four-loops init` 会[补上](update-what-init-gave.md)。

会话自会做下去，您不必守着。一个智能体寻找，另一个专驳前者的发现：

```mermaid
flowchart TD
  L["一个智能体读词条和所有名字，列出发现"] --> A{"另一个智能体逐一反驳。站得住吗？"}
  A -->|"否"| D["舍去"]
  A -->|"是"| E{"词条是否已说明哪个对？"}
  E -->|"是"| M["会话修复代码"]
  E -->|"否"| Q["向您提问，至多五个"]
```

<details><summary>两个智能体读什么，代价几何</summary>

第一个先读全部词条，再读顶层名字的清单；这份清单，您也可以自己打印：

```console
$ four-loops ask
...
src/groceries/basket/__init__.py:12 class Basket Basket
src/groceries/order/shared_shopping.py:9 class BasketV2 Order
...
```

代码它轻易不打开，只看名字可疑之处，以及有所决定的类型。第二个拿到这些发现，依据代码来反驳。项目越大，代价越高，究竟多少，至今尚未测量。

</details>

## 看看修好了什么

提交之前，请读 `git diff`。哪些是没有问您便修复的，会话会告诉您；唯有词条已经说明哪个对，它才这样做。若要改的不止寥寥数行，它便只说该做什么。

## 回答

会话点出的提问，请在 Claude 自己的对话框里逐个回答，何时回答都随您。每个提问都是一个小案例，有两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>。也可能一个都没有，那也很好：

```text
/open-questions
```

如何作答，如何改在终端作答，都见[回答提问](answer-a-question.md)。回答若改动词条，词条便等候您的认可<sup>[📚](../lexicon.md#认可 "accept")</sup>；若只涉及代码，便由智能体照您所说改好。

## 另见

- [命名建议](../reference/advice.md)：智能体用到一个词，会读到什么说明；还有全部名字的清单。
- [改变概念的含义](change-what-a-concept-means.md)：若回答改动了词条。

<!-- translates ffcd6bfa2bbc4de5610951bef807779a7a8ac682 -->
