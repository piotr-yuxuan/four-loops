# 概念之間的牆

每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>有一個資料夾，彼此的資料夾互不匯入。這條規則就是牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，由 `four-loops check` 施行，管的是專案裡 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）原始檔的匯入。

```mermaid
flowchart TB
  syncs["同步<br/>src/syncs/"]
  subgraph concepts["各個概念"]
    direction LR
    order["src/order/"] x--x|"絕不"| basket["src/basket/"]
  end
  shared["共用資料夾<br/>src/shared/"]
  syncs -->|"可以匯入"| concepts
  syncs -->|"可以匯入"| shared
  concepts -->|"可以匯入"| shared
```

位於別處的程式碼，可以匯入以上各處；以上各處也可以匯入它，唯有 crate 或套件的[根](#誰可以匯入誰)所含的東西例外：三者之中，只有同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>可以匯入。

| 想知道 | 閱讀 |
|---|---|
| 檔案位於其中哪一處 | [檔案位於何處](#檔案位於何處) |
| 匯入允許與否，完整的規則 | [誰可以匯入誰](#誰可以匯入誰) |
| 哪些匯入找得到，哪些找不到 | [讀取什麼](#讀取什麼) |
| `check` 的錯誤或附註是什麼意思 | [穿牆錯誤的寫法](#穿牆錯誤的寫法)、[將會穿牆的匯入](#將會穿牆的匯入)、[資料夾旁邊的程式碼](#資料夾旁邊的程式碼)、[計數](#計數) |
| 伺服器怎樣施行牆 | [沒有 four-loops 的伺服器上的牆](#沒有-four-loops-的伺服器上的牆)、[脫節](#脫節) |

## 檔案位於何處

[設定](settings.md)指定同步的資料夾和共用值的資料夾。若[兩者都沒有指定](settings.md#只有詞語沒有牆)，專案便沒有牆，下文一概不適用。概念的資料夾，就是含有 `CONCEPT.md` 的資料夾。一個檔案只位於一處，依次看下列各項，取最先符合的：

1. 檔案上方最近的概念資料夾；
2. 同步的資料夾；
3. 共用資料夾；
4. 別處。

所以，`src/groceries/` 和 `src/groceries/basket/` 若都是概念的資料夾，`src/groceries/basket/page.rs` 便位於 *basket*（購物籃），兩者之間的匯入，不論哪個方向，都是穿牆。概念若僅為提議，周圍便還沒有牆，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>會[預告將來的牆](#將會穿牆的匯入)。

在 Clojure 中，檔案也算位於旁邊那個同名的資料夾裡：命名空間 `groceries.order` 只能從檔案現在的位置載入，所以 `src/groceries/order.clj` 算位於 `src/groceries/order/`。什麼也不必搬動。`syncs.clj` 和 `shared.clj` 也是如此。

一個概念只有一個資料夾。Clojure 概念的程式碼若分在 `src/clj/groceries/order/` 和 `src/cljs/groceries/order/` 兩處，便只有含 `CONCEPT.md` 的那個資料夾在牆內。請把 `.clj`、`.cljc` 和 `.cljs` 並排放在同一個原始檔資料夾之下。

## 誰可以匯入誰

| 檔案位於 | 另一個概念 | 同步 | 共用資料夾 | 別處 | 根所含的東西 |
|---|---|---|---|---|---|
| 概念的資料夾 | 穿牆 | 穿牆 | 可以 | 可以 | 穿牆 |
| 共用資料夾 | 穿牆 | 穿牆 | 可以 | 可以 | 穿牆 |
| 同步 | 可以 | 可以 | 可以 | 可以 | 可以 |
| 別處，例如 `main.rs` | 可以 | 可以 | 可以 | 可以 | 可以 |

**根**，指 crate 的 `lib.rs` 或 `main.rs`，或最上層套件的 `__init__.py`。根自身所含的東西，自有的也好，轉出的也好，都由 `crate::Payment` 或 `from groceries import Payment` 取得。其他一切都經由根進來，所以匯入整個根也算在內：`use crate::*`、`use crate as root`、`extern crate self as root`、`import groceries`、`from groceries import *`。

Clojure 沒有根，每個命名空間都以自己的全名取得：`src/groceries.clj` 和 `src/groceries/core.clj` 位於別處，與 `src/cli.rs` 一樣。

測試程式碼與其他程式碼一視同仁。

## 讀取什麼

**Rust**：以 `crate`、`self` 或 `super` 開頭的路徑，不論在 `use` 的樹裡、在型別和運算式裡，還是在巨集的 token 之間，`$crate` 也在內；以及 `extern crate self as <name>`。

- crate 的根，在檔案上方最近一個含有 `lib.rs` 或 `main.rs` 的資料夾裡。上方若沒有這種資料夾，檔案便不屬於任何 crate，也就沒有匯入。
- 路徑沿著檔案逐層往下找，即 `name.rs` 或 `name/mod.rs`，名字有幾層便找幾層，通向最後找到的檔案：`crate::order::session::Session` 通向 `src/order/session.rs`。路徑若不通向任何檔案，指的便是根所含的東西。
- 模組若連同主體寫在檔案裡，例如 `mod tests { ... }`，對 `super` 而言便多算一層，在巨集的 token 之間也一樣。
- `use` 的樹所引入的每個名字，各算一個匯入，行號取該名字開頭的那一行。

**Python**：`import` 和 `from ... import`，不論寫在哪裡，相對匯入和 `TYPE_CHECKING` 之下的匯入也在內。

- 絕對匯入，從檔案上方最近一個不含 `__init__.py` 的 `src/` 找起；若沒有，便從檔案所屬最上層套件的上一層資料夾找起。第一個名字在那裡找不到，便從專案的根找起，如 `from src.groceries.order import Payment`；仍找不到，便屬於別的函式庫，略去不計。
- 模組通向它的 `__init__.py`，沒有則通向它的檔案，再沒有則通向它的資料夾；資料夾裡若有 Python 原始檔，或有編譯為模組的 Rust 原始檔，便可以沒有 `__init__.py`。
- 寫在 `import` 之後，或寫在 `from` 與 `import` 之間的，是模組。模組若是 git 看不見的，例如自動產生的 `_version.py` 或編譯出來的 `.so`，則以其路徑所指為準。寫在 `from groceries import` 之後的名字，若不是 git 看得見的模組，便是 `groceries` 所含的名字。

**Clojure**：凡通向專案某個命名空間的名字，不論寫在檔案的哪裡。

- 命名空間憑頂層的 `ns` 尋找，凡是 git 在專案中看得見的原始檔都算，不論在哪個原始檔資料夾裡。`-` 與 `_` 視為同一個字元。若有幾個檔案宣告同一個命名空間，則看路徑開頭與匯入它的檔案有幾層資料夾相同，取層數最多的；層數若也相同，則取路徑排在最前的。命名空間若沒有檔案宣告，便屬於別的函式庫，略去不計。
- `ns` 中 `:require`、`:use`、`:require-macros` 和 `:use-macros` 所指名的，以及 `(require '...)` 和 `(use '...)` 所指名的，都是命名空間，用 `:as-alias` 時也一樣。寫在字首之後的，如 `[groceries [order :as order] basket]`，每個名字各算一個匯入。
- 寫在其他任何地方的符號，帶點的都算：未經 `require` 的 `groceries.order/pay`、`#'groceries.order/pay`、經 quote 引用的符號，或巨集主體裡的符號。斜線之前的是命名空間。
- 關鍵字若寫出命名空間的全名，而全名帶點，便算在內，如 `:groceries.order/paid`；對映表 `#:groceries.order{...}` 和 `:keys` 裡的名字也算。`::order/paid` 用的是別名，讀取的是該別名的 `require`。
- 名字的最後一段若以大寫字母開頭，便是類別，如 `groceries.order.Payment`、`groceries.order.Payment.` 或 `groceries.order.Payment/create`；`(:import (groceries.order Payment Order))` 或 `(import ...)` 所指名的，每一個也都是。git 若看得見路徑以其名字結尾的 Java 原始檔，類別便通向那個檔案；否則通向最後一段之前的命名空間。`$` 之後的部分略去。
- 讀取器條件式的每個分支都讀，如同分支就寫在條件式的位置上。

寫在 `(comment ...)` 裡或 `#_` 之後的，不算匯入。專案中若有名為 `comment` 或 `import` 的方法，則是程式碼，要讀：`(comment [this text] ...)` 寫在另一個形式之內，向量裡又沒有帶點的名字，便視為方法。傳給名為 `import` 的函式的參數，也同樣要讀。

**不讀取**以下各項，不論哪種語言：

- 經另一個檔案轉出的名字：匯入以首先通向之處為準；
- 程式執行時才匯入的（`importlib`），或憑文字匯入的（`include!`、`#[path = "..."]`）；
- 以已在作用域內的名字開頭的路徑，例如以子模組的名字開頭的 `basket::Basket`；
- 在 Python 中，經由已匯入的模組取得的屬性，例如 `import groceries.basket` 之後的 `groceries.order.Payment`；
- 各自獨立的 crate 和套件：若每個概念自成一個 crate，牆無從得知；
- 在 Clojure 中，由命名空間轉出的名字，`(def pay order/pay)`；憑路徑載入的檔案，`(load "order/session")`；由文字造出的名字，`(symbol "groceries.order" "pay")`；
- 在 Clojure 中，命名空間只有一個詞的關鍵字或符號，`:order/paid` 或 `order/pay`：與別名或普通的鍵無從分辨；
- 在 Clojure 中，傳給專案裡名為 `comment` 的函式的參數；
- 在 Clojure 中，git 看不見的命名空間，例如自動產生的；以及 `gen-class` 另行命名、與其命名空間不同名的類別；
- Java 原始檔的匯入、以字串引入的 JavaScript 模組，以及 EDN 檔案。

檔案若無法解析，能讀出多少便讀多少。註解或字串裡的路徑不算匯入，`pub(in crate::order)` 也不算，它什麼也沒有匯入。

## 穿牆錯誤的寫法

從一處穿牆通向另一處的所有匯入，合為一行，並說明這樣的東西該放在哪裡：

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

從一處通向另一處的匯入若有好幾個，這一行先寫數目，再逐一列出；在檔案的同一行裡出現兩次的，只寫一次。匯入所在的檔案和行若與前一個不同，便寫在匯入前面；檔案若相同，則只寫行，如 `:7`：

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

東西該放在哪裡，建議相同的各行排在一起，只由第一行寫出：某行若沒有寫建議，例如上面這一行，便以上方最近一個寫有建議的行為準。除此之外，各行依其第一個匯入的次序排列。給出什麼建議，視匯入通向何處而定：

| 匯入 | 東西該放在哪裡 |
|---|---|
| 從一個概念通向另一個概念 | 反應，放在同步裡；沒有含義的名字或值，放在共用資料夾裡；有含義的值，留在原處，由同步交過去 |
| 通向同步 | 參與反應的東西，放在同步裡，由同步把概念所需的交給它 |
| 從共用資料夾通向概念 | 用得著概念含義的東西，放在該概念的資料夾裡；若是反應，放在同步裡 |
| 通向根所含的東西 | 根若只是轉出，便放在東西本來所在之處，那裡的牆同樣有效；否則，放在其含義所屬的概念裡；沒有含義的，放在共用資料夾裡；若是反應，放在同步裡 |

## 將會穿牆的匯入

含有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md` 的資料夾，負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>一經認可<sup>[📚](../lexicon.md#認可 "accept")</sup>，便是概念的資料夾。匯入若今天還不穿牆，到那時卻會穿牆，便記一則附註，檢查不因此失敗。附註寫明有待認可的是哪個概念；若兩個都還沒有認可，則寫 `both`（兩者）：

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

附註的其餘部分與穿牆的錯誤相同：好幾個匯入也合為一行，各則附註的建議也只寫一次。搬動程式碼，宜趁認可之前，否則一經認可，檢查便會失敗。

## 資料夾旁邊的程式碼

只有 Rust 和 Python 才有這種情形：在 Clojure 中，這樣的檔案[本就位於資料夾裡](#檔案位於何處)。

在已有的專案裡，概念的程式碼起初往往位於其資料夾旁邊：`src/order.rs` 在 `src/order/` 旁邊，後者含有 `CONCEPT.md`。這樣的檔案，在負責人把它搬進去之前，算作位於別處。它匯入什麼都不算穿牆，匯入它也不算，只記一則附註：

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

這個數目，是假定每個概念的程式碼都已在自己的資料夾裡算出來的。在 Python 中，只要 `order/` 還沒有 `__init__.py`，它旁邊的 `order.py` 便是同樣的情形：這時 Python 自己載入的是 `order.py`。`syncs.rs` 或 `shared.rs` 若在其資料夾旁邊，也記同樣的附註。

概念若僅為提議，其資料夾旁邊的程式碼還不記附註。負責人認可之後才記，檢查卻不會失敗，因為這樣的程式碼仍然位於別處。

所以，不分資料夾的專案，可以逐個概念納入牆內。

## 計數

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

檔案數，計的是 git 看得見的 Rust、Python 和 Clojure 原始檔，位於設定所寫的 `concepts`、`syncs` 和 `shared` 這幾個資料夾之下，或[在其中某一個旁邊](#資料夾旁邊的程式碼)，例如 `src/syncs.rs`。匯入數，只計通向專案之內的。最後一個數目，計的是位於別處的檔案：既不在概念的資料夾裡，也不在同步的資料夾或共用資料夾裡。至多三個，便寫出名字；若超過三個，便是程式碼還等著搬動，只寫數目。

## 沒有 four-loops 的伺服器上的牆

`check` 自己就會施行牆。伺服器上若沒有 four-loops，Python 專案則另有辦法：`four-loops page` 還把牆寫成 import-linter 的契約，放在 `.four-loops/walls/import-linter.ini` 裡。檔案第一行寫明該在專案的根執行的命令：`lint-imports .four-loops/walls/import-linter.ini`；套件若位於 `src/` 裡，前面還有 `PYTHONPATH=src`。

先要有概念，又有契約可寫，才寫出這個檔案；有契約可寫，指某個概念的資料夾或共用資料夾含有 `__init__.py`。其他情形什麼也不寫，已有的檔案則保留。

import-linter 所見少於 `check`，應以 `check` 為準。它看不見沒有 `__init__.py` 的資料夾，也看不見只能從專案的根找到的匯入，如 `src.groceries.order`；一個概念的資料夾若位於另一個概念的資料夾之內，二者之間的契約，它不接受。概念的程式碼若仍在資料夾旁邊，它也同樣不禁止誰匯入。

## 脫節

`four-loops check` 拿這個檔案與 `four-loops page` 會寫出的內容相比，若有不同，便記一則附註，檢查不因此失敗。`four-loops page` 會重寫這個檔案，每次認可也會重寫，但遇到連結便不寫入，附註會指出是哪個連結。重寫之前，伺服器仍依從前的牆來判斷；某個套件若已改名，則以失敗告終，而對 four-loops 隻字不提。

<!-- translates ef876bc851312c081accdbe72263290f9e270fa2 -->
