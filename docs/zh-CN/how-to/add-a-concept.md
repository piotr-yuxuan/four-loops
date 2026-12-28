# 给已有概念的项目添加概念

照此做完，您的项目便多了一份您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的[词条](../reference/entry.md)，每个智能体都能在 `AGENTS.md` 的词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>里找到它那一行。项目已有概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，而其中一个想法还没有词条<sup>[📚](../lexicon.md#词条 "entry")</sup>时，用得着本篇。若项目一个概念也没有，请先[找出项目的概念](find-a-projects-concepts.md)；若要改动已有的概念，请看[改变概念的含义](change-what-a-concept-means.md)。

示例是 `groceries`，它已有 *Basket*（购物篮）和 *Order*（订单）的词条。您认可它们已有些时日，如今想让程序知道家里已经有了什么。

## 说出想法的名字

在项目根目录启动 Claude Code，键入命令时，一并说出想法的名字和用途：

> /concept-design Pantry：家里已有什么，免得买重，也免得漏买

项目无须再次运行 `four-loops init`。智能体找得到已有的词条，所以不会再问您整个项目有哪些词。它会读这些词条，也读涉及家中存货的代码；从前的智能体或许在那里留下过 `InventoryService` 或 `StockManager`。

## 评断案例

在[智能体向您提出的每个案例](find-a-projects-concepts.md#一次评断一个案例)里，选出合您本意的结局<sup>[📚](../lexicon.md#结局 "ending")</sup>。案例一次一个，先来的是落在新想法与其他想法边界<sup>[📚](../lexicon.md#边界 "edge")</sup>上的：订单送达时，储藏柜是自动收下其中的商品，还是等有人放好了才算？

智能体在新文件夹 `src/groceries/pantry/` 里写下一份提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>：`CONCEPT.proposed.md`；若有句子可以拿来检验，另有 `CONCEPT.proposed.als`。在 Clojure 里，*Shopping list* 这类两个词的概念，文件夹是 `shopping_list/`，命名空间则是 `groceries.shopping-list`。您的回答改动到哪份词条，它就在哪份旁边也写一份提议。您认可过的词条，在您开口之前，一份也不会变。

## 在终端认可

运行检查<sup>[📚](../lexicon.md#检查 "check")</sup>最后一行给出的命令，一如[初次那一席谈的收尾](find-a-projects-concepts.md#在终端收尾)：

```console
$ four-loops check
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

随后运行它打印的那一行 `git` 命令。`AGENTS.md` 的词汇页里，*Pantry*（储藏柜）那一行原先只有名字，如今说明了它的用途，智能体可以动手写它的代码了。

## 或者自己写词条

在新文件夹里写一份 `CONCEPT.md`，先运行 `four-loops page`，再运行 `four-loops accept`。[概念的词条](../reference/entry.md)给出一份完整的，可以照着起头，并列出必需的各节。

## 另见

- [把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)：项目里若已有这个新想法的代码。
- [什么将会穿墙](../reference/walls.md#将会穿墙的导入)：您点头之前须修复的导入。

<!-- translates c3ab876c580f77ab521befeab7ace7abf4a646fe -->
