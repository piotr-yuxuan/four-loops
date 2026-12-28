# 命名建議

代理人命名的那一刻，就所用的詞得到的說明，便是建議<sup>[📚](../lexicon.md#建議 "advice")</sup>。建議出自各概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[詞條](entry.md)，只說含義，從不代擬名字，也不拒絕什麼。

| 何時 | 代理人得知 | 由誰告知 |
|---|---|---|
| 來詢問時 | 詞的含義，以及哪些名字已經含有這個詞 | [`four-loops ask`](#詢問) |
| 編輯新增了型別、模組或檔案的名字時 | 名字若含有某個概念的詞，便有[一則提醒](#關於名字的提醒) | [掛鉤](hook.md#編輯之後告知什麼) |
| 編輯新增了型別時 | [與該型別最相近的詞條](#與新型別最相近的詞條) | 掛鉤 |
| 一輪結束時 | [哪些提醒仍然有效](#一輪結束時)，以便逐一改正名字，或說明名字為何保留 | 掛鉤 |

下面的例子取自一個專案，其中有概念 *Order*（訂單），詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>即[詞條頁面上的例子](entry.md)，位於 `src/order/`。

## 讀取哪些名字

所讀取的，是專案的 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）原始檔裡位於頂層的名字。頂層即檔案的根部；在 Rust 裡，模組若連同主體寫在檔案之內，其根部也算。

讀取哪些原始檔，要看是誰在問：

- [`four-loops ask`](#詢問) 讀取 git 在專案中看得見的每一個原始檔，不論位於何處：專案也許把概念放在某一層裡，其他層或某個腳本裡卻也有屬於這些概念的名字。
- [掛鉤](hook.md)只理會設定裡 `concepts`、`syncs` 和 `shared` 這幾個資料夾之下或旁邊的編輯，即[牆](walls.md#計數)所讀取的檔案。它不問 git：那裡的檔案即使為 git 所忽略，例如自動產生的程式碼，一經編輯，其中的名字也照樣提醒。在[沒有牆](settings.md#只有詞語沒有牆)的專案裡，它對名字隻字不提。

| 語言 | 型別 | 其他 |
|---|---|---|
| Rust | `struct`、`enum`、`union`、`trait`、`type` | `fn`、帶主體的 `mod` |
| Python | `class`、`type X = ...`、`X: TypeAlias = ...`，以及由 `NewType`、`TypedDict`、`NamedTuple`、`namedtuple` 或 `Enum` 得來的 `X = ...` | `def` |
| Clojure | `defrecord`、`deftype`、`defprotocol`、`defschema`，以及名字以大寫字母開頭、含有小寫字母、只由字母和數字組成的 `def`，如 `OrderLine` | `defn`、`defn-`、`defmacro`、`defmulti` |

- 在 Python 裡，位於檔案根部的裝飾器、`if` 或 `try` 之下的名字也算。
- 在 Clojure 裡，位於檔案根部的讀取器條件式、`do`、`let`、`when` 或 `with-test` 之下的名字也算。形式不論冠以哪個命名空間，都照樣計入：`s/defn` 就是 `defn`。
- 檔案也有名字：取檔名，不含副檔名；`mod.rs` 和 `__init__.py` 取其資料夾的名字；`main.rs` 和 `lib.rs` 沒有名字。`mod` 若不帶主體，便留給它所指名的檔案。
- 各項目內部的名字不讀：`impl`、trait 或類別的成員，以及函式內部的宣告。常數、靜態變數、Rust 的巨集、Python 的其他指派也不讀；在 Clojure 裡，其他的 `def`、`defonce`、`defmethod`、協定的方法、`(s/def ::order ...)`，以及由函式庫的巨集（例如 `defroutes`）所定義的，也都不讀。
- 測試略去：在 Rust 裡，指 `#[cfg(test)]`、`#[test]` 或同類屬性之下的項目；名為 `tests.rs`、`test_*.py`、`*_test.py` 或 `conftest.py` 的檔案也在內；在 Clojure 裡，指 `deftest`、副檔名之前以 `_test` 結尾的檔案，以及 `test/` 資料夾裡的所有檔案；不論哪種語言，`tests/` 資料夾裡的所有檔案都略去。

## 名字何時含有一個詞

名字在大小寫變化處、底線和連字號處以及數字的兩側拆分為詞：`TransactionManager`、`transaction_manager` 和 `TRANSACTION_MANAGER` 都含有 *transaction* 和 *manager*。

- **名字含有某個詞**，指拆出的詞裡有這個詞，不論大小寫，兩邊是單數還是複數也都不論。
- **名字含有某個片語**，指片語的各詞在名字裡依次相連，最後一個詞單數複數均可。
- **複數**以 `s` 結尾；在 `s`、`x`、`z`、`ch`、`sh` 或 `o` 之後以 `es` 結尾；或以 `ies` 代替 `y`。
- **首字母縮寫**算一個詞，複數也是。因此，緊接在 `As` 或 `Is` 之前的縮寫會讀作複數。

| 名字 | 含有 | 不含有 |
|---|---|---|
| `order_transactions` | *transaction* | |
| `TransactionManager` | *transactions* | |
| `transactional` | | *transaction*、*transactions* |
| `NotFound` | | *notes* |
| `PurchaseIDs` | *ID* | |
| `PurchaseAsText` | *purchase* | |
| `PURCHASEAsText` | *text* | *PURCHASE* |

概念**避開**的，是詞條在 *Words to avoid*（要避開的詞）之下列出的詞；**擁有**的，是概念自己的名字，以及詞條在 *Words to use*（要用的詞）之下列出的詞。

## 詢問

`four-loops ask <word or phrase>` 說明詞的含義，以及哪些名字已經含有它。給新型別或新函式命名之前，請先詢問。

**先是避開或擁有該詞的概念，每個一行**：

```text
*Order* (src/order/) avoids *transaction*, says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
*Order* (src/order/) owns *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
```

**然後是程式碼中含有該詞的名字**，各附檔案、行號和種類；名字若在某個概念的資料夾裡或[其旁邊](walls.md#資料夾旁邊的程式碼)，也寫明是哪個概念。最多顯示二十個，然後說明還有多少個：

```text
names that hold it (methods and constants are not read):
src/order/mod.rs:12: Payment (struct, in Order)
src/report.py:3: payment_of (function)
and 14 more
```

**概念和名字若都不含該詞**，便列出與它最相近的詞條，最多三份：

```text
no concept and no name holds *missing items* (methods and constants are not read), so the words are free, unless your idea is one of the concepts nearest to it:
*Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice
```

若沒有相近的詞條，這一行到括號為止。

**詞條若無法解讀**，便無從據以作答，只在末尾指名：

```text
src/pantry/CONCEPT.proposed.md does not read, and nothing of it is said here
```

**概念若[僅為提議](entry.md#首次提議的概念)**，也照樣作答，但會標明：文字雖還不是負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的話，命名時若不顧及它，一旦負責人認可<sup>[📚](../lexicon.md#認可 "accept")</sup>，名字也許就得改。這一行以 `only proposed:`（僅為提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>）開頭，以正在等候的檔案結尾，不論概念是含有這個詞，還是與它相近：

```text
only proposed: *Pantry* (src/pantry/) avoids *stock*, says *pantry*: know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
only proposed: *Pantry* (src/pantry/): know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
```

詞條若已存在，對它的提議便不添任何內容：負責人認可新的文字之前，只依詞條作答。[掛鉤](#關於名字的提醒)也不提及提議。

片語加不加引號均可。不論找到什麼，即使一無所獲，結束狀態都是 0；若資料夾不屬於任何專案，或專案的設定無法解讀，則是 2。[測試](#讀取哪些名字)裡的名字不顯示。

### 不帶詞

單用 `four-loops ask`，便印出程式碼中的每一個[名字](#讀取哪些名字)，供人尋找哪裡一個想法有兩個名字，哪裡一個名字有兩個想法（[尋找漂移的想法](../how-to/look-for-ideas-that-drifted.md)）：

```text
scripts/nightly.py:1 file nightly -
scripts/nightly.py:1 function order_all -
src/basket/checkout.py:1 file checkout Basket
src/basket/checkout.py:1 function check_out Basket
src/report.py:1 file report -
src/report.py:3 function payment_of -
```

每行依次為名字所在的檔案和行號、種類、名字本身，以及名字位於哪個概念的資料夾裡或其旁邊，沒有這樣的概念則為 `-`。檔案依路徑排序；同一檔案裡的名字依行號排序，檔案自身的名字在先。名字不論多少，全部顯示。專案若沒有原始檔，則什麼也不印出。

## 含義取自何處

冒號之後的內容，依以下次序取用：

1. 概念所擁有的詞，取詞條裡該詞清單項目的說明；概念所避開的詞，其替代詞若是要用的詞，又自有含義，則取替代詞清單項目的說明；
2. 否則，取用途的第一句。

詞條對要避開的詞若有說明，也一併給出：

| 清單項目 | 在提醒中 | 在回答中 |
|---|---|---|
| `- transaction: say payment` | *Order* avoids *transaction* and says *payment*: | avoids *transaction*, says *payment*: |
| `- status: say payment, once the order is paid` | *Order* avoids *status* and says *payment*, once the order is paid: | avoids *status*, says *payment*, once the order is paid: |
| `- rule: a claim is to be broken, not obeyed` | *Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: | avoids *rule*: a claim is to be broken, not obeyed; *Claim*: |
| `- layer` | *Wall* avoids *layer*; *Wall*: | avoids *layer*; *Wall*: |

## 關於名字的提醒

名字在編輯之前不在檔案裡，編輯之後才有，便算這次編輯所新增。名字若只是在檔案之內移動，或原樣留著，不算新增。檔案若是新的，或此前空無一物，檔案自身的名字也算新增。提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>針對的是型別、模組或檔案的名字。

編輯一經完成，[掛鉤](hook.md#編輯之後告知什麼)便給出提醒，隨編輯的結果一併送到代理人眼前。編輯若未完成，便沒有提醒。

名字若含有某個概念所避開的詞，不論檔案在哪個資料夾，都有一則提醒：

```text
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
```

名字若含有某個概念所擁有的詞，而檔案位於另一個概念的資料夾裡，或不在任何已宣告的資料夾裡，也有一則提醒；已宣告的資料夾，指概念、同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>和共用值的資料夾：

```text
`CheckoutPayment` (src/basket/checkout.py): *payment* is a word of *Order*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). If it means that, it belongs in src/order/ or, for a reaction, in src/syncs/; if it means something else, choose another word.
```

該詞若就是概念的名字，提醒的開頭便不同，後面一樣：

```text
`OrderReport` (src/basket/checkout.py) holds the name of the concept *Order*: ...
```

下列情形沒有提醒：

- 函式的名字，[詢問](#詢問)時照樣找得到；
- 哪份詞條裡都沒有的詞；
- 概念所擁有的詞，出現在該概念自己的資料夾裡、其旁邊的檔案裡（`src/order/` 旁邊是 `src/order.rs`）、同步裡（同步的名字本就由概念的詞組成），或共用值的資料夾裡（`OrderId` 這樣的識別碼本就屬於那裡）；
- 檔案的名字，若該檔案代表已宣告的資料夾，不論是概念的、同步的還是共用值的。

同一個名字，每個概念最多給一則提醒，名字若含有要避開的詞，便針對該詞。幾個名字若由相同的詞組成，如 `session.rs` 與它所宣告的 `Session`，便算作一個，`sessions.rs` 與 `Session` 也是如此。一次編輯最多有三則提醒，針對要避開的詞的在先。

### 一輪結束時

名字未經改正，代理人也未說明名字為何保留，提醒便一直有效。代理人結束一輪，或即將以一次呼叫給出回答，若仍有提醒有效，[掛鉤](hook.md#一輪的結束)便讓它繼續工作，每則提醒只此一次，並詢問：

```text
1 remark still stands. Rename it, or say why it stays:
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
four-loops keep TransactionManager '<why it stays>'
```

若不只一則，則寫作 `<number> remarks still stand. For each, rename it, or say why it stays:`（仍有若干則提醒有效。請逐一改名，或說明為何保留），最多列出十則，然後是 `and <number> more`（另有若干則），餘下的留待再次結束一輪時詢問。工作階段若不在該專案的任何資料夾裡，命令便以轉到該專案的 `cd` 開頭。

```mermaid
stateDiagram-v2
  direction LR
  [*] --> open: 給出一則提醒
  open --> mended: 名字不見了
  open --> kept: 有人說明了原因
  open --> asked: 一輪結束，<br/>名字仍在
  asked --> mended: 名字不見了
  asked --> kept: 有人說明了原因
  asked --> unanswered: 再次<br/>結束一輪
```

提醒後來如何，看一輪結束時檔案裡的情形，不論檔案在哪個工作樹裡，也不論提交與否。[紀事](journal.md#記錄什麼)會記下：

| 檔案裡的情形 | 提醒的狀態 |
|---|---|
| 名字不見了，或檔案不見了 | *mended*（已改正） |
| 名字還在，該代理人或先前另一個代理人已說明原因 | *kept*（已保留） |
| 名字還在，尚未問過該代理人 | *asked*（已詢問），這一輪繼續 |
| 名字還在，此前已問過該代理人 | *unanswered*（未答覆），這一輪結束 |

提醒須先給出，才談得上有效。名字若由 shell 命令寫下，掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>不提，一輪結束時也不提。提醒給了哪個代理人，便歸哪個代理人：子代理人得到的，工作階段的一輪結束時不問，留待子代理人自己結束時詢問。專案已不在，或其設定無法解讀，便什麼也不問；檔案無法讀取，或與工作階段的資料夾不在同一個儲存庫，也不過問：提醒便一直未了結。

檔案裡看得出名字後來如何，看不出是誰所為，所以仍有兩處會弄錯：

- 檔案一經移動，其中的名字便不在提醒所給的位置了，這也算作已改正。
- 工作樹若在一輪結束之前合併並移除，提醒便一直未了結；名字如今在另一份簽出（checkout）裡，卻不會再問到誰。

### 說明名字為何保留

`four-loops keep <name> '<why>'` 了結關於該名字、尚未了結的所有提醒，範圍是目前資料夾所屬的專案及其所有工作樹。每則印出一行：

```console
$ four-loops keep TransactionManager 'The bank calls it so.'
kept: `TransactionManager` (src/basket/checkout.py)
```

名字照提醒所給的寫；若是檔案的名字，則寫不含副檔名的檔名。原因請寫在單引號裡：若寫在雙引號裡，shell 會把反引號之間的內容拿去執行。

原因一經說明，長久有效。同一個名字若再次新增到同一個檔案，涉及的又是同一個概念的同一個詞，編輯時仍會再次提醒，一輪結束時卻什麼也不問，紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>則再記一次該提醒已保留，原因照舊。

這道命令不看檔案：名字即使在此期間已經移除，提醒只要尚未了結，同樣記為已保留。代理人若沒有 shell，便無法執行它，可以改名，也可以再次結束一輪，任提醒未答覆。

下列情形以 1 結束，原因寫入標準錯誤：該名字沒有仍然有效的提醒（`` no remark stands on `TransactionManager` ``），例如一輪已經結束而提醒未答覆；原因為空；紀事無法讀取或寫入。

### 提醒有多準

提醒給出的是含義，供代理人權衡，不是命令。程式看得見詞，看不見本意，所以許多提醒並不適用：代理人保留名字，說明原因便是。

## 與新型別最相近的詞條

新增型別時，還會展示與它共有的詞最多的詞條，各附用途的第一句，不論有沒有給出提醒：

```text
`Voucher` is a new type; the concepts nearest to it: *Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

用途若在同一次編輯的提醒裡，或在前面某一行裡已經給出，這一行便不再重複。上文關於 `TransactionManager` 的提醒引用了用途，所以其後只指名概念：

```text
`TransactionManager` is a new type; the concepts nearest to it: *Order* (src/order/). Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

型別的詞，取自其名字，以及其欄位或變體；若是 Clojure 的 `def`，則以其中第一個 `[:map ...]` 的各個鍵為欄位。詞條的詞，取自其名字、要用的詞和要避開的詞、狀態和動作。至少三份詞條都含有的詞不計。詞條與型別若至少共有兩個詞，便予展示，最多三份，最相近的在先。檔案所在資料夾的概念不展示。一次編輯若新增許多型別，只為前三個有相近詞條的型別給出這一行。

兩則提醒可能給出同一個用途：只有列出最相近詞條的那一行，才會略去不寫。

<!-- translates d678464b0eba9260be2c1a8aa1e71646f6b75e44 -->
