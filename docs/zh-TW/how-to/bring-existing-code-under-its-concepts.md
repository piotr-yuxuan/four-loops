# 把既有程式碼歸到概念之下，一次一個

照此做完，每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的程式碼都在自己的資料夾裡、自己的牆<sup>[📚](../lexicon.md#牆 "wall")</sup>後，而且一路上每次提交之後，程式都照常運轉。專案先有程式碼、後有概念時，用得著本篇。

動手之前，須先有兩件事：

- **詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>已經寫好，您也認可<sup>[📚](../lexicon.md#認可 "accept")</sup>了**：[找出專案的概念](find-a-projects-concepts.md)。
- **概念的資料夾，放在專案自己的規矩容許之處**。若專案把想法放在一個資料夾，使用案例放在另一個，檔案或資料庫放在第三個，請從[在分層的專案裡](in-a-project-cut-into-layers.md)開始。

範例是一個 Rust 小 crate，名叫 `groceries`，有三個並列的檔案。從中找出了兩個概念：*Basket*（購物籃）裝著某人正打算買的東西，*Order*（訂單）定下買了什麼、用什麼付款。資料夾裡放著它們的詞條，程式碼仍在旁邊：

```text
src/main.rs
src/basket.rs
src/basket/CONCEPT.md
src/order.rs
src/order/CONCEPT.md
```

停在這個狀態，也很穩妥。Rust 照舊讀取 `src/order.rs`，也還沒有什麼穿牆，因為牆後尚無程式碼。Python 的次序相同，差別見[靠後的一節](#在-python-裡)。Clojure 則什麼也不必搬，[牆當即生效](#在-clojure-裡)。

一次搬一個檔案，想停就停：

```mermaid
flowchart TD
  N["檢查為每個待搬的檔案給出附註"] --> S["取數字最小的檔案"]
  S --> H{"多少個匯入將會穿牆？"}
  H -->|"沒有"| M["搬動它"]
  H -->|"一兩個"| B["搬動它，並在同一次提交裡修復"]
  H -->|"更多"| F["先修復，再搬動"]
  M --> C["檢查、測試、提交"]
  B --> C
  F --> C
  C -->|"還有檔案待搬"| S
```

## 選第一個概念

執行檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。它為每個待搬的檔案給出一則附註，寫明搬動時您須修復多少個匯入：

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
...
passed; nothing awaits the owner
```

從數字最小的開始：這裡是 *Order*。

- **一個檔案若裝著好幾個想法，須先拆開**，每個想法一個檔案，以其概念的資料夾命名。
- **不屬於任何概念的程式碼留在原處**，例如 `main.rs`。

<details><summary>什麼都還沒搬，檢查就失敗了</summary>

資料夾裡可能已有其模組的若干部分，例如 `src/order.rs` 旁邊的 `src/order/parts.rs`。詞條一到，這些部分便在 *Order* 的牆後了。若有匯入從它們通向別的概念的資料夾，或通向 `main.rs` 裡的東西，檢查便會失敗：先修復它。

</details>

## 搬動它

用 git 搬動檔案，好讓歷史隨之而去，並且連測試也一併編譯：

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo check --all-targets
```

匯入它的地方，一處也不必改，因為 `crate::order` 仍通向那裡。檔案裡以文字寫出的路徑則須改，例如 `include_str!("../tests/a.sql")`，它是從檔案所在的資料夾算起的。別的檔案也可能這樣提到本檔案，多半是在測試裡。

現在檢查：

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
...
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
```

`src/basket.rs` 仍然匯入 *Order*，這還算不得錯誤：它不在任何概念的資料夾裡。執行測試，然後提交：

```console
$ git add -A src
$ git commit -m "Move the code of Order into its folder"
```

今天可以停在這裡，停一個月也行。*Order* 已在牆後，其餘照舊運轉。

## 搬下一個，並修復穿牆之處

搬動數字次小的檔案，然後檢查：

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

正是附註預告過的那兩個。*Basket* 自行為訂單付款，又自行寫出付款的字樣。兩件事都該歸同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>：[修復穿牆的匯入](mend-an-import-that-crosses-a-wall.md)處理的恰是這兩個。修復之後，目錄樹是：

```text
src/main.rs
src/basket/CONCEPT.md
src/basket/mod.rs
src/order/CONCEPT.md
src/order/mod.rs
src/syncs/mod.rs
src/syncs/paying_for_it.rs
src/syncs/receipt.rs
```

```console
$ four-loops check
...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

如何提交，視穿牆的數目而定：

- **只有一兩處，就把搬動和修復放進同一次提交**，使每次提交都通過檢查。
- **若更多，用 git 把檔案放回去，趁它還在資料夾旁邊時修復**，修復另行提交。最後再搬，那次提交不改別的。其間什麼也不會失敗，附註裡的數字則逐次減小。檔案的歷史也因此保全：檔案搬動之後，約有一半內容不變，git 才跟得上它。

然後在搬完的資料夾裡，找出每個通向別的概念的 `crate::`。那個數字只數檔案匯入了什麼，不數誰匯入了它：已經搬好的概念，可能匯入一個仍在其資料夾旁邊的概念，而在後者也搬動之前，檢查對此一言不發。

## 怎樣算是完成

不再有關於資料夾的附註，而 `walls:` 那一行的最後一個數字只計不屬於任何概念的檔案（此處是 `main.rs`），便算完成。若那個數字居高不下，看看它數的是哪些檔案：其中也許有一個想法[還沒有詞條](add-a-concept.md)。

## 在 Python 裡

把檔案移入資料夾，改作其 `__init__.py`，再讓牆的設定檔重新寫一遍。`src/groceries/order.py` 原先在 `src/groceries/order/` 旁邊等候：

```console
$ git mv src/groceries/order.py src/groceries/order/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

- **設定檔與搬動一同提交**：`git add -A src .four-loops`。`four-loops page` 會在[伺服器可讀的那個檔案](run-the-check-in-ci.md#沒有-four-loops-時在-ci-中檢查牆)裡，把新資料夾置於牆後。
- **檔案裡的每個相對匯入，各添一個點**，因為檔案如今深了一層資料夾：`from .config import LIMIT` 變為 `from ..config import LIMIT`，`from . import config` 變為 `from .. import config`。絕對匯入照舊，例如 `from groceries.config import LIMIT`；凡是匯入 `groceries.order` 的，也都照舊。
- **搬動之前，`src/groceries/order/` 裡不要放 `__init__.py`**：否則 Python 會載入那個資料夾，而不載入 `order.py`。

## 在 Clojure 裡

`src/groceries/order.clj` 本就算作位於 `src/groceries/order/`，因為命名空間 `groceries.order` 只能從那裡載入。您一認可 *Order* 的詞條，牆便對它生效，也沒有附註來計數還有多少等著搬動。所以這裡是先修匯入，後認可；認可之後，什麼也不必搬。

- **先把詞條都提出來，一份也別急著認可。** 哪些匯入會在您認可之後穿牆，檢查逐一附註，但不會因此失敗。
- **一次認可一個概念**，且要等[它與先前認可的各概念之間的匯入都已修好](mend-an-import-that-crosses-a-wall.md)。
- **只有位於別處的檔案才搬**，例如 `src/groceries/util/orders.clj`：搬進 `src/groceries/order/`，它的 `ns` 和指名它的每個 `require` 一併改過。

## 另見

- [概念之間的牆](../reference/walls.md#資料夾旁邊的程式碼)：在資料夾旁邊的程式碼如何計算。
- [在分層的專案裡](in-a-project-cut-into-layers.md)：同樣的搬動，在一層之內。

<!-- translates 7c8dbb4cfd24678a1500e3ea29a5fb1e135dcd5b -->
