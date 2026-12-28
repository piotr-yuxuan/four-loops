# 概念的論斷

論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>用 Alloy 寫明詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡的一句話，讓求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>可以設法推翻它。一個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的論斷，就是其資料夾裡、[詞條](entry.md)旁邊的檔案 `CONCEPT.als`；概念也可以沒有論斷。檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>論斷的是 [`four-loops check`](commands.md#check)。幾個概念共同守住的句子，另在一個檔案 `TIES.als` 裡提出論斷，詳見[跨概念的論斷](#跨概念的論斷)。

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

有兩種情形，要找的沒有找到，卻不是錯誤：論斷被推翻，而關於它的提問待答，這時它[等候負責人](#被推翻的論斷)；述詞是 Alloy [無法搜尋](#各項檢驗)的，這時得到一則附註。

| 想知道 | 閱讀 |
|---|---|
| `CONCEPT.als` 可以包含什麼 | [檔案](#檔案)、[論斷的句子](#論斷的句子)、[兩個時刻之間的動作](#兩個時刻之間的動作) |
| 檢查些什麼，在哪個範圍內 | [各項檢驗](#各項檢驗) |
| `check` 的一行說的是什麼 | [檢查結果的寫法](#檢查結果的寫法)、[被推翻的論斷](#被推翻的論斷)、[沒有判定](#沒有判定) |
| 怎樣為幾個概念共同守住的事提出論斷 | [跨概念的論斷](#跨概念的論斷) |
| 執行什麼，儲存什麼 | [求解器](#求解器)、[快取](#快取) |
| 一個成立的論斷價值幾何 | [論斷的價值](../why/what-a-claim-is-worth.md) |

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

- 檔案依 Alloy 6.2 書寫，每個概念一個模組。它不開啟專案裡的任何其他檔案，只有 [`TIES.als`](#跨概念的論斷) 才這樣做：Alloy 單獨讀它，所以能開啟的只有 Alloy 內建函式庫裡的模組，如 `util/ordering`。論斷若開啟在磁碟別處找到的檔案，會遭到拒絕。
- 行以 `\n` 或 `\r\n` 結尾。單獨一個歸位字元（carriage return）是錯誤，查出它用不著 Alloy：對 Alloy 而言，它結束一行，因而也結束一條註解；對讀這個檔案的人，卻不是如此。U+0085、U+2028 和 U+2029 這幾個其他的行分隔字元同樣是錯誤，Alloy 在它們那裡，比多數編輯器多數出一行。
- 檔案裡的每個 `run` 和每個 `check` 都是一個論斷。`run` 期望有一個實例，`check` 期望沒有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>；`expect 0` 和 `expect 1` 則另作規定。
- 論斷以其命令的名字為名：`check PaidOnce` 的是 `PaidOnce`，`Again: check PaidOnce` 的是 `Again`，`run Story { ... }` 的是 `Story`。沒有名字的命令 `check { ... }` 照樣檢查，只是誰也不能指名就它提問。
- 幾道命令可以寫明同一個論斷，如 `check PaidOnce for 4` 和 `check PaidOnce for 8`。其中一條推翻它，它便被推翻；否則，只要其中一條沒有判定，它就[沒有判定](#沒有判定)。
- 沒有命令檢查的 `assert` 段落是錯誤：它從沒有拿去問過，看上去卻會像一個成立的論斷。
- 有 `CONCEPT.proposed.als` 等候負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的[認可](acceptance.md)時，檢查的是它裡面的論斷。

## 論斷的句子

論斷在緊靠其上的註解行裡，引用它所寫明的那句詞條：`check` 若指名了一個 `assert` 段落，就在該段落上方，否則在命令上方。

- 註解行是以 `--` 或 `//` 開頭、緊接宣告的那些行，其間沒有空行，也沒有別的文字。區塊註解 `/* ... */` 裡沒有引文可言。
- 引文從這些行裡的第一個雙引號起，到最後一個雙引號止。註解的符號去掉，各行以一個空格相連，所以長句可以分作幾行。句子內部的雙引號屬於句子本身。
- 一個論斷引用一句話。

這句話必須出現在詞條裡，[依詞語比對](entry.md#句子)。若不在，論斷與詞條便已漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>開來，這是錯誤：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

若只是[提議](acceptance.md)的詞條裡沒有這句話，則是一則附註，這樣負責人的回答便不會使任何東西失敗：提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>改了句子，`CONCEPT.proposed.als` 應當寫明新的句子。什麼也沒有引用的 `check`，也得到一則附註：

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## 兩個時刻之間的動作

論斷是靜態的：它們不知時間為何物。動作是關於兩個時刻的述詞，即動作之前的狀態和之後的狀態，如上面的 `place` 和 `pay`。給兩者取名 `pre` 和 `post` 很合適，因為 Alloy 6 把 `before`、`after` 和撇號留作己用。

- 無論發生什麼都始終為真的事，應就任意動作提出論斷，即上面的 `step`，而不是就某一個動作。
- 運作原理是對幾個有名字的時刻的一次 `run`，即上面的 `Story`。
- 關係的變化用 `++`，它替換一個值。在 `lone` 的欄位上，`+` 會使第二個值成為不可能，而不是成為錯誤，論斷便會空洞地成立。
- `var`、撇號，以及時間運算子 `always`、`eventually`、`after`、`before`、`historically`、`once`、`until`、`releases`、`since`、`triggered` 和 `;`，不論出現在哪裡都是錯誤，各註明所在的行。即使沒有任何 `var`，Alloy 也接受這些運算子，而那時它們的意思並非作者的本意。該檔案的論斷因此不再檢查。

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## 各項檢驗

除了檔案自己的論斷，four-loops 還從它的宣告裡推導出四項檢驗<sup>[📚](../lexicon.md#檢驗 "check")</sup>。誰也不必動手去寫。

| 檢驗 | 對象 | 何時通過 | 執行次數 |
|---|---|---|---|
| consistent（一致） | 全部論斷，作為整體 | 有一個實例滿足每個事實 | 一次；範圍內一個也容不下時，以 `confirm_scope` 再一次；那裡也沒有時，在同樣的兩個範圍內，為每個事實各一次或兩次，以找出互相衝突的事實 |
| not vacuous（非空） | 每個可以為空的簽章、每個欄位、每個無參數的函式 | 有某個實例使它非空 | 合起來一次；只有這一次一無所獲時，才每個對象一次 |
| | 每個帶參數、且沒有 `run` 指名的述詞 | 有某些值滿足它 | 每個述詞一次 |
| distinct（相異） | 型別相同的欄位、無參數函式或子集簽章，每兩個一對 | 有某個實例使兩者取值不同 | 先前的實例已經區分開的一對，不執行；此後每輪一次，直到再沒有實例能區分餘下的任何一對 |
| independent（獨立） | 每個欄位，以及每個子集簽章的外延 | 其他每一個都不變時，它可以變化；唯子集簽章的欄位除外，它們隨其原子一同變化 | 每個對象一次 |
| asserted（已提出） | 檔案裡的每個 `run` 和每個 `check` | 它找到所期望的 | 各一次，在自己的範圍內 |
| | 每個沒有 `check` 指名的 `assert` 段落 | 從不 | 不執行 |

- 推導的檢驗在[設定](settings.md)給出的範圍<sup>[📚](../lexicon.md#範圍 "scope")</sup>內執行，預設為 3。在那裡失敗的，以 `confirm_scope`（預設為 5）再試一次，仍然失敗才算失敗，因為小範圍裡可能缺少會讓它通過的原子。
- 檔案自身的命令，範圍照所寫的取用，而只有 `run` 才會顯出範圍太小。`check` 的範圍若小到無可嘗試，如 `check PaidOnce for 0`，便找不到反例，一聲不響地通過。
- **一致性的檢驗一旦失敗，其餘的便都停下**：既然一個實例也沒有，其他每個判定就都是空的。它列出在兩個範圍內都沒有實例能同時滿足的那些事實，其中每一個都不可或缺。宣告，以及跟在宣告之後、寫在大括號裡的事實，自始至終有效，不予列出：

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  若一個事實也不需要，則以 `the declarations alone allow none`（單憑宣告便一個也不容許）結尾。搜尋這些事實若超過 `timeout`，列出的可能多於必需，也可能說 `which facts conflict was not found in time`（哪些事實互相衝突，未能及時找出）。
- *distinct*（相異）失敗，意味著一個想法宣告了兩次：兩處宣告，留其一。
- **永遠不可能發生的動作**，會使關於它的每個論斷都空洞地成立，所以述詞也要檢驗。有 `run` 指名的述詞，如 `run pay for 6` 所指的，則交給那道命令及其範圍：六個時刻的故事，五個裡放不下。`run` 只在自己的區塊裡用到的述詞，不算它所指名的。若要特意說明一個述詞永不成立，請寫 `run <name> expect 0`。
- 有些述詞，`check` 可以用，Alloy 卻無法搜尋其值，例如對集合作量化的述詞。這時有一則附註指出該述詞，並給出 Alloy 的理由；其他每項檢驗照常執行，沒有什麼因此失敗。
- *independent*（獨立）通過，意思是**沒有證明它可由別處推出**：一個對象，若只在這些範圍之外才由某個事實固定下來，仍可能通過。失敗則意味著其他宣告已把該對象固定：它應當寫進函式，不然就是固定它的那個事實說得過頭了。`sig Reserved in Item { to: one Shopper }` 的每個原子都有一位 shopper，這並不固定什麼：一件商品被預留，或不再被預留，都是連同它的 `to` 一起。

## 檢查結果的寫法

檢驗失敗是錯誤，沒有判定則是附註。先是路徑，以及論斷或述詞所在的行，其後依次是檢驗、對象和所發現的內容：

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

Alloy 拒絕的論斷，或因解析不通，或因某道命令要求了 Alloy 無法執行的東西，都是一個錯誤，其中有 Alloy 給出的行和欄；這時該檔案的任何檢驗都沒有判定：

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

不在 Alloy 內建函式庫裡的模組，在開啟它的那一行遭到拒絕，依那裡所寫的名字：

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Alloy 的訊息若提到這個檔案，給出的是論斷相對於專案根目錄的路徑。

Alloy 留作己用的詞，如 `since`、`set` 或 `open`，若被當作名字，檢查結果會先指出這個詞，再給出 Alloy 的訊息；後者只說那裡可以出現哪些符號：

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

單獨的歸位字元也是錯誤，其他的行分隔字元亦然，位置是讀者看到它的那一行和那一欄：

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

Alloy 接受了論斷、卻覺得其中有異樣時，便有一則附註，用 Alloy 自己的話，附上它給出的位置：例如沒有誰用到的變數，或永遠為空的項。這裡 `payment` 之前漏寫了狀態，本意是 `s.placed.(s.payment)`。這個 `assert` 段落成立，卻是空洞地成立，唯有附註透露此事：

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

沒有判定的命令這樣寫：

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## 被推翻的論斷

被推翻的論斷，會顯示它的句子，以及推翻它的案例。`pay` 裡若沒有 `and no pre.payment[o]`，一張訂單便可能付兩次錢：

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
- 再往下，變數所指的每個原子各佔一行，依照同一次序：先是它的子集簽章，如 `in Reserved`，然後是它的各個欄位，空的寫作 `nothing`。沒有變數指到的原子，照此接在後面；最後，既無欄位又無子集的原子合寫在一行。
- 沒有哪個原子會省去，因為推翻論斷的可能是其中任何一個。`all o: Order | lone of.o` 說一張訂單至多付一次錢，其中沒有變數指到這張訂單的兩筆付款。`all s: State - last | s.done in s.next.done` 說做完的事始終算是做完，其中沒有變數指到 `s` 之後的時刻。因此有些原子可能與案例無關：這裡的 `State$0`，只是 Alloy 為填滿範圍而添的一個時刻。
- 最後一行是一道命令，用來把案例[作為提問](questions.md#被推翻的論斷)交給負責人。它以概念資料夾的最後一段來稱呼概念；若那一段指的是另一個概念或好幾個概念，則用整個資料夾，即 `src/order.PaidOnce`。沒有名字的論斷沒有這道命令：這一行說明如何給它命名。

本該一無所獲的 `run`，即 `expect 0`，以同樣的方式顯示它找到的東西。

`run` 沒有找到實例，便沒有案例可顯示。它的各行給出在哪個範圍內一無所獲，以及該怎麼辦。`Story` 指名了三個時刻，所以 `for 2` 時沒有什麼能滿足它：

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

錯的幾乎總是範圍：請寫 `for 4`，或 `for 2 but 3 State`。若仍然一無所獲，那麼這個 `run` 講的，便是動作所禁止的故事。只有當這件事該不該發生，除了負責人誰也說不準時，才去問負責人；那時[案例](questions.md#被推翻的論斷)要由您來講。

以 `expect 1` 結尾的 `check`，是說它的 `assert` 段落為假，要的是一個反例。若沒有找到，它的各行便會說明，例如這裡的 `check PaidOnce for 4 expect 1`：

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

被推翻的論斷是錯誤，直到有人就它提問為止。提問待答期間，檢查說它等候負責人，並不因它而失敗：

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

提問一經回答或撤回，論斷若仍被推翻，便又是錯誤。

## 跨概念的論斷

有些句子，單靠一個概念守不住。*Later*（稍後再買）的詞條講的是擱在一邊的商品，其中說「What is brought back is as it was」（取回來的，與當初一樣）；而這樣一件商品所在的各個購物籃，是否與當初一樣，取決於連接 *Later* 與 *Basket* 的程式碼如何處置它們。這樣的句子，在檔案 `TIES.als` 裡提出論斷；檔案以繫住各概念的紐帶為名，放在[設定](settings.md)以 `syncs` 指明的資料夾裡，與那段程式碼為鄰。一個專案有一個這樣的檔案，或者沒有；放在任何別處的 `TIES.als` 不予讀取；[沒有牆](settings.md#只有詞語沒有牆)的專案沒有指明這樣的資料夾，因而也沒有這個檔案。它不等候任何人的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>：只有它引用的句子屬於負責人。本頁關於論斷檔案所說的一切，對它同樣適用，但下列各條除外。

- **它開啟各概念的論斷**，每一個都依其在 `concepts` 之下的資料夾。路徑的每一段在那裡都以大寫字母開頭，`-` 則寫作 `_`：`src/basket` 的論斷以 `open Basket as B` 開啟，其簽章 `Item` 便稱作 `B/Item`；`src/kept/for-later` 的，以 `open Kept/For_later as L` 開啟。因此資料夾 `run` 可以開啟，儘管 `run` 是 Alloy 留作己用的詞。若這樣得不出一個合乎 Alloy 的名字，資料夾便打不開，如 `int`、`string` 和 `2024`。兩個資料夾若得出同一個名字，如 `for-later` 和 `for_later`，只打開其中一個，一聲不響。沒有論斷的概念，沒有什麼可開啟。
- 有 `CONCEPT.proposed.als` 等候負責人時，它開啟的是那一個。`four-loops accept` 只試該概念自身的論斷，`check` 則連 `TIES.als` 的也試。
- **檢驗與任何論斷的檢驗相同**，依據的是檔案自身所宣告的東西。它開啟的東西，不在那裡再檢查一遍：那是其所屬概念的事。它開啟之物的事實，在它之中也成立，所以它可能與其中某一個相衝突。這時檢查結果會列出 `TIES.als` 中互相衝突的事實；若衝突用不著其中任何一個，則說明還該往哪裡看：

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **論斷的句子須出現在某個概念的詞條裡**，至於是哪一個，無處說明。沒有詞條含有它，是錯誤；只有某份提議改動了它，則是附註：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **被推翻的論斷一直是錯誤，直到它成立為止**。不就它提問，因為有可能每份詞條都對，錯在連接概念的程式碼：`question ask --claim` 只受理單個概念的論斷。案例顯示每個概念的東西，用的是檔案開啟該概念時所取的名字；最後一行說明該往哪裡看：

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- 一無所獲的 `run` 沒有案例，也不歸咎於程式碼。可能是它的範圍太小。若它略去程式碼所做的某件事，為的是顯示某個許諾會因此落空，那麼一無所獲，就是說檔案裡沒有什麼需要那件略去的事：

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- 它打不開的東西會遭到拒絕，並附上它打得開的名字。某個概念的論斷裡已經沒有的詞，在 `TIES.als` 用到它的那一行，是錯誤；Alloy 拒絕的論斷，是其概念的錯誤；`TIES.als` 若開啟它們，則同為該檔案的錯誤：

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

沒有什麼拿這個檔案與它所講的程式碼相比對：誰改了那段程式碼，誰就改這個檔案。[如何寫一個](../how-to/state-a-claim.md#為幾個概念共同守住的句子提出論斷)，以 *Basket* 和 *Later* 為例作了示範。

## 沒有判定

有些論斷既不能說成立，也未被推翻：這時檢查說 `undecided`（未決），若沒有發現錯誤，其[結束狀態](commands.md#結束狀態)為 3。

- 某道命令超過了時限，即[設定](settings.md)裡的 `timeout`。其他命令照樣執行，除非逾時的是檢驗 *consistent*（一致）的命令，它會終止其餘的；有四條逾時之後，four-loops 便放棄該檔案，並在原本給出判定之處說明。其他概念照樣檢查。
- Java 未及回答便停了。附註引用它寫下的最後幾行。
- 沒有 Alloy 可問：沒有 Alloy 6.2 的 jar，沒有 Java，或者所給的最佳化求解器資料夾並非這樣的資料夾（[環境](environment.md)）。

## 求解器

- 所有必須檢查的檔案，Alloy 都在同一個 JVM 裡依次處理；只有某道命令超過時限，或記憶體耗盡，才使 four-loops 重新啟動它。`check --fresh` 的 `claims:` 一行，寫明執行的是哪個求解器，其原生函式庫是否經過最佳化（[讓 Alloy 更快](../how-to/speed-up-alloy.md)）。設定所指的求解器載入不了時，由較慢的 SAT4J 代替，並有一則附註說明。
- Pardinus 的符號界限是關掉的：Alloy 6.2 給每個欄位都加上它，使耗時隨關係數目的平方增長（[Alloy 為什麼慢，或快](../why/why-alloy-is-slow-or-fast.md)）。

## 快取

對一個檔案的判定，存放在[使用者的快取](environment.md)裡，以一個指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>為鍵，凡決定這些判定的都計算在內：論斷的文字、設定、檢驗的程式碼、jar 和求解器；就 `TIES.als` 而言，還有它所指名的各概念的論斷。其中存有行號而沒有路徑，所以同一份文字不論放在哪裡，判定都相同。以上各項若無一改變，檢查便不啟動 JVM，在任何工作樹或複製（clone）下來的儲存庫裡都一樣。`four-loops check --fresh` 會重新去問 Alloy。下列情形，對檔案的判定不予儲存：某道命令超過時限，致使其中缺了一項判定；搜尋互相衝突的事實時，因時限而中止；SAT4J 代替了設定所指的求解器。

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
