# 概念的論斷

論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>用 Alloy 寫明詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡的一句話，供求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>設法推翻。概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的論斷寫在其資料夾的 `CONCEPT.als` 裡，與[詞條](entry.md)並列；沒有論斷也可以。論斷由 [`four-loops check`](commands.md#check) 檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。幾個概念共同守住的句子，論斷另寫在檔案 `TIES.als` 裡，詳見[跨概念的論斷](#跨概念的論斷)。

```mermaid
flowchart LR
  file["CONCEPT.als"] --> reads{"Alloy 讀得懂，<br/>且不含表示<br/>時間的詞"}
  reads -->|是| consistent{"有實例滿足<br/>每個事實"}
  consistent -->|是| rest{"其他檢驗<br/>各自找到<br/>要找的東西"}
  rest -->|是| pass["通過"]
  rest -->|"未及時得到答案"| undecided["未決<br/>（undecided）"]
  consistent -->|"未及時得到答案"| undecided
  rest -->|否| error["錯誤"]
  consistent -->|"否：其餘的<br/>不再嘗試"| error
  reads -->|"否：別的<br/>一概不試"| error
```

有兩種情形，要找的沒有找到，卻不算錯誤：論斷雖被推翻，就它所作的提問尚未回答，便[等候負責人](#被推翻的論斷)；述詞若是 Alloy [無法搜尋](#各項檢驗)的，只記一則附註。

| 想知道 | 閱讀 |
|---|---|
| `CONCEPT.als` 裡可以寫什麼 | [檔案](#檔案)、[論斷的句子](#論斷的句子)、[兩個時刻之間的動作](#兩個時刻之間的動作) |
| 檢查什麼，範圍多大 | [各項檢驗](#各項檢驗) |
| `check` 的每一行是什麼意思 | [檢查結果的寫法](#檢查結果的寫法)、[被推翻的論斷](#被推翻的論斷)、[沒有判定](#沒有判定) |
| 怎樣為幾個概念共同守住的事提出論斷 | [跨概念的論斷](#跨概念的論斷) |
| 執行什麼，儲存什麼 | [求解器](#求解器)、[快取](#快取) |
| 論斷成立，價值幾何 | [論斷的價值](../why/what-a-claim-is-worth.md) |

以下是概念 *Order*（訂單）的論斷，其詞條全文見[概念的詞條](entry.md)：

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o and post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
-- Any action of the concept.
pred step[pre, post: State] {
  (some o: Order | place[pre, post, o]) or (some o: Order, p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4

-- "After an order is placed and paid for, whoever asks later is told what was paid for it"
run Story {
  some disj a, b, c: State, o: Order | place[a, b, o] and pay[b, c, o, Voucher]
} for 4
```

## 檔案

- 檔案依 Alloy 6.2 書寫，每個概念一個模組。它不開啟專案裡的其他檔案（會這樣做的只有 [`TIES.als`](#跨概念的論斷)）：Alloy 單獨讀它，能開啟的只有 Alloy 內建函式庫裡的模組，如 `util/ordering`。論斷若要開啟磁碟上別處的檔案，則遭拒絕。
- 每行以 `\n` 或 `\r\n` 結尾。單獨出現的歸位字元（carriage return）是錯誤，不靠 Alloy 也查得出：在 Alloy 看來，一行到此為止，註解也到此為止，在讀檔案的人眼裡卻不然。另外幾個行分隔字元 U+0085、U+2028 和 U+2029 同樣是錯誤：每遇到一個，Alloy 數出的行便比多數編輯器多一行。
- 檔案裡的每個 `run` 和每個 `check` 都是一個論斷。`run` 期望找到實例，`check` 期望沒有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>；寫了 `expect 0` 或 `expect 1` 的，則以所寫為準。
- 論斷隨命令得名：`check PaidOnce` 名為 `PaidOnce`，`Again: check PaidOnce` 名為 `Again`，`run Story { ... }` 名為 `Story`。命令沒有名字，如 `check { ... }`，也照樣檢查，只是無從指名提問。
- 同一個論斷可以由幾道命令寫明，如 `check PaidOnce for 4` 和 `check PaidOnce for 8`。只要有一道推翻它，論斷便被推翻；否則，只要有一道沒有判定，論斷就[沒有判定](#沒有判定)。
- `assert` 段落若沒有命令檢查，便是錯誤：從未拿去求證，看上去卻與成立的論斷無異。
- 若有 `CONCEPT.proposed.als` 在等候負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>[認可](acceptance.md)，檢查的便是其中的論斷。

## 論斷的句子

論斷寫明的是詞條裡的哪一句，就在緊靠其上的註解行裡引用哪一句：`check` 若指名了 `assert` 段落，引在該段落上方，否則引在命令上方。

- 註解行以 `--` 或 `//` 開頭，緊接宣告，中間沒有空行，也沒有別的文字。寫在區塊註解 `/* ... */` 裡的，不算引文。
- 引文從這些行的第一個雙引號起，到最後一個雙引號止。註解符號先去掉，各行再以一個空格相連，所以長句可以分幾行寫。句中的雙引號算作句子的一部分。
- 一個論斷引用一句話。

這句話必須出現在詞條裡，[依詞語比對](entry.md#句子)。若不在，便是論斷與詞條已經漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>，算作錯誤：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

若只是[提議](acceptance.md)的詞條裡沒有這句話，則只記一則附註，負責人無論怎樣回答，都不致引出失敗：提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>改了句子，`CONCEPT.proposed.als` 應當寫明新的句子。`check` 若什麼也沒有引用，同樣記一則附註：

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## 兩個時刻之間的動作

論斷是靜態的，不知時間為何物。動作寫成兩個時刻之間的述詞，一是動作之前的狀態，一是動作之後的狀態，如上面的 `place` 和 `pay`。Alloy 6 把 `before`、`after` 和撇號留作己用，兩個時刻不妨就叫 `pre` 和 `post`。

- 無論發生什麼都始終為真的事，論斷要就任意動作提出，即上面的 `step`，而不是只就某一個動作。
- 運作原理寫成一個 `run`，其中幾個時刻各有名字，即上面的 `Story`。
- 改變關係用 `++`，以新值取代舊值。欄位若是 `lone`，用 `+` 只會使第二個值根本不可能出現，而不是出現了便算錯，論斷於是空洞地成立。
- `var`、撇號，以及時間運算子 `always`、`eventually`、`after`、`before`、`historically`、`once`、`until`、`releases`、`since`、`triggered` 和 `;`，不論出現在哪裡都是錯誤，並逐一註明所在的行。沒有 `var`，Alloy 也照樣接受這些運算子，意思卻已不是作者的本意。檔案裡一有這些，其中的論斷便不再檢查。

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## 各項檢驗

除檔案自身的論斷外，four-loops 還從其中的宣告推導出四項檢驗<sup>[📚](../lexicon.md#檢驗 "check")</sup>，無須動手去寫。

| 檢驗 | 對象 | 何時通過 | 執行次數 |
|---|---|---|---|
| consistent（一致） | 全部論斷合在一起 | 有實例滿足每個事實 | 一次；範圍內一個實例也容不下，便以 `confirm_scope` 再執行一次；仍然沒有，就在這兩個範圍內為每個事實各執行一次或兩次，找出互相衝突的事實 |
| not vacuous（非空） | 每個可以為空的簽章、每個欄位、每個無參數的函式 | 有實例使之非空 | 合起來一次；只有這一次一無所獲，才每個對象各一次 |
| | 每個帶參數、且沒有 `run` 指名的述詞 | 有值滿足它 | 每個述詞一次 |
| distinct（相異） | 型別相同的欄位、無參數函式或子集簽章，每兩個一對 | 有實例使兩者取值不同 | 先前的實例已經區分開的，不執行；此後每輪一次，直到餘下的各對再沒有實例能區分 |
| independent（獨立） | 每個欄位，以及每個子集簽章的外延 | 其他各個都不變時，它仍可變化；唯子集簽章的欄位除外，隨其原子一同變化 | 每個對象一次 |
| asserted（已提出） | 檔案裡的每個 `run` 和每個 `check` | 找到了所期望的 | 各一次，用自身的範圍 |
| | 每個沒有 `check` 指名的 `assert` 段落 | 從不 | 不執行 |

- 推導的檢驗在[設定](settings.md)給出的範圍<sup>[📚](../lexicon.md#範圍 "scope")</sup>內執行，預設為 3。小範圍裡可能缺少使檢驗通過的原子，所以失敗的會以 `confirm_scope`（預設為 5）再試一次，仍然失敗才算失敗。
- 檔案自身的命令，範圍寫多大就用多大；寫得太小，只有 `run` 顯得出來。`check` 的範圍若小到無可嘗試，如 `check PaidOnce for 0`，便找不到反例，不作提示就通過了。
- **一致性檢驗一旦失敗，其餘的便都停下**：實例既然一個也沒有，別的判定便全是空話。檢查結果會列出一組事實，缺一不可，兩個範圍內都沒有實例能同時滿足。宣告，以及跟在宣告之後、寫在大括號裡的事實，自始至終有效，不予列出：

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  若用不著任何事實便已衝突，則以 `the declarations alone allow none`（單憑宣告便一個也不容許）結尾。搜尋這些事實若超過 `timeout`，列出的可能多於必需，也可能說 `which facts conflict was not found in time`（哪些事實互相衝突，未能及時找出）。
- *distinct*（相異）失敗，表示同一個想法宣告了兩次：兩處宣告，留其一。
- **動作若永遠不可能發生**，凡涉及它的論斷便都空洞地成立，所以述詞也要檢驗。`run` 已經指名的述詞，如 `run pay for 6`，則交給那道命令及其範圍：一段經過有六個時刻，五個裡放不下。述詞若只在 `run` 的區塊裡用到，不算指名。若要特意說明某個述詞永不成立，請寫 `run <name> expect 0`。
- 有些述詞，`check` 可以用，Alloy 卻無法搜尋其值，例如對集合作量化的述詞。這時以附註指出該述詞，並附上 Alloy 的理由；其他檢驗照常執行，檢查也不因此失敗。
- *independent*（獨立）通過，只表示**沒有證明對象可由別處推出**：某個事實若要到這些範圍之外才把對象固定下來，檢驗仍可能通過。失敗則表示其他宣告已把對象固定：它應當寫進函式，不然就是固定它的那個事實說過了頭。`sig Reserved in Item { to: one Shopper }` 的每個原子都有一位 shopper，這並不固定什麼：商品預留也好，不再預留也好，總是連同它的 `to` 一起。

## 檢查結果的寫法

檢驗失敗是錯誤，沒有判定則是附註。開頭是路徑，以及論斷或述詞所在的行，其後依次是檢驗、對象和查出的結果：

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

論斷若遭 Alloy 拒絕，或因解析不通，或因某道命令 Alloy 無法執行，合記為一個錯誤，附 Alloy 給出的行和欄；這時該檔案的各項檢驗都沒有判定：

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

模組若不在 Alloy 內建函式庫裡，則遭拒絕，錯誤記在開啟它的那一行，名字照那裡所寫：

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Alloy 的訊息若提到這個檔案，給出的是論斷相對於專案根目錄的路徑。

若拿 Alloy 留作己用的詞當名字，如 `since`、`set` 或 `open`，檢查結果會先指出這個詞，再附上 Alloy 的訊息；那訊息只說此處可以出現哪些符號：

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

單獨出現的歸位字元也是錯誤，其他行分隔字元亦然，行和欄以讀者所見為準：

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

論斷雖獲接受，Alloy 仍覺得某處可疑，例如變數從未用到，或某一項永遠為空，便記一則附註，原樣引用 Alloy 的話，並附它給出的位置。下例在 `payment` 之前漏寫了狀態，本意是 `s.placed.(s.payment)`。這個 `assert` 段落雖然成立，卻是空洞地成立，唯有附註道破此事：

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

命令沒有判定時，寫法如下：

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## 被推翻的論斷

論斷被推翻，便列出它的句子和推翻它的案例。`pay` 裡若沒有 `and no pre.payment[o]`，一張訂單便可能付兩次錢：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$1, post = State$2, o = Order$0
  State$1: placed Order$0; payment Order$0 -> Voucher$0
  State$2: placed Order$0; payment Order$0 -> Card$0
  Order$0: items Item$0
  State$0: placed nothing; payment nothing
  Item$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
```

- 第一行指出 `assert` 段落或 `run`，並註明它所在的行。
- 接著是論斷的各個變數及其值。以 `some` 開頭的 `assert` 段落沒有變數可顯示，這一行便省去。值有好幾個，或一個也沒有時，寫在大括號裡：`{Order$0, Order$1}`。
- 再往下，變數所指的原子各佔一行，次序與變數相同：先寫子集簽章，如 `in Reserved`，再寫各個欄位，空的寫作 `nothing`。沒有變數指到的原子，照此接在後面；最後，既無欄位又無子集的合寫在一行。
- 推翻論斷的可能是任何一個原子，所以一個也不省去。`all o: Order | lone of.o` 說一張訂單至多付一次錢，訂單的兩筆付款卻沒有變數指到。`all s: State - last | s.done in s.next.done` 說做完的事始終算是做完，`s` 之後的時刻也沒有變數指到。有些原子因此可能與案例無關：這裡的 `State$0`，只是 Alloy 為填滿範圍而添的一個時刻。
- 最後一行是把案例[作為提問](questions.md#被推翻的論斷)交給負責人的命令。命令裡以概念資料夾的最後一段稱呼概念；若那一段指的是另一個概念，或不止一個概念，則寫整個資料夾，即 `src/order.PaidOnce`。論斷沒有名字，便沒有這道命令：這一行改為說明如何命名。

寫了 `expect 0` 的 `run` 本該一無所獲，若有所獲，也照此顯示。

`run` 沒有找到實例，便沒有案例可顯示，只說明在多大的範圍內一無所獲，以及該怎麼辦。`Story` 指名了三個時刻，`for 2` 便無從滿足：

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

錯的幾乎總是範圍：請寫 `for 4`，或 `for 2 but 3 State`。若仍然一無所獲，便是這個 `run` 所寫的經過，為動作所禁止。這樣的事該不該發生，唯有負責人才說得準的，才去問負責人；那時[案例](questions.md#被推翻的論斷)要由您來寫。

`check` 以 `expect 1` 結尾，是說它的 `assert` 段落為假，要找的正是反例。若沒有找到，便照此說明，例如這裡的 `check PaidOnce for 4 expect 1`：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

論斷被推翻，在就它提問之前一直是錯誤。提問待答期間，檢查只說它等候負責人，並不因此失敗：

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

提問一經回答或撤回，論斷若仍被推翻，便又是錯誤。

## 跨概念的論斷

有些句子，單靠一個概念守不住。*Later*（稍後再買）的詞條講的是擱在一邊的商品，其中說「What is brought back is as it was」（取回來的，與當初一樣）；而商品原在的各個購物籃是否一如當初，要看連接 *Later* 與 *Basket* 的程式碼如何處置。這樣的句子，論斷寫在檔案 `TIES.als` 裡；檔名取自繫住各概念的紐帶，放在[設定](settings.md)以 `syncs` 指明的資料夾裡，與那段程式碼為鄰。一個專案至多有一個這樣的檔案，放在別處的 `TIES.als` 一概不讀；[沒有牆](settings.md#只有詞語沒有牆)的專案不指明這樣的資料夾，也就沒有這個檔案。它無須等誰認可<sup>[📚](../lexicon.md#認可 "accept")</sup>：其中屬於負責人的，只有引用的句子。除下列各條外，本頁關於論斷檔案的說明對它同樣適用。

- **它開啟各概念的論斷**，依各概念在 `concepts` 之下的資料夾稱呼。路徑的每一段在這裡都以大寫字母開頭，`-` 則寫作 `_`：`src/basket` 的論斷以 `open Basket as B` 開啟，其簽章 `Item` 便稱作 `B/Item`；`src/kept/for-later` 的，以 `open Kept/For_later as L` 開啟。所以 `run` 雖是 Alloy 留作己用的詞，資料夾 `run` 仍可開啟。照此若得不出 Alloy 能用的名字，資料夾便打不開，如 `int`、`string` 和 `2024`。兩個資料夾若得出同一個名字，如 `for-later` 和 `for_later`，只開啟其中一個，不作提示。概念沒有論斷，便無可開啟。
- 若有 `CONCEPT.proposed.als` 在等候負責人，開啟的便是那一份。`four-loops accept` 只試該概念自身的論斷，`check` 則連 `TIES.als` 的也試。
- **檢驗與別處的論斷相同**，由檔案自身的宣告推導而來。開啟的論斷不在這裡再檢查一遍：那是其所屬概念的事。那些論斷裡的事實在這裡同樣有效，所以 `TIES.als` 可能與其中某一個衝突。這時檢查結果會列出 `TIES.als` 中互相衝突的事實；若用不著其中任何一個便已衝突，則說明還該往哪裡看：

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **論斷的句子須出現在某個概念的詞條裡**，但不註明是哪一個。哪份詞條裡都沒有，是錯誤；只是某份提議改動了它，則是附註：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **論斷被推翻，在它成立之前一直是錯誤**。這裡不就它提問：詞條可能份份都對，錯在連接概念的程式碼，所以 `question ask --claim` 只受理單一概念的論斷。案例顯示各概念的東西，都冠以檔案開啟該概念時所取的名字；最後一行說明該往哪裡看：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- `run` 若一無所獲，既沒有案例，也不歸咎於程式碼。可能是範圍太小。它若略去程式碼所做的某件事，以顯出某個許諾會因此落空，一無所獲便說明檔案裡沒有哪一處用得著那件事：

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- 打不開的一概拒絕，並附上打得開的名字。某個詞若已不在概念的論斷裡，錯誤記在 `TIES.als` 用到它的那一行；論斷若遭 Alloy 拒絕，錯誤記在其概念名下，`TIES.als` 若開啟了它，也另記一個：

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

這個檔案與它所講的程式碼是否相符，並無檢查把關：誰改了那段程式碼，誰就改這個檔案。[如何寫一個](../how-to/state-a-claim.md#幾個概念共守的句子)，有 *Basket* 和 *Later* 的示範。

## 沒有判定

有些論斷既未成立，也未被推翻：這時檢查寫的是 `undecided`（未決）；若沒有發現錯誤，[結束狀態](commands.md#結束狀態)為 3。

- 某道命令超過了時限，即[設定](settings.md)裡的 `timeout`。其他命令照樣執行；唯有檢驗 *consistent*（一致）的命令一逾時，其餘便都終止；逾時滿四道，four-loops 便放棄該檔案，在原該寫判定之處說明。其他概念照樣檢查。
- Java 未及回答便停了。附註引用它最後寫下的幾行。
- 沒有 Alloy 可問：沒有 Alloy 6.2 的 jar，沒有 Java，或者所指的最佳化求解器資料夾名不副實（[環境](environment.md)）。

## 求解器

- 凡須檢查的檔案，Alloy 都在同一個 JVM 裡依次處理；只有命令超過時限，或記憶體耗盡，four-loops 才重新啟動它。`check --fresh` 的 `claims:` 一行，寫明執行的是哪個求解器，其原生函式庫是否經過最佳化（[給 Alloy 提速](../how-to/speed-up-alloy.md)）。設定所指的求解器若載入不了，便由較慢的 SAT4J 代替，並以附註說明。
- Pardinus 的符號界限已經關掉：Alloy 6.2 給每個欄位都加上它，耗時便隨關係數目的平方增長（[Alloy 何以時快時慢](../why/why-alloy-is-slow-or-fast.md)）。

## 快取

檔案的判定存放在[使用者的快取](environment.md)裡，以指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>為鍵，凡左右判定的都計算在內：論斷的文字、設定、檢驗的程式碼、jar 和求解器；`TIES.als` 則連它所指名的各概念的論斷也算上。快取裡有行號而沒有路徑，所以同一份文字不論放在哪裡，判定都相同。以上各項若無一改變，檢查便不啟動 JVM，在哪個工作樹或複製（clone）下來的儲存庫裡都一樣。`four-loops check --fresh` 會重新去問 Alloy。有下列情形之一，檔案的判定不予儲存：某道命令超過時限，因而缺了一項判定；尋找互相衝突的事實，到時限而中止；SAT4J 代替了設定所指的求解器。

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
