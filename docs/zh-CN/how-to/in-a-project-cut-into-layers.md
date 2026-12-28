# 在分层的项目里

照此做完，每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都在您的某一层里有了自己的文件夹，您自己的分层测试也照旧通过。有些项目对代码放在哪里自有规矩：想法归一个文件夹，用例归一个，读写磁盘的又归一个；您的项目若是如此，便用得着本篇。请先照本篇做到搬动代码那一节之前，再去[找出项目的概念](find-a-projects-concepts.md)。

示例是 `groceries`，一个把商品装进购物篮的 Python 程序：

```text
src/groceries/__init__.py
src/groceries/domain/basket.py
src/groceries/domain/item.py
src/groceries/use_cases/fill_basket.py
src/groceries/infrastructure/shop_api.py
tests/test_layers.py
```

`domain/` 除了自身，不导入程序里的任何东西；`use_cases/` 导入另外两层。项目的 `AGENTS.md` 写明了这条规矩，测试也要求每个模块都归在某一层里：

```python
LAYERS = {"domain", "use_cases", "infrastructure"}


class Layers(unittest.TestCase):
    def test_every_module_lies_in_a_layer(self):
        package = Path("src/groceries")
        found = {file.relative_to(package).parts[0] for file in package.rglob("*.py")}
        self.assertEqual(found - LAYERS, {"__init__.py"})
```

最后要做成下图的样子。各层照旧，概念的文件夹都在领域层里，由用例把它们联系起来。一个箭头是一个导入，末端画叉的那一个，墙<sup>[📚](../lexicon.md#墙 "wall")</sup>会拒绝：

```mermaid
flowchart LR
  subgraph uses["use_cases/，即各个同步"]
    fill["fill_basket.py"]
  end
  subgraph infra["infrastructure/，在墙外"]
    api["shop_api.py"]
  end
  subgraph domain["domain/，即各个概念"]
    basket["basket/"]
    item["item/"]
    shared["shared/"]
  end
  fill --> basket
  fill --> api
  api --> item
  basket --x|"穿墙"| item
  basket --> shared
```

## 看看 four-loops 与您的规矩哪里不合

请读 `four-loops init` 打印的内容。它读不懂您的规矩，便把整个包当作概念的文件夹：

```console
$ four-loops init python
...
Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
...
```

智能体若照词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>办事，会把 *Item* 的代码放进 `src/groceries/item/`，结果过不了您自己的测试。

## 为每条路径选定一层

打开 `four-loops.toml`，把其中三条路径设为您的规矩容许的文件夹：

| 路径 | 设为 | 理由 |
|---|---|---|
| `concepts` | 领域层 | 您的想法本来就在那里 |
| `syncs` | 用例层 | 两个想法由用例联系起来，也只有用例可以同时导入两者 |
| `shared` | 领域层里专放纯粹的值的文件夹，若有的话 | 名字或路径本身没有含义，每个概念都可以用 |

`groceries` 还没有这样的文件夹，便先在领域层里定下名字；没有东西可放时，文件夹不必建：

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

再运行一次 `init`。它会重写词汇页，并吩咐 Claude Code，那里的词条<sup>[📚](../lexicon.md#词条 "entry")</sup>不许智能体写：

```console
$ four-loops init python
...
completed: .claude/settings.json
...
completed: AGENTS.md
...
$ four-loops check
claims: none
walls: 3 files and 3 imports read, 2 files in no concept's folder: src/groceries/domain/basket.py, src/groceries/domain/item.py
passed; nothing awaits the owner
```

<details><summary>原先已有词条</summary>

词条的文件夹也要搬过去：`git mv src/groceries/item src/groceries/domain/item`，再运行 `four-loops page`。

</details>

## 让词汇页与您的规矩口径一致

代码放在哪里，`AGENTS.md` 如今有两处文字在说：一是您的规矩，一是夹在两个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>之间的词汇页。请像智能体那样，把两处接连读一遍。词汇页写道：

```text
- No concept's folder imports another's. A reaction between concepts lives in `src/groceries/use_cases/`; a name, a path or
  another value without meaning lives in `src/groceries/domain/shared/`.
```

它只字不提 `infrastructure/`，也不说哪一层可以导入什么。这些您的规矩里都有，而且依然有效。标记之间的文字，下次运行 `four-loops page` 便会重写，所以一处也别改；请在您自己的文字里添几句，把两者接上：

```markdown
Every module lies in a layer of `src/groceries/`: `domain/`, `use_cases/` or `infrastructure/`.
`domain/` imports nothing of the other two. Within it, each concept has its folder, as the page below says.
```

再看看用来执行这些规矩的工具。上面的测试无须改动，须改的有两种：

- **用 `domain/*.py` 列出领域层模块的**，须连其中的文件夹一并查看，即 `domain/**/*.py`。
- **按文件名给模块命名的**，须把 `domain/item/__init__.py` 认作模块 `item`。

## 搬动代码，一次一个概念

[找出项目的概念](find-a-projects-concepts.md)，再予认可<sup>[📚](../lexicon.md#认可 "accept")</sup>。*Basket*（购物篮）和 *Item*（商品）的词条，便分别落在 `src/groceries/domain/basket/` 和 `src/groceries/domain/item/` 里，各挨着自己的代码：

```console
$ four-loops check
note: wall: src/groceries/domain/basket.py: the code of basket is not in its folder yet: 1 of its imports will cross a wall once it is src/groceries/domain/basket/__init__.py
note: wall: src/groceries/domain/item.py: the code of item is not in its folder yet: 0 of its imports will cross a wall once it is src/groceries/domain/item/__init__.py
...
passed; nothing awaits the owner
```

先搬不必修复导入的那一个：

```console
$ git mv src/groceries/domain/item.py src/groceries/domain/item/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

别处导入它，仍写 `groceries.domain.item`，所以这些导入一个也不必改，您的分层测试也照样通过。文件自身若有相对导入，则各添一个点：`from .shared import name` 改为 `from ..shared import name`。搬动的只是 *Item* 在领域层的部分，向店里查询商品的代码仍留在 `infrastructure/`。

再搬 *Basket*，它有一个导入须修复：

```console
$ git mv src/groceries/domain/basket.py src/groceries/domain/basket/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
error: wall: src/groceries/domain/basket/__init__.py:1: `groceries.domain.item.Item` crosses the wall between basket and item. ...
...
```

两个文件都在领域层里，您的分层规矩自然并无异议。墙分得更细，它要问：购物篮非得知道商品是什么吗？这个购物篮只问某件商品是否已在其中，所以装什么都行，那个导入便去掉了：

```python
class Basket[Item]:
    def __init__(self):
        self.items: list[Item] = []

    def put(self, item: Item):
        if item not in self.items:
            self.items.append(item)
```

用例两者都认识，照旧往里面放商品。其他情形见[修复穿墙的导入](mend-an-import-that-crosses-a-wall.md)。此后如何继续，何时停下，见[把已有代码归到概念之下](bring-existing-code-under-its-concepts.md)。

## 保留您自己的分层检查

它与 `four-loops check` 都要运行：两者各司其事，谁也替不了谁。路径照这样设置，墙管的是领域层之内，以及领域层与用例层之间：

| 导入 | 墙 | 您自己的规矩 |
|---|---|---|
| 从一个概念到另一个 | 拒绝 | 或许容许：两者都在领域层 |
| 从概念到用例 | 拒绝 | 也拒绝 |
| 从概念到 `infrastructure/` | 不置一词：那个文件夹不属于任何概念 | 拒绝 |
| 从用例到任何地方 | 容许 | 由它定 |
| 从 `infrastructure/` 到任何地方 | 不读：那个文件夹不在三条路径之下 | 由它定 |

检查<sup>[📚](../lexicon.md#检查 "check")</sup>报出的 `3 files and 3 imports read`，也因此没有算上 `infrastructure/`；智能体在那里添了什么名字，[钩子](../reference/hook.md)同样一言不发。`four-loops ask` 倒是会读那里：

```console
$ four-loops ask item
*Item* (src/groceries/domain/item/) owns *Item*: know an item again, whatever the shop calls it
names that hold it (methods and constants are not read):
src/groceries/domain/item/__init__.py:1: item (file, in Item)
src/groceries/domain/item/__init__.py:5: Item (class, in Item)
src/groceries/infrastructure/shop_api.py:6: fetch_item (function)
```

## 决定是否再往前走

您大可就此止步，不再往前。每个想法是什么意思，已有一处可查；要向店里问什么，则仍在另一处。若拿不定主意，就留着分层：不论怎样选，词条、论断<sup>[📚](../lexicon.md#论断 "claim")</sup>和提问都一样有用。

<details><summary>每个概念一个文件夹，贯穿各层，代价如何</summary>

那样一来，商品是什么，如何向店里查询，都在 `src/groceries/item/` 里。谁要改动一个想法，在一处便找得齐，墙也看得全。只是代价比照本篇来做更大：

- 凡是搬动的，每个导入都要改，代码和测试都不例外；
- 分层的规矩，以及督促项目守规矩的工具，须为每个文件夹的内部重写；
- 好几个概念都要用到的文件，例如打开数据库的那一个，须拆开，或在外面另寻去处。

这样做，还推翻了旁人当初有缘由的决定。智能体不应自作主张，也不应因为词汇页看似有此要求便动手：该由项目的负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>决定。

</details>

## 另见

- [概念之间的墙](../reference/walls.md)：谁可以导入谁，会读取哪些导入。
- [设置](../reference/settings.md)：那三条路径。

<!-- translates 4ef48ce246f93758af6a290a990eaec5af9a4f5d -->
