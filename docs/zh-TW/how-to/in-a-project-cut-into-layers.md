# 在分層的專案裡

照此做完，每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都在您的某一層裡有了自己的資料夾，而您自己的分層測試照舊通過。專案對程式碼放在哪裡自有規矩時，用得著本篇：想法一個資料夾，使用案例一個，觸及磁碟的又一個。請在[找出專案的概念](find-a-projects-concepts.md)之前照著做，做到搬動程式碼那一節為止。

範例是 `groceries`，一個把商品裝進購物籃的 Python 程式：

```text
src/groceries/__init__.py
src/groceries/domain/basket.py
src/groceries/domain/item.py
src/groceries/use_cases/fill_basket.py
src/groceries/infrastructure/shop_api.py
tests/test_layers.py
```

`domain/` 除了自身，不匯入程式裡的任何東西。`use_cases/` 匯入另外兩層。專案的 `AGENTS.md` 是這樣說的，它的測試也要求每個模組都屬於某一層：

```python
LAYERS = {"domain", "use_cases", "infrastructure"}


class Layers(unittest.TestCase):
    def test_every_module_lies_in_a_layer(self):
        package = Path("src/groceries")
        found = {file.relative_to(package).parts[0] for file in package.rglob("*.py")}
        self.assertEqual(found - LAYERS, {"__init__.py"})
```

下圖便是您要到達的地方。各層照舊，概念的資料夾放在領域層裡，由使用案例把它們串連起來。每個箭頭是一個匯入，以叉號收尾的那一個，牆<sup>[📚](../lexicon.md#牆 "wall")</sup>會拒絕：

```mermaid
flowchart LR
  subgraph uses["use_cases/，即各個同步"]
    fill["fill_basket.py"]
  end
  subgraph infra["infrastructure/，在牆外"]
    api["shop_api.py"]
  end
  subgraph domain["domain/，即各個概念"]
    basket["basket/"]
    item["item/"]
    shared["shared/"]
  end
  fill --> basket
  fill --> api
  api --> item
  basket --x|"穿牆"| item
  basket --> shared
```

## 看看兩者在哪裡不合

請讀 `four-loops init` 印出的內容。它讀不懂您的規矩，便把整個套件當作概念的資料夾：

```console
$ four-loops init python
...
Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
...
```

代理人若照詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>辦事，會把 *Item* 的程式碼放進 `src/groceries/item/`，而您自己的測試會拒絕它。

## 為每條路徑選定一層

開啟 `four-loops.toml`，把其中三條路徑設為您的規矩容許的資料夾：

| 路徑 | 設為 | 因為 |
|---|---|---|
| `concepts` | 領域層 | 您的想法本來就在那裡 |
| `syncs` | 使用案例層 | 把兩個想法串連起來的正是使用案例，而且只有它可以同時匯入兩者 |
| `shared` | 領域層裡存放純粹的值的資料夾，若有的話 | 名字或路徑本身沒有含義，每個概念都可以用 |

`groceries` 還沒有存放純粹的值的資料夾。它在領域層裡定下一個名字，在有東西放進去之前，這個資料夾不必存在：

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

然後再次執行 `init`。它重寫詞彙頁，並告訴 Claude Code，不許代理人寫那裡的詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>：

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

<details><summary>已經有了一些詞條</summary>

把它們的資料夾也搬過去：`git mv src/groceries/item src/groceries/domain/item`，然後執行 `four-loops page`。

</details>

## 讓詞彙頁與您的規矩口徑一致

關於程式碼放在哪裡，`AGENTS.md` 如今有兩段文字：您的規矩，以及夾在兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>之間的詞彙頁。請像代理人那樣，把它們一前一後讀一遍。詞彙頁說：

```text
- No concept's folder imports another's. A reaction between concepts lives in `src/groceries/use_cases/`; a name, a path or
  another value without meaning lives in `src/groceries/domain/shared/`.
```

它從不提 `infrastructure/`，也不提哪一層可以匯入什麼。您的規矩提到了，並且依然有效。標記之間什麼也別改，因為下一次 `four-loops page` 會把它重寫。請在您自己的文字裡，添上串連兩者的話：

```markdown
Every module lies in a layer of `src/groceries/`: `domain/`, `use_cases/` or `infrastructure/`.
`domain/` imports nothing of the other two. Within it, each concept has its folder, as the page below says.
```

然後看看那些執行您的規矩的工具。上面的測試無須改動。有兩種須改：

- **用 `domain/*.py` 列出領域層模組的**，也須往其中的資料夾裡看，即 `domain/**/*.py`。
- **以檔名稱呼模組的**，須把 `domain/item/__init__.py` 認作模組 `item`。

## 搬動程式碼，一次一個概念

[找出專案的概念](find-a-projects-concepts.md)，並認可<sup>[📚](../lexicon.md#認可 "accept")</sup>它們。於是 *Basket*（購物籃）和 *Item*（商品）的詞條分別在 `src/groceries/domain/basket/` 和 `src/groceries/domain/item/` 裡，各在自己的程式碼旁邊：

```console
$ four-loops check
note: wall: src/groceries/domain/basket.py: the code of basket is not in its folder yet: 1 of its imports will cross a wall once it is src/groceries/domain/basket/__init__.py
note: wall: src/groceries/domain/item.py: the code of item is not in its folder yet: 0 of its imports will cross a wall once it is src/groceries/domain/item/__init__.py
...
passed; nothing awaits the owner
```

先搬沒有匯入須修復的那一個：

```console
$ git mv src/groceries/domain/item.py src/groceries/domain/item/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

在匯入它的一方看來，它仍是 `groceries.domain.item`，所以這些匯入一個也不必改，您的分層測試也照樣通過。檔案自身若有相對匯入，則各添一個點：`from .shared import name` 變為 `from ..shared import name`。搬動的只是 *Item* 在領域層的部分。向店裡查詢商品，仍留在 `infrastructure/`。

再搬 *Basket*，它有一個匯入須修復：

```console
$ git mv src/groceries/domain/basket.py src/groceries/domain/basket/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
error: wall: src/groceries/domain/basket/__init__.py:1: `groceries.domain.item.Item` crosses the wall between basket and item. ...
...
```

您的分層對此並無異議，因為兩個檔案都在領域層裡。牆分得更細：它問的是，購物籃是否非得知道商品是什麼。這一個只問自己是否已經裝著某件商品，所以裝什麼都行，那個匯入便去掉了：

```python
class Basket[Item]:
    def __init__(self):
        self.items: list[Item] = []

    def put(self, item: Item):
        if item not in self.items:
            self.items.append(item)
```

使用案例兩者都認識，照舊往裡面放商品。其他情形見[修復穿牆的匯入](mend-an-import-that-crosses-a-wall.md)。此後如何繼續，何時停下，見[把既有程式碼歸到概念之下](bring-existing-code-under-its-concepts.md)。

## 保留您自己的分層檢查

讓它與 `four-loops check` 並行：兩者各司其事，誰也替不了誰。照這樣設定路徑，牆管的是領域層之內，以及領域層與使用案例層之間：

| 匯入 | 牆 | 您自己的規矩 |
|---|---|---|
| 從一個概念到另一個 | 拒絕 | 或許容許：兩者都在領域層 |
| 從概念到使用案例 | 拒絕 | 也拒絕 |
| 從概念到 `infrastructure/` | 不置一詞：那個資料夾不屬於任何概念 | 拒絕 |
| 從使用案例到任何地方 | 容許 | 由它決定 |
| 從 `infrastructure/` 到任何地方 | 不讀：那個資料夾不在三條路徑之下 | 由它決定 |

檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>給出的計數 `3 files and 3 imports read`，也因此沒有算上 `infrastructure/`；代理人在那裡添了什麼名字，[掛鉤](../reference/hook.md)也一言不發。`four-loops ask` 倒是會讀它：

```console
$ four-loops ask item
*Item* (src/groceries/domain/item/) owns *Item*: know an item again, whatever the shop calls it
names that hold it (methods and constants are not read):
src/groceries/domain/item/__init__.py:1: item (file, in Item)
src/groceries/domain/item/__init__.py:5: Item (class, in Item)
src/groceries/infrastructure/shop_api.py:6: fetch_item (function)
```

## 決定是否再往前走

您大可從此停在這裡。每個想法是什麼意思，已有一處可尋；每個想法要向店裡問什麼，則仍在另一處。若拿不定主意，就留著分層：不論怎樣選，詞條、論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>和提問對您同樣有用。

<details><summary>讓每個概念有一個貫穿各層的資料夾，須付出什麼</summary>

`src/groceries/item/` 裡，既有商品是什麼，也有如何向店裡查詢它。誰要改動一個想法，便能在一處找到它的全部，牆也看得見它的全部。代價則比依本篇去做來得大：

- 搬動之物的每個匯入都要改，程式碼裡如此，測試裡也如此；
- 分層的規矩，以及用來約束專案遵守它們的東西，須為每個資料夾的內部重寫；
- 同時服務好幾個概念的檔案，例如開啟資料庫的那一個，須拆開，或在外面另尋去處。

這也推翻了某人有緣由才作出的決定。代理人不應擅自這樣做，也不應因為詞彙頁看似有此要求就去做：該由專案的負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>決定。

</details>

## 另見

- [概念之間的牆](../reference/walls.md)：什麼可以匯入什麼，讀取哪些匯入。
- [設定](../reference/settings.md)：那三條路徑。

<!-- translates 4ef48ce246f93758af6a290a990eaec5af9a4f5d -->
