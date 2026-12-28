# 掛鉤

掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>是命令 `four-loops hook claude`，four-loops 借它在代理人工作時回答 Claude Code。對每個事件，它從標準輸入讀取一個 JSON 物件，並[在標準輸出上給出一個](#回答)，或什麼也不給。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code 把這些事告知掛鉤：一次編輯或一道 shell 命令，若只歸負責人來做，則拒絕；編輯已完成，掛鉤便說明新名字裡的詞在此處的含義；關於一個提問的對話方塊，掛鉤在其中向負責人展示案例及其兩種結局；負責人所選，回答便儲存下來；子代理人 Explore 與 Plan 啟動，得到概念的詞彙頁；一輪結束，就每個仍在的名字詢問代理人一次。" src="../diagrams/the-hook-light.svg">
</picture>

## 事件

| `hook_event_name` | 讀取的欄位 | 回答 |
|---|---|---|
| `PreToolUse` | `tool_name`、`tool_input`、`cwd` | 拒絕，所拒的是[一次編輯](#編輯工具遭到的拒絕)、[一條 shell 命令](#shell-命令遭到的拒絕)或[代理人藉以作答的呼叫](#一輪的結束)；[一個提問](#代理人提出的提問)；或靜默 |
| `PostToolUse` | `tool_name`、`tool_input.file_path`、`tool_response.originalFile`、`cwd` | 上下文（[見下文](#編輯工具得知的內容)），或靜默 |
| `AskUserQuestion` 的 `PostToolUse` | `tool_input.questions`、`tool_response.answers`、`session_id`、`cwd` | 通知或上下文（[見下文](#代理人提出的提問)），或靜默 |
| `SubagentStart` | `agent_type`、`cwd` | 詞彙頁，給 `Explore` 和 `Plan`（[見下文](#給予子代理人的詞彙頁)） |
| `Stop` | `session_id`、`cwd` | 請求，它讓代理人繼續工作（[見下文](#一輪的結束)），或靜默 |
| `SubagentStop` | `session_id`、`agent_id`、`cwd` | 同上，給子代理人 |
| 其他任何事件，`SessionStart` 在內 | 無 | 靜默 |

專案，是所編輯的檔案所屬的專案；若是 shell 命令、對話方塊或子代理人，則為 `cwd` 所屬的專案，未給出時取行程自己的資料夾（[專案在哪裡](settings.md#專案在哪裡)）。`PostToolUse` 還讀取 `session_id` 和 `agent_id`，供[紀事](journal.md)之用：紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>儲存所告知的每則提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>。在不屬於任何 four-loops 專案的資料夾裡，一切回答都是靜默。

| 為了 | 除事件之外，掛鉤還讀取 |
|---|---|
| 拒絕一次編輯或一條 shell 命令 | 只有 `four-loops.toml` |
| 告知一個名字的含義 | 除此之外，還有所編輯的檔案，以及詞條，後者僅在編輯新增了名字時讀取 |
| 把一個提問放進對話方塊，並儲存其回答 | 設定、詞條和提問 |
| 把詞彙頁給予子代理人 | 設定，以及含有詞彙頁的檔案 |
| 在一輪結束時詢問 | [紀事](journal.md)，以及紀事所指名的檔案 |

它從不啟動 Java 或 git。

## 編輯工具遭到的拒絕

所論的檔案，是 `Edit` 或 `Write` 的 `tool_input.file_path`。`NotebookEdit` 只接受 notebook，而 notebook 絕不會是下列檔案之一，掛鉤對它不置一詞。

| 檔案 | 決定 |
|---|---|
| `CONCEPT.md` 或 `CONCEPT.als`，位於[設定](settings.md#哪些資料夾是概念的)的資料夾 `concepts` 之下的任何資料夾裡，但不包括直接位於該資料夾裡的 | 拒絕：原因指名應當代之而寫的提議，例如 `src/order/CONCEPT.proposed.md`，以及負責人用來認可它的命令 |
| 資料夾 `.four-loops/` 裡的任何東西 | 拒絕：只有 four-loops 在那裡寫入；原因指名 `four-loops question`，它提出提問，也撤回提問以便重新提出 |
| 其他任何東西：提議、別處的 `CONCEPT.md`、程式碼 | 不拒絕 |

起決定作用的是檔案的名字和位置，不論檔案是否存在。連結不予追蹤；但連結若以這兩個名字之一直接位於資料夾 `concepts` 裡，則拒絕，因為它可能通向某份詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>。

### 與拒絕規則並行

[`four-loops init`](template.md#claudesettingsjson) 所寫的設定，在 Claude Code 自己的拒絕規則裡指名了同樣的檔案：

| | 拒絕規則 | 掛鉤 |
|---|---|---|
| 未安裝 `four-loops` 之處 | 有效 | 不執行 |
| 詞條或論斷，位於 `concepts` 的直接下一層資料夾裡，如 `src/basket/CONCEPT.md` | 守護 | 守護 |
| 位置更深的，如 `src/groceries/basket/CONCEPT.md` | 不守護 | 守護 |
| shell 命令 | Claude Code 看得出其中寫入了檔案的：重新導向、`tee`、`rm`、`mv`、`cp`、`touch` 和 `sed` | [下文所列的](#shell-命令遭到的拒絕) |

對 `Edit` 和 `Write`，Claude Code 在詢問任何掛鉤之前，便先套用這樣的規則。因此在這樣的專案裡，代理人看到的是 Claude Code 自己的話，而不是上述的原因：

```text
File is in a directory that is denied by your permission settings.
```

[詞彙頁](page.md)告訴它這時該怎麼做：把完整的新文字寫入同一資料夾裡的 `CONCEPT.proposed.md` 或 `CONCEPT.proposed.als`，並請負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>執行 `four-loops accept <concept>`。掛鉤自己的原因，在 shell 命令中，以及在設定缺少這些規則的專案裡，才會到達代理人。

專案的 `.claude/settings.json`，Claude Code 只在從含有它的那個資料夾啟動的工作階段裡讀取。工作階段若從該資料夾之上或之下啟動，規則和掛鉤都不拒絕任何東西，這次編輯要由 `four-loops check` 來發現。

## 編輯工具得知的內容

`Edit` 或 `Write` 可能給原始檔新增一個名字。編輯完成後，回答便是[關於該名字的建議](advice.md#關於名字的提醒)：最多三則提醒，針對概念<sup>[📚](../lexicon.md#概念 "concept")</sup>所擁有或避開的詞，以及與新型別最相近的詞條。它是一段上下文，不決定任何事，代理人在編輯的結果旁邊讀到它。編輯若遭到拒絕，不論拒絕的是掛鉤、Claude Code 還是負責人，便什麼也不告知：這時 Claude Code 不傳送 `PostToolUse`。

所新增的名字，是檔案如今含有、此前不含有的名字。此前的文字是 `tool_response.originalFile`。它若為 `null` 或為空，便是檔案此前空無一物，檔案自身的名字也算新增。對於超過約 10 MB 的檔案，Claude Code 也給出 `null`，於是其中的名字全都算作新增。

下列情形，回答為靜默：沒有 `tool_response.originalFile`；檔案[不是專案的原始檔](advice.md#讀取哪些名字)；檔案是測試；檔案無法讀取；以及沒有什麼可說。

## shell 命令遭到的拒絕

掛鉤把工具 `Bash` 的 `command` 讀作一條條簡單命令，以 `&&`、`||`、`;`、`|`、`&`、圓括號和換行分隔。單引號、雙引號和反斜線都依其作用處理；註解和 heredoc 的主體略去。命令若寫入負責人的某個檔案，便拒絕：

| 命令 | 負責人的某個檔案若是下列之物，則拒絕 |
|---|---|
| 任何命令，帶 `>`、`>>`、<code>>&#124;</code>、`&>`、`&>>` 或 `>&` | 重新導向所寫入的 |
| `tee`、`rm`、`mv`、`touch`、`truncate` | 某個參數 |
| `cp`、`install`、`ln` | 最後一個不是選項的參數 |
| `mv`、`cp`、`install`、`ln`，帶 `-t` 或 `--target-directory` | 某個參數，只看其最後一段 |
| `sed` 和 `perl`，帶 `-i` 或 `--in-place` | 某個參數 |
| `git checkout`、`git restore`、`git mv`、`git rm` | 某個參數，或 `-C` 或 `--work-tree` 所指名的資料夾；但不帶 `--worktree` 的 `git restore --staged` 除外，它讓檔案保持原樣 |

哪些詞指名了負責人的檔案：

- **完整的路徑，即從 `/` 起的**，與[所編輯的檔案](#編輯工具遭到的拒絕)一樣，以它在自己專案中的位置而論，除非它含有 `*` `?` `[` `{` `$` 之一，這些由 shell 替換。直接位於資料夾 `concepts` 裡的 `CONCEPT.md` 或 `CONCEPT.als` 也是如此，這樣的檔案只有編輯工具可以寫：從那裡，`mv` 會把它帶進某個概念的資料夾。
- **其他任何詞**，所指名的檔案從哪個資料夾算起，掛鉤並不知道，如 `cd src/order && echo x > CONCEPT.md`。因此其位置不計：只要它的最後一段是 `CONCEPT.md` 或 `CONCEPT.als`，或它的某一段是 `.four-loops`，它便是負責人的檔案。

原因會說明應當改做什麼。對於詞條或其論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，它指名應寫在旁邊的提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，以及由負責人執行的 `four-loops accept`。對於 `.four-loops/` 裡的東西，它如上文那樣指名 `four-loops question`，並說明如何取得專案的一份副本，以便在其中嘗試：先提交，再 `git clone`，它會帶來 git 所儲存的該資料夾的全部內容。

`four-loops accept`、`four-loops decline` 和 `four-loops journal mark` 也遭到拒絕：它們只歸負責人。凡是只作讀取的命令，回答都是靜默。

一道命令裡的詞是證據，不是防線。掛鉤看不到：

- 命令之中的另一道命令，例如 `bash -c` 的參數，或反引號之間的內容；
- 含有詞條的資料夾，如 `rm -r src/order`；
- 複製到這種資料夾裡的檔案，如 `cp draft/CONCEPT.md src/order`，或以完整的路徑移到那裡的檔案，如 `mv /tmp/CONCEPT.md src/order`；
- 腳本。

它所漏掉的，`four-loops check` 會發現：詞條不論以什麼方式改動，都等候負責人。

## 代理人提出的提問

`AskUserQuestion` 是 Claude 的選擇對話方塊。在對它的一次呼叫裡，某一問的文字若可能是[提問的 id](questions.md#提問的內容)，例如 `order-paid-once`，便是指名 four-loops 的一個提問<sup>[📚](../lexicon.md#提問 "question")</sup>。對話方塊開啟之前（`PreToolUse`），該呼叫變為只含那一個提問，[用其檔案裡的話](questions.md#在-claude-的對話方塊裡)：代理人所傳送的其他內容一概不留。或者拒絕該呼叫，原因會說明是下列哪一種：

- 旁邊還有別的提問：每一個都放進各自的對話方塊；
- 專案裡沒有叫這個名字的提問，原因會指名該專案的資料夾；`four-loops question show` 列出等候負責人的那些；
- 該提問的檔案無法解讀，或專案無法解讀。

後兩種還會各自說明，單獨一個詞便是指名 four-loops 的提問，好讓代理人把自己的提問寫成句子。

負責人答覆之後（`PostToolUse`），[其回答便儲存下來](questions.md#在-claude-的對話方塊裡)。負責人若婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>這個對話方塊，Claude Code 不傳送 `PostToolUse`。

呼叫中若沒有任何文字可能是 id，那便是代理人自己的呼叫，掛鉤在其前後都不置一詞。

## 給予子代理人的詞彙頁

Claude Code 啟動 `Explore` 和 `Plan` 時，不帶專案的指令。對這兩者，回答是一段文字，原樣取自專案根目錄的 `AGENTS.md`，或取自[設定所指名的檔案](page.md#在另一個檔案裡)，介於以 `<!-- four-loops:page` 開頭的行與 `<!-- /four-loops:page -->` 這一行之間。上下文若超過 10,000 個字元，Claude Code 會將其截斷：詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>若長於 9,900 個字元，回答便說明到哪個檔案裡去讀。沒有該檔案，或兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>不全，回答為靜默。

## 一輪的結束

代理人結束一輪（`Stop`），或子代理人結束自己的一輪（`SubagentStop`）時，凡是給過它而仍然有效的提醒，都會[詢問](advice.md#一輪結束時)，只此一次：改正名字，或說明名字為何保留。Claude Code 隨即讓代理人帶著這個請求繼續工作。對子代理人，請求以 `Then give your whole report again, in the form that you were asked for.`（然後請按所要求的形式，重新給出您的完整報告）結尾，因為只有它的最後一則訊息會到達啟動它的一方。

**以一次呼叫給出回答的代理人**，在該呼叫之前便受到詢問（`PreToolUse`，帶有其 `session_id` 和 `agent_id`），因為等到它結束時再去留它，回答早已給出。該呼叫遭到拒絕，原因就是同樣的請求，而下一次呼叫則予放行。這樣的呼叫有兩個工具：

- `StructuredOutput`，用於須按某種形式作答的代理人，例如工作流程中帶有 schema 的代理人，或在 `claude -p --json-schema` 之下的工作階段；
- `SubagentHandback`，子代理人在自動模式下借它交回報告。

`stop_hook_active` 不予讀取：只要有任何一個掛鉤讓代理人繼續工作，它便為真，而這說明不了本掛鉤做過什麼。問過什麼，由紀事說明：紀事無法寫入，或專案沒有紀事時，回答為靜默，這一輪隨即結束。

## 回答

每個回答都以狀態 0 結束。

| 回答 | 標準輸出 |
|---|---|
| 拒絕 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| 上下文 | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`，它不決定任何事：適用的是 Claude Code 自己的權限 |
| 提問 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| 通知 | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| 請求 | `{"decision":"block","reason":"four-loops: <text>"}` |
| 靜默 | 什麼也沒有 |

- **`four-loops.toml` 無法解讀時**，不拒絕任何編輯，也不拒絕任何 shell 命令，以便修復它：每一次都放行，並附一行上下文，指明哪裡不對。這時一輪以靜默結束。
- **輸入不是 JSON，或參數為命令所不識**，則以狀態 1 結束，原因寫入標準錯誤，標準輸出上什麼也沒有：Claude Code 繼續工作。
- **掛鉤從不以狀態 2 結束**，因為 Claude Code 把它當作拒絕。

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
