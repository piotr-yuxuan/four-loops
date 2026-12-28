# 在分層的專案裡

照此做完，每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都在您的某一層裡有了自己的資料夾，您自己的分層測試也照舊通過。有些專案對程式碼放在哪裡自有規矩：想法歸一個資料夾，使用案例歸一個，讀寫磁碟的又歸一個；您的專案若是如此，便用得著本篇。請先照本篇做到搬動程式碼那一節之前，再去[找出專案的概念](find-a-projects-concepts.md)。

範例是 `groceries`，一個把商品裝進購物籃的 Python 程式：

```text
src/groceries/__init__.py
src/groceries/domain/basket.py
src/groceries/domain/item.py
src/groceries/use_cases/fill_basket.py
src/groceries/infrastructure/shop_api.py
tests/test_layers.py
```

`domain/` 除了自身，不匯入程式裡的任何東西；`use_cases/` 匯入另外兩層。專案的 `AGENTS.md` 寫明了這條規矩，測試也要求每個模組都歸在某一層裡：

```python
LAYERS = {"domain", "use_cases", "infrastructure"}


class Layers(unittest.TestCase):
    def test_every_module_lies_in_a_layer(self):
        package = Path("src/groceries")
        found = {file.relative_to(package).parts[0] for file in package.rglob("*.py")}
        self.assertEqual(found - LAYERS, {"__init__.py"})
```

最後要做成下圖的樣子。各層照舊，概念的資料夾都在領域層裡，由使用案例把它們串連起來。一個箭頭是一個匯入，末端畫叉的那一個，牆<sup>[📚](../lexicon.md#牆 "wall")</sup>會拒絕：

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

## 看看 four-loops 與您的規矩哪裡不合

請讀 `four-loops init` 印出的內容。它讀不懂您的規矩，便把整個套件當作概念的資料夾：

```console
$ four-loops init python
...
Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
...
```

代理人若照詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>辦事，會把 *Item* 的程式碼放進 `src/groceries/item/`，結果過不了您自己的測試。

## 為每條路徑選定一層

開啟 `four-loops.toml`，把其中三條路徑設為您的規矩容許的資料夾：

| 路徑 | 設為 | 理由 |
|---|---|---|
| `concepts` | 領域層 | 您的想法本來就在那裡 |
| `syncs` | 使用案例層 | 兩個想法由使用案例串連起來，也只有使用案例可以同時匯入兩者 |
| `shared` | 領域層裡專放純粹的值的資料夾，若有的話 | 名字或路徑本身沒有含義，每個概念都可以用 |

`groceries` 還沒有這樣的資料夾，便先在領域層裡定下名字；沒有東西可放時，資料夾不必建：

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

再執行一次 `init`。它會重寫詞彙頁，並吩咐 Claude Code，那裡的詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>不許代理人寫：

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

<details><summary>原先已有詞條</summary>

詞條的資料夾也要搬過去：`git mv src/groceries/item src/groceries/domain/item`，再執行 `four-loops page`。

</details>

## 讓詞彙頁與您的規矩口徑一致

程式碼放在哪裡，`AGENTS.md` 如今有兩處文字在說：一是您的規矩，一是夾在兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>之間的詞彙頁。請像代理人那樣，把兩處接連讀一遍。詞彙頁寫道：

```text
- No concept's folder imports another's. A reaction between concepts lives in `src/groceries/use_cases/`; a name, a path or
  another value without meaning lives in `src/groceries/domain/shared/`.
```

它隻字不提 `infrastructure/`，也不說哪一層可以匯入什麼。這些您的規矩裡都有，而且依然有效。標記之間的文字，下次執行 `four-loops page` 便會重寫，所以一處也別改；請在您自己的文字裡添幾句，把兩者接上：

```markdown
Every module lies in a layer of `src/groceries/`: `domain/`, `use_cases/` or `infrastructure/`.
`domain/` imports nothing of the other two. Within it, each concept has its folder, as the page below says.
```

再看看用來落實這些規矩的工具。上面的測試無須改動，須改的有兩種：

- **用 `domain/*.py` 列出領域層模組的**，須連其中的資料夾一併查看，即 `domain/**/*.py`。
- **依檔名為模組命名的**，須把 `domain/item/__init__.py` 認作模組 `item`。

## 搬動程式碼，一次一個概念

[找出專案的概念](find-a-projects-concepts.md)，再予認可<sup>[📚](../lexicon.md#認可 "accept")</sup>。*Basket*（購物籃）和 *Item*（商品）的詞條，便分別落在 `src/groceries/domain/basket/` 和 `src/groceries/domain/item/` 裡，各挨著自己的程式碼：

```console
$ four-loops check
note: wall: src/groceries/domain/basket.py: the code of basket is not in its folder yet: 1 of its imports will cross a wall once it is src/groceries/domain/basket/__init__.py
note: wall: src/groceries/domain/item.py: the code of item is not in its folder yet: 0 of its imports will cross a wall once it is src/groceries/domain/item/__init__.py
...
passed; nothing awaits the owner
```

先搬不必修復匯入的那一個：

```console
$ git mv src/groceries/domain/item.py src/groceries/domain/item/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

別處匯入它，仍寫 `groceries.domain.item`，所以這些匯入一個也不必改，您的分層測試也照樣通過。檔案自身若有相對匯入，則各添一個點：`from .shared import name` 改為 `from ..shared import name`。搬動的只是 *Item* 在領域層的部分，向店裡查詢商品的程式碼仍留在 `infrastructure/`。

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

兩個檔案都在領域層裡，您的分層規矩自然並無異議。牆分得更細，它要問：購物籃非得知道商品是什麼嗎？這個購物籃只問某件商品是否已在其中，所以裝什麼都行，那個匯入便去掉了：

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

它與 `four-loops check` 都要執行：兩者各司其事，誰也替不了誰。路徑照這樣設定，牆管的是領域層之內，以及領域層與使用案例層之間：

| 匯入 | 牆 | 您自己的規矩 |
|---|---|---|
| 從一個概念到另一個 | 拒絕 | 或許容許：兩者都在領域層 |
| 從概念到使用案例 | 拒絕 | 也拒絕 |
| 從概念到 `infrastructure/` | 不置一詞：那個資料夾不屬於任何概念 | 拒絕 |
| 從使用案例到任何地方 | 容許 | 由它決定 |
| 從 `infrastructure/` 到任何地方 | 不讀：那個資料夾不在三條路徑之下 | 由它決定 |

檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>報出的 `3 files and 3 imports read`，也因此沒有算上 `infrastructure/`；代理人在那裡添了什麼名字，[掛鉤](../reference/hook.md)同樣一言不發。`four-loops ask` 倒是會讀那裡：

```console
$ four-loops ask item
*Item* (src/groceries/domain/item/) owns *Item*: know an item again, whatever the shop calls it
names that hold it (methods and constants are not read):
src/groceries/domain/item/__init__.py:1: item (file, in Item)
src/groceries/domain/item/__init__.py:5: Item (class, in Item)
src/groceries/infrastructure/shop_api.py:6: fetch_item (function)
```

## 決定是否再往前走

您大可就此止步，不再往前。每個想法是什麼意思，已有一處可查；要向店裡問什麼，則仍在另一處。若拿不定主意，就留著分層：不論怎樣選，詞條、論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>和提問都一樣有用。

<details><summary>每個概念一個資料夾，貫穿各層，代價如何</summary>

那樣一來，商品是什麼，如何向店裡查詢，都在 `src/groceries/item/` 裡。誰要改動一個想法，在一處便找得齊，牆也看得全。只是代價比依本篇去做來得大：

- 凡是搬動的，每個匯入都要改，程式碼和測試都不例外；
- 分層的規矩，以及督促專案守規矩的工具，須為每個資料夾的內部重寫；
- 好幾個概念都要用到的檔案，例如開啟資料庫的那一個，須拆開，或在外面另尋去處。

這樣做，還推翻了旁人當初有緣由的決定。代理人不應自作主張，也不應因為詞彙頁看似有此要求便動手：該由專案的負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>決定。

</details>

## 另見

- [概念之間的牆](../reference/walls.md)：誰可以匯入誰，會讀取哪些匯入。
- [設定](../reference/settings.md)：那三條路徑。

<!-- translates 165fd9ed9ec1f525e5704a2e4b42a66cd3eb9f84 -->
