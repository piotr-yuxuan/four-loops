# 掛鉤

掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>即命令 `four-loops hook claude`：代理人工作時，four-loops 便由它回答 Claude Code。每來一個事件，它從標準輸入讀取一個 JSON 物件，再[向標準輸出寫一個](#回答)，或什麼也不寫。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code 把這些事告知掛鉤：編輯或 shell 命令，若只歸負責人來做，便拒絕；編輯已完成，隨即說明新名字裡的詞在此處的含義；就某個提問打開對話方塊，掛鉤在其中給負責人看案例和兩種結局；負責人選定，回答便保存下來；子代理人 Explore 和 Plan 啟動，各得一份概念的詞彙頁；一輪結束，每個仍在的名字，各問代理人一次。" src="../diagrams/the-hook-light.svg">
</picture>

## 事件

| `hook_event_name` | 讀取的欄位 | 回答 |
|---|---|---|
| `PreToolUse` | `tool_name`、`tool_input`、`cwd` | 拒絕[編輯](#拒絕哪些編輯)、[shell 命令](#拒絕哪些-shell-命令)或[代理人藉以作答的呼叫](#一輪的結束)；[提問](#代理人發起的提問)；或靜默 |
| `PostToolUse` | `tool_name`、`tool_input.file_path`、`tool_response.originalFile`、`cwd` | 上下文（[見下文](#編輯之後告知什麼)），或靜默 |
| `AskUserQuestion` 的 `PostToolUse` | `tool_input.questions`、`tool_response.answers`、`session_id`、`cwd` | 通知或上下文（[見下文](#代理人發起的提問)），或靜默 |
| `SubagentStart` | `agent_type`、`cwd` | 詞彙頁，給 `Explore` 和 `Plan`（[見下文](#交給子代理人的詞彙頁)） |
| `Stop` | `session_id`、`cwd` | 請求，讓代理人繼續工作（[見下文](#一輪的結束)），或靜默 |
| `SubagentStop` | `session_id`、`agent_id`、`cwd` | 同上，給子代理人 |
| 其他任何事件，`SessionStart` 在內 | 無 | 靜默 |

所謂專案，編輯時指檔案所屬的專案；遇到 shell 命令、對話方塊或子代理人，則指 `cwd` 所屬的專案，未給出 `cwd` 時，以行程自己的資料夾為準（[專案在哪裡](settings.md#專案在哪裡)）。`PostToolUse` 還讀取 `session_id` 和 `agent_id`，供[紀事](journal.md)之用：凡告知過的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>逐則保存。資料夾若不屬於任何 four-loops 專案，回答一律是靜默。

| 所做的事 | 事件之外，掛鉤還讀取 |
|---|---|
| 拒絕編輯或 shell 命令 | 只有 `four-loops.toml` |
| 告知名字的含義 | 同上，另加所編輯的檔案；僅當編輯新增了名字時，再加詞條 |
| 把提問放進對話方塊，並保存回答 | 設定、詞條和提問 |
| 把詞彙頁交給子代理人 | 設定，以及載有詞彙頁的檔案 |
| 一輪結束時詢問 | [紀事](journal.md)，以及其中提到的檔案 |

掛鉤從不啟動 Java，也從不啟動 git。

## 拒絕哪些編輯

此處的檔案，指 `Edit` 或 `Write` 的 `tool_input.file_path`。`NotebookEdit` 只接受 notebook，下列檔案則沒有一個是 notebook，掛鉤因此對它不置一詞。

| 檔案 | 決定 |
|---|---|
| [設定](settings.md#哪些資料夾是概念的)中的資料夾 `concepts` 之下，任何一層子資料夾裡的 `CONCEPT.md` 或 `CONCEPT.als`；直接放在 `concepts` 裡的不算 | 拒絕：原因寫明應當另寫哪份提議，例如 `src/order/CONCEPT.proposed.md`，以及負責人用什麼命令認可它 |
| 資料夾 `.four-loops/` 裡的一切 | 拒絕：那裡只由 four-loops 寫入；原因會提到 `four-loops question`，提問由它提出，也由它撤回，以便重新提出 |
| 其餘一切：提議、別處的 `CONCEPT.md`、程式碼 | 不拒絕 |

拒絕與否，只看檔案的名字和位置，不問檔案是否存在。連結不予追蹤；但直接放在資料夾 `concepts` 裡、又用了這兩個名字之一的連結，可能通向某份詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，故予拒絕。

### 與拒絕規則並行

[`four-loops init`](template.md#claudesettingsjson) 寫下的設定，把同樣的檔案也列進了 Claude Code 自己的拒絕規則：

| | 拒絕規則 | 掛鉤 |
|---|---|---|
| 沒有安裝 `four-loops` 時 | 有效 | 不執行 |
| 放在 `concepts` 直接下一層資料夾裡的詞條或論斷，如 `src/basket/CONCEPT.md` | 守護 | 守護 |
| 放得更深的，如 `src/groceries/basket/CONCEPT.md` | 不守護 | 守護 |
| shell 命令 | Claude Code 看得出寫了檔案的那些：重新導向、`tee`、`rm`、`mv`、`cp`、`touch` 和 `sed` | [下文所列的](#拒絕哪些-shell-命令) |

遇到 `Edit` 和 `Write`，Claude Code 先照這些規則辦，然後才詢問掛鉤。所以在這樣的專案裡，代理人看到的不是上述原因，而是 Claude Code 自己的話：

```text
File is in a directory that is denied by your permission settings.
```

這時該怎麼辦，[詞彙頁](page.md)會告訴它：把整篇新文字寫進同一資料夾裡的 `CONCEPT.proposed.md` 或 `CONCEPT.proposed.als`，再請負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>執行 `four-loops accept <concept>`。掛鉤自己的原因，代理人只在兩種情形下看得到：拒絕的是 shell 命令，或專案的設定缺少這些規則。

專案的 `.claude/settings.json`，只有工作階段從它所在的那個資料夾啟動時，Claude Code 才會讀取。工作階段若從上層或下層資料夾啟動，規則和掛鉤便什麼也不拒絕，這樣的編輯要靠 `four-loops check` 發現。

## 編輯之後告知什麼

`Edit` 或 `Write` 可能給原始檔添上新名字。編輯一完成，回答便是[關於該名字的建議](advice.md#關於名字的提醒)：至多三則提醒，針對概念<sup>[📚](../lexicon.md#概念 "concept")</sup>所擁有或避開的詞；以及與新型別最相近的詞條。這是一段上下文，不決定任何事，代理人讀編輯結果時一併讀到。編輯若遭拒絕，不論拒絕的是掛鉤、Claude Code 還是負責人，Claude Code 都不傳送 `PostToolUse`，掛鉤也就什麼都不告知。

檔案裡如今有、此前沒有的名字，便算新增的。此前的文字，就是 `tool_response.originalFile`；它若是 `null` 或為空，即檔案此前空無一物，檔案自身的名字也算新增。檔案超過約 10 MB，Claude Code 給出的也是 `null`，其中的名字便全算新增。

遇下列情形，回答為靜默：沒有 `tool_response.originalFile`；檔案[不是專案的原始檔](advice.md#讀取哪些名字)；檔案是測試；檔案無法讀取；無話可說。

## 拒絕哪些 shell 命令

工具 `Bash` 的 `command`，掛鉤以 `&&`、`||`、`;`、`|`、`&`、圓括號和換行為界，拆成一道道簡單命令來讀。單引號、雙引號和反斜線都依其作用處理；註解和 heredoc 的內文略去。命令若要寫負責人的檔案，便予拒絕：

| 命令 | 以下若是負責人的檔案，則拒絕 |
|---|---|
| 任何命令，帶 `>`、`>>`、<code>>&#124;</code>、`&>`、`&>>` 或 `>&` | 重新導向所寫的檔案 |
| `tee`、`rm`、`mv`、`touch`、`truncate` | 任一參數 |
| `cp`、`install`、`ln` | 最後一個不是選項的參數 |
| `mv`、`cp`、`install`、`ln`，帶 `-t` 或 `--target-directory` | 任一參數，只看最後一段 |
| `sed` 和 `perl`，帶 `-i` 或 `--in-place` | 任一參數 |
| `git checkout`、`git restore`、`git mv`、`git rm` | 任一參數，或 `-C`、`--work-tree` 所指的資料夾；`git restore --staged` 若不帶 `--worktree`，並不改動檔案，故除外 |

怎樣的詞，指的是負責人的檔案：

- **完整的路徑，即以 `/` 開頭的**，同[所編輯的檔案](#拒絕哪些編輯)一樣，依它在自己專案裡的位置判斷；路徑中若有 `*` `?` `[` `{` `$` 之一，則不照此判斷，因為這些要由 shell 替換。直接放在資料夾 `concepts` 裡的 `CONCEPT.md` 或 `CONCEPT.als` 也算，只有編輯工具可以寫：一道 `mv`，就能把它從那裡帶進某個概念的資料夾。
- **其餘的詞**，該從哪個資料夾算起，掛鉤並不知道，如 `cd src/order && echo x > CONCEPT.md`。所以不問位置：最後一段是 `CONCEPT.md` 或 `CONCEPT.als`，或者其中某一段是 `.four-loops`，便是負責人的檔案。

原因會說明應當改做什麼。若是詞條或其論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，便寫明該在旁邊另寫的提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，以及由負責人執行的 `four-loops accept`。若是 `.four-loops/` 裡的東西，便如上文所說，提到 `four-loops question`，並說明怎樣取得專案的副本來做嘗試：先提交，再 `git clone`，該資料夾中由 git 保存的一切，都會一併帶來。

`four-loops accept`、`four-loops decline` 和 `four-loops journal mark` 也遭拒絕：這些只歸負責人。只讀不寫的命令，回答一律是靜默。

命令裡的詞只是證據，不是防線。下列各項，掛鉤看不到：

- 套在命令裡的命令，例如 `bash -c` 的參數，或反引號之間的內容；
- 含有詞條的資料夾，如 `rm -r src/order`；
- 複製進這種資料夾的檔案，如 `cp draft/CONCEPT.md src/order`，或以完整路徑移進去的檔案，如 `mv /tmp/CONCEPT.md src/order`；
- 腳本。

掛鉤漏掉的，`four-loops check` 會發現：詞條不論怎樣改動，都要等候負責人。

## 代理人發起的提問

`AskUserQuestion` 是 Claude 的選擇對話方塊。呼叫它時，某一問的文字若可能是[提問的 id](questions.md#提問的內容)，例如 `order-paid-once`，指的便是 four-loops 的提問<sup>[📚](../lexicon.md#提問 "question")</sup>。對話方塊開啟之前（`PreToolUse`），掛鉤把這次呼叫改成只含那一個提問，[用的是提問檔案裡的話](questions.md#在-claude-的對話方塊裡)：代理人送來的其餘內容，一概不留。掛鉤也可能拒絕這次呼叫，原因會說明是下列哪一種：

- 同時還有別的提問：每個提問須各用一個對話方塊；
- 專案裡沒有叫這個名字的提問，原因會寫明是哪個專案資料夾；等候負責人的提問，由 `four-loops question show` 列出；
- 該提問的檔案無法解讀，或專案無法解讀。

後兩種還會各自說明：單寫一個詞，指的便是 four-loops 的提問；代理人自己的提問，要寫成句子。

負責人答覆後（`PostToolUse`），[回答便保存下來](questions.md#在-claude-的對話方塊裡)。負責人若婉拒對話方塊，Claude Code 不傳送 `PostToolUse`。

呼叫中若沒有哪段文字可能是 id，那便是代理人自己的呼叫，前前後後，掛鉤都不置一詞。

## 交給子代理人的詞彙頁

Claude Code 啟動 `Explore` 和 `Plan` 時，不帶專案的指令。給這兩者的回答，取自專案根目錄的 `AGENTS.md`，或[設定所指定的檔案](page.md#在另一個檔案裡)：從以 `<!-- four-loops:page` 開頭的那一行，到 `<!-- /four-loops:page -->` 那一行，其間的文字原樣照錄。上下文超過 10,000 個字元，Claude Code 便會截斷；所以詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>若長於 9,900 個字元，回答便改為說明該到哪個檔案裡去讀。檔案不存在，或兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>不全，回答為靜默。

## 一輪的結束

代理人結束一輪（`Stop`），或子代理人結束自己的一輪（`SubagentStop`）時，凡是給過它而仍然有效的提醒，掛鉤都要[詢問](advice.md#一輪結束時)，只此一次：改正名字，或說明名字為何保留。Claude Code 隨即讓代理人帶著這個請求繼續工作。子代理人只有最後一則訊息會送到啟動它的一方，所以給它的請求以 `Then give your whole report again, in the form that you were asked for.`（然後請依所要求的形式，把完整的報告重新交一遍）結尾。

**以一次呼叫交出回答的代理人**，等它結束時再留它，回答早已交出；所以掛鉤在這次呼叫之前便詢問（`PreToolUse`，帶有其 `session_id` 和 `agent_id`）。這次呼叫遭到拒絕，原因便是同樣的請求；下一次呼叫則予放行。這樣的工具有兩個：

- `StructuredOutput`，用於須依規定形式作答的代理人，例如工作流程中帶有 schema 的代理人，或以 `claude -p --json-schema` 執行的工作階段；
- `SubagentHandback`，子代理人在自動模式下藉它交回報告。

掛鉤不讀取 `stop_hook_active`：不論哪個掛鉤讓代理人繼續工作，它都為真，從中看不出本掛鉤做過什麼。問過什麼，要看紀事：紀事無法寫入，或專案沒有紀事，回答便是靜默，這一輪隨即結束。

## 回答

不論哪種回答，結束狀態都是 0。

| 回答 | 標準輸出 |
|---|---|
| 拒絕 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| 上下文 | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`，不決定任何事：權限仍以 Claude Code 自己的為準 |
| 提問 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| 通知 | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| 請求 | `{"decision":"block","reason":"four-loops: <text>"}` |
| 靜默 | 什麼也沒有 |

- **`four-loops.toml` 無法解讀時**，編輯和 shell 命令一概放行，好讓人把它改正；每次都附一行上下文，指明哪裡不對。這時，一輪結束，回答是靜默。
- **輸入不是 JSON，或命令不認得所給的參數**，則以狀態 1 結束，原因寫到標準錯誤，標準輸出為空：Claude Code 照常繼續。
- **掛鉤從不以狀態 2 結束**：Claude Code 會把它當作拒絕。

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
