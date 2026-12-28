# 命令

`four-loops <command> [options]`。命令作用於目前資料夾所屬的專案（[專案在哪裡](settings.md#專案在哪裡)）；`init` 則把目前資料夾變成專案。`four-loops --help` 列出各道命令，`four-loops <command> --help` 給出一道命令的選項，`four-loops --version` 給出版本。

| 命令 | 作用 | 詳見 |
|---|---|---|
| `init <rust\|python\|clojure>` | 給目前資料夾 four-loops 所需的一切，不論它是新專案，還是既有程式碼的專案。 | [範本](template.md) |
| `check [--fresh]` | 說明專案的概念有什麼不對，以及什麼在等候負責人。帶 `--fresh` 時，連快取已知的內容也重新詢問 Alloy。 | [下文](#check) |
| `ask [<word or phrase>]` | 說明一個詞在此處的含義，以及程式碼中哪些名字含有它；不帶詞時，列出每一個名字。 | [命名建議](advice.md#詢問) |
| `keep <name> '<why>'` | 說明一個得到過提醒的名字為何保留。 | [命名建議](advice.md#說明名字為何保留) |
| `page` | 重寫由詞條生成的內容：詞彙頁、每個概念資料夾的檔案、牆的配置。 | [下文](#page) |
| `accept [<concept>]` | 向負責人展示等候中的內容，或只展示一個概念，並接收 `yes` 或 `no`。 | [認可](acceptance.md#accept) |
| `decline <concept>` | 供負責人移除一個概念的提議。 | [認可](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | 向負責人提出一個提問，從標準輸入讀取，或關於一條被推翻的論斷。 | [提問](questions.md#提問的內容) |
| `question show [<id>]` | 展示一個提問，或等候負責人的每一個，回答之前不顯示其推薦。 | [提問](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | 接收負責人的回答；帶 `--choice` 時，則記錄負責人在對話中所說的。 | [提問](questions.md#answer) |
| `question withdraw <id>` | 移除一個不再要緊的提問。 | [提問](questions.md#withdraw) |
| `journal` | 向負責人展示 four-loops 的每個部分做了什麼，結果如何。 | [紀事](journal.md#負責人讀到什麼) |
| `journal mark <number> <right\|wrong> [<words>]` | 供負責人把一個事件標註為對或錯。 | [紀事](journal.md#標註) |
| `hook claude` | 回答 Claude Code 的掛鉤，從標準輸入讀取一個 JSON 事件。 | [掛鉤](hook.md) |

其中四條只歸負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>，需要終端機，沒有終端機便拒絕：`accept`、`decline`、`journal mark`，以及不帶 `--choice` 的 `question answer`。`question withdraw` 所針對的提問若已有回答，或其檔案無法解讀，也是如此。

## 各命令寫入的檔案

路徑從專案的根算起。不在此列的命令，不在專案裡寫入任何東西。

| 命令 | 寫入 | 移除 |
|---|---|---|
| `init` | [範本的檔案](template.md#檔案)，從不頂替已有的檔案 | |
| `page` | `AGENTS.md` 或[設定所指名的檔案](page.md#在另一個檔案裡)、每個概念資料夾的 `CLAUDE.md`、`.four-loops/walls/` | |
| `accept` | 由提議而來的 `CONCEPT.md` 和 `CONCEPT.als`、`.four-loops/accepted/`、回答得到落實的日期，以及 `page` 所寫入的一切 | 已認可或已婉拒的提議；已不在的概念的記錄、因提議而改名的概念的舊記錄，以及記錄的副本 |
| `decline` | 對於僅為提議的概念，`page` 所寫入的一切 | 該概念的提議 |
| `question ask`、`question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | 該檔案 |
| `hook claude` | 負責人在 [Claude 的對話方塊](questions.md#在-claude-的對話方塊裡) `AskUserQuestion` 裡回答時，也是該檔案 | |

`ask`、`keep`、`check`、`accept`、`decline`、`journal mark`、`hook`，以及 `question` 除 `show` 之外的各命令，還把[所發生的事](journal.md#記錄什麼)添入紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>；紀事位於 git 自己的資料夾裡，不在專案的檔案樹裡。

`check`、`accept` 和 `question ask --claim` 可能會詢問 Alloy，其判定儲存在專案之外，在[使用者的快取](environment.md)裡。

## 結束狀態

| 狀態 | 含義 |
|---|---|
| 0 | 通過，或已完成，有什麼在等候負責人時也是如此。 |
| 1 | 檢查發現了錯誤，或命令拒絕了所要求的事。 |
| 2 | 命令無法執行：沒有 `four-loops.toml`，設定無法解讀，所給的名字查無此物，或參數無法解讀。原因寫入標準錯誤，標準輸出上什麼也沒有，除非 `accept`、`decline` 或 `question answer` 在出錯之前已向負責人展示了內容。 |
| 3 | 未決：`check` 沒有發現錯誤，但有些論斷[沒有判定](claims.md#沒有判定)。 |

錯誤優先：既有錯誤，又有論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>沒有判定時，狀態為 1。唯獨 `hook` 從不以 2 結束（[回答](hook.md#回答)）。

讀取輸出的一方可以不等讀完便停下，如 `four-loops ask | head -2`：餘下的悄然丟棄，命令照樣做完其餘的工作，狀態也不變。其他任何寫入錯誤，例如磁碟已滿，都會使它停止。

## check

`four-loops check` 讀取每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[詞條](entry.md)，找出同名的概念，把每個概念與負責人對它所[認可](acceptance.md)的內容相比較，把[詞彙頁](page.md)及其旁邊的檔案與詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>相比較，找出穿過[牆](walls.md)的匯入和[將會](walls.md#將會穿牆的匯入)穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的匯入，檢驗每個有論斷的概念的[論斷](claims.md)以及[跨概念](claims.md#跨概念的論斷)的論斷，並尋找尚有未了之事的[提問](questions.md)。它不在檔案樹裡寫入任何東西；在 git 自己的資料夾裡，每有一條論斷或一處匯入自上次以來有了變化，[紀事](journal.md#記錄什麼)便添一行。有提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>在等候時，詞條和論斷按提議讀取，詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>和牆則按沒有這份提議的現狀讀取。

```mermaid
flowchart LR
  subgraph order["依此次序查找，並依此次序告知"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"有錯誤"| failed["failed（失敗）：狀態 1"]
  order -->|"沒有錯誤，但有論斷<br/>沒有判定"| undecided["undecided（未決）：狀態 3"]
  order -->|"兩者皆無，不論<br/>什麼在等候負責人"| passed["passed（通過）：狀態 0"]
```

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
awaiting the owner: acceptance: Delivery was never accepted
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
error: claim: src/pantry/CONCEPT.als:7: not vacuous: put: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run put expect 0` says so
claims: 16 of 17 checks passed in 469 ms
walls: 7 files and 5 imports read, 1 file in no concept's folder: src/main.rs
failed: 3 errors; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

它依此次序印出：

1. 每項發現一行，`<level>: <area>: <message>`。等級為 `error`（錯誤），它使檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>失敗；或為 `awaiting the owner`（等候負責人），或為 `note`（附註），後兩者都不會使檢查失敗。方面為 `entry`（詞條）、`acceptance`（認可<sup>[📚](../lexicon.md#認可 "accept")</sup>）、`page`（詞彙頁）、`wall`（牆）、`claim`（論斷）或 `question`（提問）。關於檔案的訊息，以從專案的根算起的路徑指名檔案，有行號時附上行號。[論斷被推翻](claims.md#被推翻的論斷)時，其案例跟在該行之後，各行以兩個空格開頭。可能隱藏文字的字元會[以跳脫形式顯示](acceptance.md#accept)。
2. 關於全部論斷的一行：通過了多少項[檢驗](claims.md#各項檢驗)，以及 Alloy 為此用了多少毫秒，[早先的檢驗](claims.md#快取)所用的也計算在內。Alloy 沒有什麼要重新檢驗時，不給出時間。帶 `--fresh` 時，後面還有求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>和 Alloy 的版本，因為這時間取決於它們：`minisat with optimised natives, Alloy 6.2.0.202501090817`（minisat，用最佳化過的原生函式庫）。沒有論斷時為 `claims: none`；Alloy 全無判定時為 `claims: not checked: whether the sentences of each text hold together is not known`（未檢驗：每段文字的句子能否同時成立，不得而知）。
3. 關於牆的一行，即所讀內容的[計數](walls.md#計數)；在[沒有牆](settings.md#只有詞語沒有牆)的專案裡則為 `walls: none, since four-loops.toml names no folder for them`（沒有牆，因為 four-loops.toml 沒有為它們指名資料夾）。
4. 最後一行：`passed`（通過）；`failed:`（失敗）加錯誤數；或 `undecided:`（未決）加有某條論斷沒有判定的概念數，其中 `TIES.als` 另算一個概念。沒有什麼等候負責人時，通過的檢查會說明：`passed; nothing awaits the owner`（通過；沒有什麼等候負責人）。若有，則接著說明有多少，然後是處理它們的命令，依應當執行的次序：有概念在等候時是 `accept`，有提問在等候時是帶第一個提問的 `question answer`。第一道命令是完整的，從任何資料夾都能執行。`accept` 在先，除非某個等候中的概念有關於它的待答的提問：這時第一個這樣的提問排在它前面，因為回答可能改變要認可的文字。提問的主題若[像 `accept` 那樣](acceptance.md#accept)指名一個概念，便是關於該概念的提問。被推翻的論斷不計，計的是它的提問。

有概念在等候，又有關於它的待答的提問時，最後一行是：

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` 寫入[詞彙頁](page.md)、每個概念資料夾的 `CLAUDE.md` 和[牆的配置](walls.md#沒有-four-loops-的伺服器上的牆)，為它所改動的每個檔案印出一行，然後說明該拿它們怎麼辦。在[沒有牆](settings.md#只有詞語沒有牆)的專案裡，它只寫詞彙頁。

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

所寫的檔案若全在 git 忽略之列，它便不提提交。與詞條相符的檔案不動；全都相符時，它會說明。`four-loops accept` 在每次認可之後做同樣的事，負責人對僅為提議的概念說「不」之後，也是如此。

下列情形，它什麼也不寫，說明原因，並以 1 結束：某個 `CONCEPT.md` 無法解讀；詞彙頁的標記<sup>[📚](../lexicon.md#標記 "marker")</sup>[不是恰好一對](page.md#詞彙頁的位置)；或它要寫的某個檔案是連結，或位於一個本身是連結的資料夾裡，因為連結所指之物可能還供其他專案使用。`AGENTS.md` 若指向專案的另一個檔案，[不在此列](page.md#詞彙頁的位置)。

<!-- translates d4f6b49906b107296c2e3b5dc90112af7a805bf1 -->
