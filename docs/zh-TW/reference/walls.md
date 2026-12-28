# 概念之間的牆

每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>有一個資料夾，任何概念的資料夾都不匯入另一個概念的資料夾。牆<sup>[📚](../lexicon.md#牆 "wall")</sup>就是這條規則，由 `four-loops check` 施行於專案的 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）原始檔的匯入。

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

位於別處的，可以匯入以上所有各處；以上各處也可以匯入它，只有 crate 或套件的[根](#誰可以匯入誰)所含的東西例外：以上三者之中，只有同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>可以匯入它。

| 想知道 | 閱讀 |
|---|---|
| 一個檔案位於其中哪一處 | [檔案位於何處](#檔案位於何處) |
| 一個匯入是否允許，完整的規則 | [誰可以匯入誰](#誰可以匯入誰) |
| 哪些匯入找得到，哪些找不到 | [讀取什麼](#讀取什麼) |
| `check` 的一則錯誤或附註說的是什麼 | [穿牆的錯誤說什麼](#穿牆的錯誤說什麼)、[將會穿牆的匯入](#將會穿牆的匯入)、[資料夾旁邊的程式碼](#資料夾旁邊的程式碼)、[計數](#計數) |
| 伺服器怎樣施行牆 | [沒有 four-loops 的伺服器上的牆](#沒有-four-loops-的伺服器上的牆)、[脫節](#脫節) |

## 檔案位於何處

[設定](settings.md)指定同步的資料夾和共用值的資料夾。[兩者都沒有指定](settings.md#只有詞語沒有牆)時，專案沒有牆，以下各節都不適用於它。概念的資料夾，就是含有 `CONCEPT.md` 的資料夾。一個檔案只位於一處，即以下各項中最先符合的一項：

1. 它上方最近的概念的資料夾；
2. 同步的資料夾；
3. 共用資料夾；
4. 別處。

所以，`src/groceries/` 和 `src/groceries/basket/` 若都是概念的資料夾，`src/groceries/basket/page.rs` 便位於 *basket*（購物籃），兩者之間的匯入，不論哪個方向，都是穿牆。僅為提議的概念，周圍還沒有牆，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>會[告知將來的牆](#將會穿牆的匯入)。

在 Clojure 中，檔案也算位於它旁邊那個同名的資料夾裡：`src/groceries/order.clj` 位於 `src/groceries/order/`，因為命名空間 `groceries.order` 只能從那裡載入。什麼也不必搬動。`syncs.clj` 和 `shared.clj` 也是如此。

一個概念只有一個資料夾。Clojure 的概念，程式碼若分在 `src/clj/groceries/order/` 和 `src/cljs/groceries/order/` 兩處，牆內便只有含 `CONCEPT.md` 的那個資料夾裡的東西。請把 `.clj`、`.cljc` 和 `.cljs` 並排放在同一個原始檔資料夾之下。

## 誰可以匯入誰

| 檔案位於 | 另一個概念 | 同步 | 共用資料夾 | 別處 | 根所含的東西 |
|---|---|---|---|---|---|
| 概念的資料夾 | 穿牆 | 穿牆 | 可以 | 可以 | 穿牆 |
| 共用資料夾 | 穿牆 | 穿牆 | 可以 | 可以 | 穿牆 |
| 同步 | 可以 | 可以 | 可以 | 可以 | 可以 |
| 別處，例如 `main.rs` | 可以 | 可以 | 可以 | 可以 | 可以 |

**根**，是 crate 的 `lib.rs` 或 `main.rs`，或最上層的套件的 `__init__.py`。它自身所含的東西，不論是自有的還是轉出的，都由 `crate::Payment` 或 `from groceries import Payment` 取得。整個根也算在內，因為其他一切都經由它進來：`use crate::*`、`use crate as root`、`extern crate self as root`、`import groceries`、`from groceries import *`。

在 Clojure 中沒有什麼是根，因為每個命名空間都以自己的全名取得：`src/groceries.clj` 和 `src/groceries/core.clj` 位於別處，與 `src/cli.rs` 一樣。

測試程式碼與其他程式碼一視同仁。

## 讀取什麼

**Rust**：以 `crate`、`self` 或 `super` 開頭的路徑，不論在 `use` 的樹裡、在型別和運算式裡，還是在巨集的 token 之間，`$crate` 也在內；以及 `extern crate self as <name>`。

- crate 的根，在檔案上方最近的、含有 `lib.rs` 或 `main.rs` 的資料夾裡。上方沒有這種資料夾的檔案不屬於任何 crate，也就沒有匯入。
- 路徑沿著檔案往下走，即 `name.rs` 或 `name/mod.rs`，名字有多深便走多深。它通向最後找到的檔案：`crate::order::session::Session` 通向 `src/order/session.rs`。不通向任何檔案的路徑，指的是根所含的東西。
- 連同主體一起寫在檔案裡的模組，例如 `mod tests { ... }`，對 `super` 而言多算一層，在巨集的 token 之間也一樣。
- `use` 的樹所引入的每個名字，各算一個匯入，其行就是該名字開始的那一行。

**Python**：`import` 和 `from ... import`，不論寫在哪裡，相對匯入和 `TYPE_CHECKING` 之下的匯入也在內。

- 絕對匯入，從檔案上方最近的、不含 `__init__.py` 的 `src/` 找起；沒有這樣的資料夾，便從檔案所屬的最上層的套件的上一層資料夾找起。第一個名字在那裡找不到的，從專案的根找起，如 `from src.groceries.order import Payment`；第一個名字在那裡也找不到的，屬於別的函式庫，略去不計。
- 模組通向它的 `__init__.py`，沒有則通向它的檔案，再沒有則通向它的資料夾，資料夾若含有 Python 原始檔，或含有編譯為模組的 Rust 原始檔，可以不含 `__init__.py`。
- 寫在 `import` 之後，或寫在 `from` 與 `import` 之間的，是模組。git 看不見的模組，例如自動產生的 `_version.py` 或編譯出來的 `.so`，就位於其路徑所說之處。寫在 `from groceries import` 之後的名字，若不是 git 看得見的模組，便是 `groceries` 所含的名字。

**Clojure**：凡通向專案某個命名空間的名字，不論寫在檔案的哪裡。

- 命名空間憑原始檔的 `ns` 找到，即 git 在專案中看得見的原始檔裡位於頂層的 `ns`，不論檔案在哪個原始檔資料夾裡。`-` 與 `_` 視為同一個字元。若有幾個檔案宣告同一個命名空間，以路徑開頭與匯入它的檔案相同的資料夾最多的那個為準，再相同則取路徑排在最前的。沒有檔案宣告的命名空間，屬於別的函式庫，略去不計。
- `ns` 中 `:require`、`:use`、`:require-macros` 和 `:use-macros` 所指名的，以及 `(require '...)` 和 `(use '...)` 所指名的，都是命名空間，用 `:as-alias` 時也一樣。寫在字首之後的，如 `[groceries [order :as order] basket]`，每個名字各算一個匯入。
- 在其他任何地方，含有點的符號都算：沒有 `require` 的 `groceries.order/pay`、`#'groceries.order/pay`、被引用的符號，或巨集的主體裡的符號。斜線之前的是命名空間。
- 以含有點的命名空間全名寫成的關鍵字算在內，如 `:groceries.order/paid`；對映表 `#:groceries.order{...}` 和 `:keys` 裡的名字也算。`::order/paid` 是用別名寫的，讀取的是該別名的 `require`。
- 類別，是最後一段以大寫字母開頭的名字，如 `groceries.order.Payment`、`groceries.order.Payment.` 或 `groceries.order.Payment/create`，以及 `(:import (groceries.order Payment Order))` 或 `(import ...)` 所指名的每一個。git 若看得見路徑以其名字結尾的 Java 原始檔，類別便通向那個檔案；否則通向最後一段之前的命名空間。`$` 之後的部分略去。
- 讀取器條件式的每個分支都讀，如同分支就寫在條件式的位置上。

寫在 `(comment ...)` 裡或 `#_` 之後的，不算匯入。專案中名為 `comment` 或 `import` 的方法是程式碼，要讀：寫在另一個形式之內的 `(comment [this text] ...)` 視為方法，只要向量裡沒有含點的名字。名為 `import` 的函式所得的參數，也同樣要讀。

**不讀取**以下各項，不論哪種語言：

- 由另一個檔案轉出的名字：匯入通向何處，以它首先通向的地方為準；
- 程式執行時才作的匯入（`importlib`），或憑文字所作的匯入（`include!`、`#[path = "..."]`）；
- 以已在作用域內的名字開頭的路徑，例如以子模組的名字開頭的 `basket::Basket`；
- 在 Python 中，經由已匯入的模組取得的屬性，例如 `import groceries.basket` 之後的 `groceries.order.Payment`；
- 各自獨立的 crate 和套件：每個概念自成一個 crate 的做法，牆並不知道；
- 在 Clojure 中，由命名空間轉出的名字，`(def pay order/pay)`；憑路徑載入的檔案，`(load "order/session")`；由文字造出的名字，`(symbol "groceries.order" "pay")`；
- 在 Clojure 中，命名空間只有一個詞的關鍵字或符號，`:order/paid` 或 `order/pay`：無從分辨它與別名或普通的鍵；
- 在 Clojure 中，專案里名為 `comment` 的函式所得的參數；
- 在 Clojure 中，git 看不見的命名空間，例如自動產生的；以及 `gen-class` 另行命名、與其命名空間不同名的類別；
- Java 原始檔的匯入、以字串引入的 JavaScript 模組，以及 EDN 檔案。

無法解析的檔案，能讀出多少便讀多少。註解或字串裡的路徑不算匯入，`pub(in crate::order)` 也不算，它什麼也沒有匯入。

## 穿牆的錯誤說什麼

從一處穿牆通向另一處的所有匯入，合為一行，並說明這樣的東西該放在哪裡：

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

從一處通向另一處的匯入若有好幾個，這一行先給出數目，再逐一寫出；在檔案的同一行裡出現兩次的，只寫一次。一個匯入的檔案和行若與前一個不同，便寫在它前面；檔案相同時，只寫行，如 `:7`：

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

關於東西該放在哪裡，建議相同的各行排在一起，由其中第一行寫出建議：沒有寫出建議的一行，例如上面這一行，以它上方最近的、寫有建議的那一行為準。除此之外，各行按其第一個匯入的次序排列。給出什麼建議，取決於匯入通向何處：

| 匯入 | 東西該放在哪裡 |
|---|---|
| 從一個概念通向另一個概念 | 反應，放在同步裡；沒有含義的名字或值，放在共用資料夾裡；有含義的值，留在原處，由同步交過去 |
| 通向同步 | 參與反應的東西，放在同步裡，由同步把概念所需的交給它 |
| 從共用資料夾通向概念 | 需要概念的含義的東西，放在該概念的資料夾裡；若是反應，放在同步裡 |
| 通向根所含的東西 | 根若只是把它轉出，便放在它本來所在之處，在那裡牆同樣有效；否則，放在它的含義所屬的概念裡；沒有含義的，放在共用資料夾裡；若是反應，放在同步裡 |

## 將會穿牆的匯入

含有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md` 的資料夾，負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>一經認可<sup>[📚](../lexicon.md#認可 "accept")</sup>，便是概念的資料夾。今天還不穿牆、到那時將會穿牆的匯入，得到一則附註，不使檢查失敗。附註寫出有待認可的概念；兩個都還沒有認可時，則寫 `both`（兩者）：

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

附註的其餘部分與穿牆的錯誤相同，好幾個匯入也合為一行，建議在各則附註中也像在各則錯誤中那樣只寫一次。這正是在認可之前搬動程式碼的時機，否則認可會使檢查失敗。

## 資料夾旁邊的程式碼

只有 Rust 和 Python 才有這種情形：在 Clojure 中，這樣的檔案[本就位於資料夾裡](#檔案位於何處)。

在已有的專案裡，概念的程式碼起初往往位於其資料夾旁邊：`src/order.rs` 在 `src/order/` 旁邊，後者含有 `CONCEPT.md`。這樣的檔案算作位於別處，直到負責人把它搬進去。它匯入什麼都不是穿牆，通向它的匯入也不是，它只得到一則附註：

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

計算這個數目時，假定每個概念的程式碼都已經在自己的資料夾裡。在 Python 中，`order/` 旁邊的 `order.py` 也是同樣的情形，只要 `order/` 還沒有 `__init__.py`：這時 Python 自己載入的是 `order.py`。資料夾旁邊的 `syncs.rs` 或 `shared.rs`，得到同樣的附註。

僅為提議的概念，其資料夾旁邊的程式碼還得不到附註。負責人的認可會帶來附註，卻不使任何檢查失敗，因為這樣的程式碼仍然位於別處。

於是，一個不分資料夾的專案，可以一次一個概念地納入牆內。

## 計數

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

所計的檔案，是 git 看得見的 Rust、Python 和 Clojure 原始檔，位於設定所寫的資料夾 `concepts`、`syncs` 和 `shared` 之下，或[在其中某一個旁邊](#資料夾旁邊的程式碼)，例如 `src/syncs.rs`。所計的匯入，是通向專案之內的匯入。最後一個數目，是位於別處的檔案的數目：既不在概念的資料夾裡，也不在同步的資料夾或共用資料夾裡。至多寫出其中三個的名字；若超過三個，便是程式碼還等著搬動，只給出數目。

## 沒有 four-loops 的伺服器上的牆

`check` 自己就會施行牆。為了沒有 four-loops 的伺服器，`four-loops page` 在 Python 專案裡還把牆寫成 import-linter 的契約，放在 `.four-loops/walls/import-linter.ini` 裡。其第一行給出從專案的根執行的命令：`lint-imports .four-loops/walls/import-linter.ini`；套件若位於 `src/` 裡，前面還有 `PYTHONPATH=src`。

有了概念，而且檔案裡會有契約時，才寫出這個檔案；會有契約，是指某個概念的資料夾或共用資料夾含有 `__init__.py`。其他情形什麼也不寫，已有的檔案則保留。

import-linter 所見少於 `check`，後者才是裁判。它看不見沒有 `__init__.py` 的資料夾，也看不見只能從專案的根找到的匯入，如 `src.groceries.order`；一個概念的資料夾若位於另一個概念的資料夾之內，二者之間的契約，它不接受。程式碼仍在資料夾旁邊的概念，在那裡也不禁止任何人匯入。

## 脫節

`four-loops check` 把這個檔案與 `four-loops page` 會寫出的內容相比，不同便是一則附註，不使檢查失敗。`four-loops page` 會重寫這個檔案，每次認可也會重寫，但都不經由連結寫入，這時附註會指出那個連結。在重寫之前，伺服器仍依從前的牆來判斷；某個套件若改了名字，則會失敗，而對 four-loops 隻字不提。

<!-- translates ef876bc851312c081accdbe72263290f9e270fa2 -->
