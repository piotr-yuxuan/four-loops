# 命令

`four-loops <command> [options]`。命令作用於目前資料夾所屬的專案（[專案在哪裡](settings.md#專案在哪裡)）；`init` 則把目前資料夾變成專案。`four-loops --help` 列出各道命令，`four-loops <command> --help` 列出某道命令的選項，`four-loops --version` 顯示版本。

| 命令 | 作用 | 詳見 |
|---|---|---|
| `init <rust\|python\|clojure>` | 為目前資料夾備齊 four-loops 所需的一切，新專案、已有程式碼的專案都行。 | [範本](template.md) |
| `check [--fresh]` | 說明專案的概念哪裡不對，又有什麼在等候負責人。加上 `--fresh`，快取已知的也重新詢問 Alloy。 | [下文](#check) |
| `ask [<word or phrase>]` | 說明某個詞在這裡是什麼意思，程式碼中又有哪些名字含有這個詞；不寫詞，則列出所有名字。 | [命名建議](advice.md#詢問) |
| `keep <name> '<why>'` | 名字得到過提醒而仍要保留，說明原因。 | [命名建議](advice.md#說明名字為何保留) |
| `page` | 重寫由詞條產生的內容：詞彙頁、每個概念資料夾的檔案、牆的設定檔。 | [下文](#page) |
| `accept [<concept>]` | 向負責人展示等候中的內容，或只展示一個概念，並接收 `yes` 或 `no`。 | [認可](acceptance.md#accept) |
| `decline <concept>` | 供負責人移除某個概念的提議。 | [認可](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | 向負責人發起提問，內容從標準輸入讀取，或者就某條被推翻的論斷而問。 | [提問](questions.md#提問的內容) |
| `question show [<id>]` | 展示某個提問，或所有等候負責人的提問；負責人回答之前，不顯示推薦。 | [提問](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | 接收負責人的回答；加上 `--choice`，則記錄負責人在對話中所說的。 | [提問](questions.md#answer) |
| `question withdraw <id>` | 移除不再要緊的提問。 | [提問](questions.md#withdraw) |
| `journal` | 向負責人展示 four-loops 的每個部分做了什麼，結果如何。 | [紀事](journal.md#負責人讀到什麼) |
| `journal mark <number> <right\|wrong> [<words>]` | 供負責人把某個事件標註為對或錯。 | [紀事](journal.md#標註) |
| `hook claude` | 回答 Claude Code 的掛鉤，從標準輸入讀取一個 JSON 事件。 | [掛鉤](hook.md) |

其中四道只歸負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>，須在終端機上執行，沒有終端機便拒絕：`accept`、`decline`、`journal mark`，以及不帶 `--choice` 的 `question answer`。提問若已有回答，或提問的檔案無法解讀，`question withdraw` 也是如此。

## 各命令寫入的檔案

路徑從專案的根算起。表中沒有的命令，在專案裡什麼也不寫。

| 命令 | 寫入 | 移除 |
|---|---|---|
| `init` | [範本的檔案](template.md#檔案)，從不頂替已有的檔案 | |
| `page` | `AGENTS.md` 或[設定所指定的檔案](page.md#在另一個檔案裡)、每個概念資料夾的 `CLAUDE.md`、`.four-loops/walls/` | |
| `accept` | 照提議寫成的 `CONCEPT.md` 和 `CONCEPT.als`、`.four-loops/accepted/`、回答落實的日期，以及 `page` 所寫的一切 | 已認可或已婉拒的提議；概念已不在的，移除其記錄；概念因提議而改名的，移除其舊記錄；記錄若有副本，也移除 |
| `decline` | 概念若尚在提議，則寫入 `page` 所寫的一切 | 該概念的提議 |
| `question ask`、`question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | 該檔案 |
| `hook claude` | 負責人若在 [Claude 的對話方塊](questions.md#在-claude-的對話方塊裡) `AskUserQuestion` 裡回答，也寫該檔案 | |

`ask`、`keep`、`check`、`accept`、`decline`、`journal mark`、`hook`，以及 `question` 除 `show` 之外的各命令，還把[所發生的事](journal.md#記錄什麼)記入紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>；紀事放在 git 自己的資料夾裡，不在專案的檔案樹裡。

`check`、`accept` 和 `question ask --claim` 可能會詢問 Alloy；所得的判定不放在專案裡，而是保存在[使用者的快取](environment.md)裡。

## 結束狀態

| 狀態 | 含義 |
|---|---|
| 0 | 通過，或已完成；即使有什麼在等候負責人，也是如此。 |
| 1 | 檢查發現了錯誤，或命令拒絕照辦。 |
| 2 | 命令無法執行：沒有 `four-loops.toml`，設定無法解讀，所給的名字查無此物，或參數無法解讀。原因寫到標準錯誤；標準輸出上什麼也沒有，只有 `accept`、`decline` 或 `question answer` 出錯之前已向負責人展示的內容除外。 |
| 3 | 未決：`check` 沒有發現錯誤，但有些論斷[沒有判定](claims.md#沒有判定)。 |

錯誤優先：既有錯誤，又有論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>沒有判定的，狀態為 1。唯獨 `hook` 的結束狀態從不為 2（[回答](hook.md#回答)）。

讀取輸出的一方可以不等讀完便停下，如 `four-loops ask | head -2`：餘下的悄然丟棄，命令照樣做完其餘的工作，狀態也不變。寫入時若出別的錯，例如磁碟已滿，命令便就此停止。

## check

`four-loops check` 讀取每個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的[詞條](entry.md)，找出同名的概念；拿每個概念與負責人所[認可](acceptance.md)的相比較，拿[詞彙頁](page.md)及其旁邊的檔案與詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>相比較；找出穿過[牆](walls.md)的匯入，以及[將會](walls.md#將會穿牆的匯入)穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的匯入；概念若有[論斷](claims.md)，便加以檢驗，[跨概念](claims.md#跨概念的論斷)的論斷也一併檢驗；最後尋找尚有未了之事的[提問](questions.md)。檔案樹裡什麼也不寫；論斷或匯入自上次以來若有變化，每一處變化，便在 git 自己的資料夾裡為[紀事](journal.md#記錄什麼)添一行。若有提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>在等候，詞條和論斷依提議讀取，詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>和牆則依現狀讀取，不計提議。

```mermaid
flowchart LR
  subgraph order["依此次序尋找，也依此次序告知"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"有錯誤"| failed["failed（失敗）：狀態 1"]
  order -->|"沒有錯誤，但有論斷<br/>沒有判定"| undecided["undecided（未決）：狀態 3"]
  order -->|"兩者皆無，不論<br/>有無等候負責人的"| passed["passed（通過）：狀態 0"]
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

印出的內容，次序如下：

1. 每項發現一行，寫作 `<level>: <area>: <message>`。等級有三：`error`（錯誤），檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>便告失敗；`awaiting the owner`（等候負責人）和 `note`（附註），檢查都不因此失敗。方面有六：`entry`（詞條）、`acceptance`（認可<sup>[📚](../lexicon.md#認可 "accept")</sup>）、`page`（詞彙頁）、`wall`（牆）、`claim`（論斷）和 `question`（提問）。訊息若關乎某個檔案，便寫出從專案的根算起的路徑，有行號的附上行號。[論斷被推翻](claims.md#被推翻的論斷)的，案例跟在該行之後，各行以兩個空格開頭。字元若可能隱藏文字，便[以跳脫形式顯示](acceptance.md#accept)。
2. 全部論斷合為一行：通過了多少項[檢驗](claims.md#各項檢驗)，Alloy 為此用了多少毫秒，[早先的檢驗](claims.md#快取)所用的也計算在內。Alloy 若沒有什麼要重新檢驗，便不寫時間。加上 `--fresh`，後面還寫出求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>和 Alloy 的版本，用時多少正取決於此：`minisat with optimised natives, Alloy 6.2.0.202501090817`（minisat，用最佳化過的原生函式庫）。沒有論斷的，寫作 `claims: none`；Alloy 一個判定也沒有給出的，寫作 `claims: not checked: whether the sentences of each text hold together is not known`（未檢驗：每份文字的句子能否同時成立，不得而知）。
3. 牆也占一行，即所讀內容的[計數](walls.md#計數)；專案若[沒有牆](settings.md#只有詞語沒有牆)，則寫作 `walls: none, since four-loops.toml names no folder for them`（沒有牆，因為 four-loops.toml 沒有為牆指定資料夾）。
4. 最後一行：`passed`（通過）；`failed:`（失敗），後面是錯誤的個數；或 `undecided:`（未決），後面是概念的個數，凡有論斷沒有判定的概念都計入，`TIES.als` 另算一個。檢查通過而沒有什麼等候負責人的，會寫明：`passed; nothing awaits the owner`（通過；沒有什麼等候負責人）。若有，則接著寫出有多少，再寫出處理的命令，依應當執行的先後排列：有概念在等候，便有 `accept`；有提問在等候，便有 `question answer`，帶上第一個提問。第一道命令寫得完整，在任何資料夾裡都能執行。`accept` 在先；但等候的概念若有相關的提問待答，回答可能改變要認可的文字，所以這類提問中的第一個，要排在 `accept` 之前。提問的主題若[像 `accept` 那樣](acceptance.md#accept)寫出某個概念，便與那個概念相關。被推翻的論斷不計入，計入的是由此而來的提問。

既有概念在等候，又有相關的提問待答，最後一行便是：

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` 寫入[詞彙頁](page.md)、每個概念資料夾的 `CLAUDE.md` 和[牆的設定檔](walls.md#沒有-four-loops-的伺服器上的牆)，每改動一個檔案，便印出一行，然後說明這些檔案該如何處置。專案若[沒有牆](settings.md#只有詞語沒有牆)，則只寫詞彙頁。

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

所寫的檔案若全在 git 忽略之列，便不提「提交」二字。與詞條相符的檔案不動；全都相符的，會說明一聲。`four-loops accept` 每次認可之後，也做同樣的事；概念若尚在提議，負責人答「不」之後亦然。

遇有下列情形，什麼也不寫，只說明原因，並以狀態 1 結束：某個 `CONCEPT.md` 無法解讀；詞彙頁的標記<sup>[📚](../lexicon.md#標記 "marker")</sup>[不是恰好一對](page.md#詞彙頁的位置)；要寫的某個檔案是連結，或所在的資料夾是連結，而連結所指的內容，別的專案可能也在用。`AGENTS.md` 若是連結，指向專案的另一個檔案，則[不在此列](page.md#詞彙頁的位置)。

<!-- translates d4f6b49906b107296c2e3b5dc90112af7a805bf1 -->
