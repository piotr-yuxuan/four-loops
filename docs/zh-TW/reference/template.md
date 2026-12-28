# 範本

`four-loops init rust`、`four-loops init python` 和 `four-loops init clojure` 為目前資料夾備齊 four-loops 所需的一切，這個資料夾從此便是專案的根。專案可以是新的，也可以已有多年的程式碼。

`init` 什麼也不替換：缺少的檔案，便建立；有四個檔案，它知道怎樣補全，便補全；其餘檔案一律保持原樣。`init` 可以再次執行：第二次執行，什麼也不改；four-loops 更新之後再執行，則補上所缺的（[更新專案](../how-to/update-what-init-gave.md)）。所寫的文字是 four-loops 自己的，適用 EUPL v1.2。

## 新專案，或已有程式碼的專案

專案裡若沒有 `four-loops.toml`，git 在其中既看不見 Rust、Python 或 Clojure 的原始檔，也看不見 `Cargo.toml`、`pyproject.toml`、`setup.py`、`deps.edn`、`bb.edn` 或 `shadow-cljs.edn` 這些清單檔案，便是新專案。資料夾裡只有 README、授權條款或 `.git` 的，也算新專案。

- 新專案得到一整套能建置、測試也通過的檔案，內有一個範例概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Order*（訂單）。專案若在 cargo 的工作區之下，則要[工作區把它列入](#印出什麼)之後才能建置。
- 已有程式碼的專案，不給範例，也不給建置範例的檔案：詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>上若有 *Order*，會誤導那裡的每一個代理人。專案自己的概念，改由技能 `concept-design` 來找。

## 檔案

路徑從專案的根算起。`<concepts>` 是[設定](settings.md)中同名的那個資料夾。

| 檔案 | 給誰 | 若已存在 |
|---|---|---|
| `four-loops.toml` | 每個專案 | 保留，並讀取：以下各項使用其中的 `concepts` |
| `.claude/settings.json` | 每個專案 | [補全](#claudesettingsjson) |
| `.claude/skills/concept-design/`、`.claude/skills/cold-reader/`、`.claude/skills/open-questions/`、`.claude/skills/reader-of-meaning/` | 每個專案 | 其中每個檔案都保留 |
| `.claude/agents/careful-reader.md`、`.claude/agents/cold-reader.md`、`.claude/agents/question-reader.md` | 每個專案 | 每個都保留 |
| `AGENTS.md` | 每個專案，內有[詞彙頁](page.md)；新建的，詞彙頁上方還有幾行 | 補全：詞彙頁寫在原處，原先沒有的，寫在末尾；在新專案裡，詞彙頁之前還有幾行，指明 *Order* 是範例，並說明每次提交之前要執行什麼 |
| `CLAUDE.md` | 每個專案：`@AGENTS.md` 這一行；設定若為詞彙頁指定了[另一個檔案](page.md#在另一個檔案裡)，則不給，`AGENTS.md` 也由那個檔案代替 | 補全：還沒有那一行的，加在末尾 |
| `<concepts>/<concept>/CLAUDE.md`，以及 Python 專案的 `.four-loops/walls/` | 與 [`four-loops page`](commands.md#page) 所寫的一樣 | 與 `four-loops page` 的做法一樣 |
| `docs/index.md`，以及 `docs/tutorials/`、`docs/how-to/`、`docs/reference/` 和 `docs/explanation/` 中各一個 `index.md` | 沒有 `docs/` 資料夾的專案 | 整個資料夾保留 |
| `<concepts>/order/CONCEPT.md`、`<concepts>/order/CONCEPT.als` | 新專案 | 保留 |
| `Makefile`、`.gitignore` | 新專案 | 保留 |
| `Cargo.toml`、`src/lib.rs`、`src/order/mod.rs`、`src/syncs/mod.rs`、`src/shared/mod.rs`、`tests/order.rs` | 新的 Rust 專案 | 保留 |
| `pyproject.toml`、`src/<package>/__init__.py`，其下 `order/`、`syncs/` 和 `shared/` 的 `__init__.py`，`tests/test_order.py` | 新的 Python 專案 | 保留 |
| `deps.edn`、`src/<package>/order/core.clj`、`test/<package>/order_test.clj`、`test/<package>/tests.clj` | 新的 Clojure 專案 | 保留 |

日後的 four-loops 即使帶來別的技能，已有的也都保留：要換成新文字，請先刪去那個技能，再執行一次 `init`。

在 Clojure 中，`make test` 執行 `clojure -M:test`：`test/` 之下，凡名字以 `_test` 結尾的 `.clj` 或 `.cljc` 檔案，`tests.clj` 逐一載入，再執行其中找到的全部測試。所用的是您機器上的 `clojure`，`deps.edn` 不寫 Clojure 的版本。`init` 什麼也不下載；您的機器若還沒有 Clojure 本身，`clojure` 命令會在首次執行時下載。

### 名字

新專案的名字取自資料夾的名字，改為小寫；ASCII 字母和數字以外的字元，無論連著幾個，都換成一個 `-`，在套件的名字裡則換成一個 `_`。如此得到的名字若以數字開頭，前面便加上 `project`：`2026 Groceries` 得到 `project-2026-groceries` 和 `project_2026_groceries`。名字裡若沒有這樣的字母或數字，便叫 `project`。

在 Clojure 中，資料夾的名字用 `_`，命名空間的名字用 `-`：`src/project_2026_groceries/order/core.clj` 裡是 `project-2026-groceries.order.core`。

名字若是語言留給自己用的，前面也加上 `project`；不然，新專案便無法建置，或者會遮住語言的某一部分，使自己的程式碼看不見：

- Rust 留用的，是各個關鍵字，以及 `alloc`、`core`、`proc_macro`、`std` 和 `test`：資料夾 `test` 得到 `project-test`；
- Python 留用的，是各個關鍵字，以及 Python 3.14 標準函式庫的各個模組：資料夾 `calendar` 得到 `project-calendar`，套件則為 `project_calendar`；
- Clojure 留用的，是 `clojure`、`cljs` 和 `java`：資料夾 `java` 得到 `project-java`。

### four-loops.toml

| 專案 | `concepts` |
|---|---|
| Rust | `src`；已有程式碼的專案若沒有這個資料夾，`init` 會說明要設定哪三個路徑 |
| Python，新專案 | `src/<package>` |
| Python，`src/` 裡只有一個套件 | 那個套件，例如 `src/groceries` |
| Python，那裡沒有套件，或有好幾個 | `src`；`init` 會說明要設定哪三個路徑 |
| Clojure，新專案 | `src/<package>` |
| Clojure，`src/` 裡只有一個資料夾有程式碼 | 那個資料夾；其中若只有一個下層資料夾，且除了與下層同名的原始檔，別無原始檔，便改取下層，依此類推：`src/groceries`，或 `src/com/groceries` |
| Clojure，那裡沒有這樣的資料夾，或有好幾個 | `src`；`init` 會說明要設定哪三個路徑 |

`syncs` 和 `shared` 是 `concepts` 中同名的資料夾。

### .claude/settings.json

| 鍵 | 內容 |
|---|---|
| `permissions.allow` | 代理人無須詢問便可執行的命令，都不決定任何事：`four-loops check`、`page`、`ask`、`keep`，以及 `question ask`、`show` 和 `answer` |
| `permissions.deny` | 只有負責人才做的事：`Edit(**/<concepts>/*/CONCEPT.md)`、`Edit(**/<concepts>/*/CONCEPT.als)`、`Edit(**/.four-loops/**)`、`Bash(four-loops accept*)`、`Bash(four-loops decline*)`、`Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [掛鉤](hook.md)，即 `four-loops hook claude`，用於 `Edit`、`Write`、`Bash`、`StructuredOutput` 和 `SubagentHandback`；另有單獨一項，用於 `AskUserQuestion` |
| `hooks.PostToolUse` | 同一道命令，用於 `Edit` 和 `Write`；另有單獨一項，用於 `AskUserQuestion` |
| `hooks.SubagentStart` | 同一道命令，用於 `Explore` 和 `Plan` |
| `hooks.Stop`、`hooks.SubagentStop` | 同一道命令，不設匹配器 |

每條規則有何代價，或省去什麼：

- **允許的命令**，要等負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>向 Claude Code 表明信任該資料夾之後，才生效。
  - 若沒有 `question ask`，Claude Code 會向負責人顯示那道命令，其中就寫著推薦，而推薦本該等負責人回答之後才看到。
  - 若沒有 `keep`，代理人[在一輪結束時](advice.md#一輪結束時)給出的每個理由，都得由負責人核准。
- **拒絕規則以 `**/` 開頭**，所以專案之內的工作樹也管得到。
- **針對詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>及其論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的規則，只寫到 `concepts` 之下的一層資料夾**，並非不論深淺。更深處的詞條，只有[掛鉤](hook.md#與拒絕規則並行)守護。規則若不論深淺，便會拒絕 `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`，而代理人正是這樣著手寫提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>的：目標或許是資料夾，所以 Claude Code 還會核對 `src/order/CONCEPT.proposed.md/CONCEPT.md` 是否可以寫入。
- **專案裡若還有舊規則**，即檔案之前寫著 `/**/` 的，便一直保留，直到有人刪去。

已有的檔案，這樣補全：

- **原有的一切都保留**，各鍵次序不變，所缺的加在其後。
- **規則的文字已有**，這條規則就算已有。
- **掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>的某一項，滿足下列條件之一便算已有**：同一事件之下，執行 `four-loops hook claude` 的各項，匹配器合起來寫出了這一項的每個工具；或者其中有一項適用於一切工具，即不設匹配器，或匹配器為 `*` 或 `.*`。否則便添上一項，已有的一概不改。`AskUserQuestion` 單獨成一項，好讓在它之前就已設定的專案只添這一項，不致與已有各項重疊。
- **檔案重新寫出**時，縮排為兩個空格；什麼也不缺的檔案，根本不寫。

## 範例

*Order* 是一個完整的概念，供人閱讀和抄用，等負責人認可<sup>[📚](../lexicon.md#認可 "accept")</sup>了自己的一個概念，便該刪去。其中有一份詞條，四個論斷，概念的程式碼，以及程式碼的測試。論斷都通過，但負責人還沒有認可，所以第一次執行 `four-loops check`，見到的是：

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` 先執行專案的測試，即 `cargo test` 或 Python 的 `unittest`；若裝有 four-loops，再執行 `four-loops check`。若沒有裝，例如在 CI 裡，便說明一聲，照樣通過。`AGENTS.md` 吩咐代理人每次提交之前執行 `make check`；專案若原本就有 `Makefile`，其中可能沒有這個目標，`AGENTS.md` 便改為寫出測試和 `four-loops check`。

## 印出什麼

每個檔案一行，依路徑排序：

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

然後是以下各項，有話可說時才印出：

- git 忽略的檔案，各附上忽略它的那條規則：別的工作樹和複製（clone）下來的儲存庫裡都不會有；
- 把檔案加入暫存區的一行，供負責人提交：上述清單中的檔案，凡 git 還沒有照現狀保存的，都在其列，從前某次 `init` 所建立的也算；儲存庫裡若沒有別的東西等著加入，這些檔案 git 又一個也不忽略，這一行便是 `git add -A`，否則便是逐一寫出這些檔案的 `git add`，git 忽略的除外；還沒有儲存庫的，以 `git init &&` 開頭；
- 第一次執行時，若專案已有程式碼，或 `Makefile` 保持了原樣，則有一行，該加進專案自己的檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>裡：

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- 新的 Rust 專案若在 cargo 的工作區之下，工作區的 `members` 和 `exclude` 又都沒有涵蓋它，則有一條路徑，該加進那個 `members`：工作區之下的 crate，工作區若一無所知，cargo 就不建置。`init` 不改動自己資料夾之外的任何檔案；
- 已有程式碼的專案，第一次執行時，列出 `init` 所選的資料夾，因為專案自己的規則可能另有要求，[分層的專案](../how-to/in-a-project-cut-into-layers.md)便是如此：

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- 若看不出程式碼在哪個資料夾裡，則改為列出 `four-loops.toml` 中要設定的三個路徑，以這類專案可能有的資料夾為例：`src/groceries`；`src/` 裡若什麼也沒有，Rust 用 `crates/groceries/src`，Python 用 `groceries`；Clojure 則總是用 `src/groceries`；
- 第一次執行時，指出下一步：已在執行的工作階段還沒有掛鉤，所以要開始一個新的 Claude Code 工作階段；再就是技能 `concept-design`；
- 目前資料夾若不是 git 儲存庫的根，便說明該從哪裡開始：`Claude Code reads .claude/settings.json only in a session that starts in <folder>`（只有在該資料夾裡開始的工作階段，Claude Code 才讀取這份設定）。在別的工作階段裡，[什麼也不會拒絕](hook.md#與拒絕規則並行)。

## 不做什麼

`init` 先做完能做的一切，再把沒能做到的寫到標準錯誤，並以狀態 1 結束：

- **絕不經由連結寫入**，也不替換連結：連結所指的內容，別的專案可能也在用。檔案或資料夾本身若是連結，便保持原樣；若缺了什麼，便指出來。有兩種情形什麼也不缺：`CLAUDE.md` 指向 `AGENTS.md`；`AGENTS.md` 指向專案內的另一個檔案，詞彙頁便寫在那個檔案裡；
- `.claude/settings.json` 若不是 JSON，或其中該是陣列的不是陣列，則保持原樣；
- 新專案或者整個給出，或者完全不給。只給新專案的檔案，只要有一個無法建立，例如已有檔案名叫 `tests`，便建立不了 `tests/order.rs`，`init` 就把剛剛建立的檔案悉數刪去，也不補全任何檔案：若留下一半，下次執行便會把這個專案當作已有程式碼的；
- 有詞條無法解讀，或詞彙頁的標記<sup>[📚](../lexicon.md#標記 "marker")</sup>不成一對，或 `concepts` 所寫的不是資料夾時，不寫詞彙頁。

`four-loops.toml` 若存在而無法解讀，`init` 什麼也不寫，並[以狀態 2 結束](commands.md#結束狀態)。

<!-- translates 764972bad09754ab066b09be76e6148732026a78 -->
