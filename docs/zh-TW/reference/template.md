# 範本

`four-loops init rust`、`four-loops init python` 和 `four-loops init clojure` 把 four-loops 所需的一切給予目前資料夾，它從此成為專案的根。專案可以是新的，也可以已有多年的程式碼。

`init` 不替換任何東西。缺少的檔案，它便建立；有四個檔案，它知道怎樣補全，便補全；其他檔案一律保持原樣。它可以再次執行：第二次執行，什麼也不改變；four-loops 更新之後再執行，則給出所缺的（[更新專案](../how-to/update-what-init-gave.md)）。它寫出的文字是 four-loops 自己的，適用 EUPL v1.2。

## 新專案，或既有程式碼的專案

一個專案若沒有 `four-loops.toml`，git 在其中也看不見任何 Rust、Python 或 Clojure 原始檔，看不見 `Cargo.toml`、`pyproject.toml`、`setup.py`、`deps.edn`、`bb.edn` 和 `shadow-cljs.edn` 這些清單檔案中的任何一個，便是新專案。只含有 README、授權條款或 `.git` 的資料夾，是新的。

- 新專案得到的，是一個能建置、測試也通過的專案，內有一個範例概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Order*（訂單）。它若在 cargo 的工作區之下，要等[工作區列入它](#它印出什麼)之後才能建置。
- 既有程式碼的專案，既得不到範例，也得不到建置範例的檔案：它的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>上若有 *Order*，會誤導那裡的每一個代理人。改由技能 `concept-design` 找出它自己的概念。

## 檔案

路徑從專案的根算起。`<concepts>` 是[設定](settings.md)中同名的那個資料夾。

| 檔案 | 給予 | 若已存在 |
|---|---|---|
| `four-loops.toml` | 每個專案 | 保留，並讀取：以下各項使用其中的 `concepts` |
| `.claude/settings.json` | 每個專案 | [補全](#claudesettingsjson) |
| `.claude/skills/concept-design/`、`.claude/skills/cold-reader/`、`.claude/skills/open-questions/`、`.claude/skills/reader-of-meaning/` | 每個專案 | 其中每個檔案都保留 |
| `.claude/agents/careful-reader.md`、`.claude/agents/cold-reader.md`、`.claude/agents/question-reader.md` | 每個專案 | 每個都保留 |
| `AGENTS.md` | 每個專案，內有[詞彙頁](page.md)；新建的，詞彙頁上方還有幾行 | 補全：詞彙頁寫在原處，原先沒有的，寫在末尾；在新專案裡，詞彙頁之前還有幾行，指明 *Order* 是範例，並說明每次提交之前要執行什麼 |
| `CLAUDE.md` | 每個專案：`@AGENTS.md` 這一行；設定若為詞彙頁指定了[另一個檔案](page.md#在另一個檔案裡)，則不給，而給出那個檔案，以代替 `AGENTS.md` | 補全：在末尾加上那一行，除非已有 |
| `<concepts>/<concept>/CLAUDE.md`，以及 Python 專案的 `.four-loops/walls/` | 與 [`four-loops page`](commands.md#page) 所寫的一樣 | 與 `four-loops page` 的做法一樣 |
| `docs/index.md`，以及 `docs/tutorials/`、`docs/how-to/`、`docs/reference/` 和 `docs/explanation/` 中各一個 `index.md` | 沒有 `docs/` 資料夾的專案 | 整個資料夾保留 |
| `<concepts>/order/CONCEPT.md`、`<concepts>/order/CONCEPT.als` | 新專案 | 保留 |
| `Makefile`、`.gitignore` | 新專案 | 保留 |
| `Cargo.toml`、`src/lib.rs`、`src/order/mod.rs`、`src/syncs/mod.rs`、`src/shared/mod.rs`、`tests/order.rs` | 新的 Rust 專案 | 保留 |
| `pyproject.toml`、`src/<package>/__init__.py`，其下 `order/`、`syncs/` 和 `shared/` 的 `__init__.py`，`tests/test_order.py` | 新的 Python 專案 | 保留 |
| `deps.edn`、`src/<package>/order/core.clj`、`test/<package>/order_test.clj`、`test/<package>/tests.clj` | 新的 Clojure 專案 | 保留 |

即使後來的 four-loops 帶來不同的技能，已有的技能也保留：要得到某個技能的新文字，請先刪去它，再執行一次 `init`。

在 Clojure 中，`make test` 執行 `clojure -M:test`：`test/` 之下，凡名字以 `_test` 結尾的 `.clj` 或 `.cljc` 檔案，`tests.clj` 逐一載入，再執行其中找到的全部測試。所用的是您機器上的 `clojure`，`deps.edn` 不寫 Clojure 的版本。`init` 什麼也不下載；您的機器若還沒有 Clojure 本身，`clojure` 命令會在首次執行時下載。

### 名字

新專案的名字，就是其資料夾的名字，改為小寫，其中每一串 ASCII 字母和數字以外的字元，變成一個 `-`，在套件的名字裡則變成一個 `_`。名字若會以數字開頭，前面加上 `project`：`2026 Groceries` 得到 `project-2026-groceries` 和 `project_2026_groceries`。不含任何這類字母或數字的名字，變成 `project`。

在 Clojure 中，資料夾的名字用 `_`，命名空間的名字用 `-`：`src/project_2026_groceries/order/core.clj` 裡是 `project-2026-groceries.order.core`。

語言留給自己用的名字，前面也加上 `project`，否則新專案便無法建置，或會遮住語言的一部分，使專案自己的程式碼看不見它：

- 在 Rust 中，是關鍵字，或 `alloc`、`core`、`proc_macro`、`std` 和 `test` 之一：資料夾 `test` 得到 `project-test`；
- 在 Python 中，是關鍵字，或 Python 3.14 標準函式庫的模組：資料夾 `calendar` 得到 `project-calendar`，套件則為 `project_calendar`；
- 在 Clojure 中，是 `clojure`、`cljs` 和 `java` 之一：資料夾 `java` 得到 `project-java`。

### four-loops.toml

| 專案 | `concepts` |
|---|---|
| Rust | `src`；既有程式碼的專案若沒有這個資料夾，`init` 會說明要設定哪三個路徑 |
| Python，新專案 | `src/<package>` |
| Python，`src/` 裡有一個套件 | 那個套件，例如 `src/groceries` |
| Python，那裡沒有套件，或有好幾個 | `src`，`init` 並說明要設定哪三個路徑 |
| Clojure，新專案 | `src/<package>` |
| Clojure，`src/` 裡只有一個資料夾有程式碼 | 那個資料夾；它若只含一個資料夾，此外除與該資料夾同名的原始檔外別無原始檔，便取裡面那個，依此類推：`src/groceries`，或 `src/com/groceries` |
| Clojure，那裡沒有這樣的資料夾，或有好幾個 | `src`，`init` 並說明要設定哪三個路徑 |

`syncs` 和 `shared` 是 `concepts` 中同名的資料夾。

### .claude/settings.json

| 鍵 | 內容 |
|---|---|
| `permissions.allow` | 代理人無須詢問便可執行、且不決定任何事的命令：`four-loops check`、`page`、`ask`、`keep`，以及 `question ask`、`show` 和 `answer` |
| `permissions.deny` | 只有負責人才做的事：`Edit(**/<concepts>/*/CONCEPT.md)`、`Edit(**/<concepts>/*/CONCEPT.als)`、`Edit(**/.four-loops/**)`、`Bash(four-loops accept*)`、`Bash(four-loops decline*)`、`Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [掛鉤](hook.md)，即 `four-loops hook claude`，用於 `Edit`、`Write`、`Bash`、`StructuredOutput` 和 `SubagentHandback`；另有單獨一項，用於 `AskUserQuestion` |
| `hooks.PostToolUse` | 同一道命令，用於 `Edit` 和 `Write`；另有單獨一項，用於 `AskUserQuestion` |
| `hooks.SubagentStart` | 同一道命令，用於 `Explore` 和 `Plan` |
| `hooks.Stop`、`hooks.SubagentStop` | 同一道命令，沒有匹配器 |

每條規則的代價，或它省去的麻煩：

- **允許的命令**，要等負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>向 Claude Code 表明信任該資料夾之後，才生效。
  - 若沒有 `question ask`，Claude Code 會向負責人顯示那道命令，其中就有推薦，而推薦本該在回答之後才看到。
  - 若沒有 `keep`，代理人[在一輪結束時](advice.md#一輪結束時)給出的每個理由，都得由負責人批准。
- **拒絕規則以 `**/` 開頭**，因此也涵蓋位於專案之內的工作樹。
- **針對詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>及其論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的規則，寫的是 `concepts` 之下的一層資料夾**，而不是任意深度。位於更深處的詞條，只有[掛鉤](hook.md#與拒絕規則並行)守護。規則若適用於任意深度，便會拒絕 `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`，而代理人正是這樣著手寫提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>的：Claude Code 還會核對 `src/order/CONCEPT.proposed.md/CONCEPT.md` 是否可以寫入，以防目標是一個資料夾。
- **仍有舊規則的專案**，即在檔案之前寫著 `/**/` 的，會一直保留舊規則，直到有人刪去。

已有的檔案，這樣補全：

- **原有的一切都保留**，各鍵次序不變，所缺的加在其後。
- **規則的文字已有**，這條規則就算已有。
- **掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>的一項算是已有**，條件是：在其事件之下，執行 `four-loops hook claude` 的各項，匹配器合起來寫出了這一項的每個工具；或者其中有一項適用於一切工具，即沒有匹配器，或匹配器為 `*` 或 `.*`。否則便新增一項，已有的都不改動。`AskUserQuestion` 單獨成一項，好讓在有它之前就已設定的專案只得到這一項，而不會得到與已有各項重疊的一項。
- **檔案重新寫出**時，縮排為兩個空格；什麼也不缺的檔案，根本不寫。

## 範例

*Order* 是一個完整的概念，供人閱讀和抄用，等負責人認可<sup>[📚](../lexicon.md#認可 "accept")</sup>了自己的一個概念之後便刪去：一份詞條，四個論斷，它的程式碼，以及程式碼的測試。論斷都通過，而負責人還沒有認可它，因此第一次執行 `four-loops check` 時，它說：

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` 執行專案的測試，即 `cargo test` 或 Python 的 `unittest`；裝有 four-loops 的地方，隨後再執行 `four-loops check`。沒有裝的地方，例如 CI，它會說明這一點，並且通過。`AGENTS.md` 叫代理人每次提交之前都執行它；在原本就有 `Makefile` 的專案裡，其中可能沒有這個目標，它便改為寫出測試和 `four-loops check`。

## 它印出什麼

每個檔案一行，依路徑排序：

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

然後是以下各項，有話可說時才印出：

- git 忽略的檔案，各附上忽略它的那條規則：沒有哪個工作樹或複製（clone）下來的儲存庫會有它們；
- 把檔案加入暫存區的一行，供負責人提交：凡是上述清單中的檔案，git 還沒有照現狀儲存的，都在其列，從前某次 `init` 所建立的也算；儲存庫裡若沒有別的東西等著加入，git 又不忽略這些檔案中的任何一個，這一行便是 `git add -A`，否則便是逐一寫出這些檔案的 `git add`，git 忽略的除外；沒有儲存庫時，它以 `git init &&` 開頭；
- 第一次執行時，專案若既有程式碼，或其 `Makefile` 保持了原樣，便是該加進專案自己的檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>裡的一行：

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- 新的 Rust 專案若在 cargo 的工作區之下，便是該加進那個工作區的 `members` 的路徑，除非其 `members` 或 `exclude` 已經涵蓋它：工作區若對其下的某個 crate 一無所知，cargo 就不建置那個 crate。`init` 不改動自己資料夾之外的任何檔案；
- 在既有程式碼的專案裡，第一次執行時，是 `init` 所選的資料夾，因為專案自己的規則可能要求用別的，[分層的專案](../how-to/in-a-project-cut-into-layers.md)便是如此：

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- 若看不出程式碼在哪個資料夾裡，則代之以 `four-loops.toml` 中要設定的三個路徑，以這類專案可能有的資料夾為例：在 Rust 中是 `src/groceries`，若 `src/` 裡什麼也沒有，則是 `crates/groceries/src`；在 Python 中是 `groceries`；在 Clojure 中總是 `src/groceries`；
- 第一次執行時，是下一步：開始一個新的 Claude Code 工作階段，因為已在執行的工作階段還沒有掛鉤；以及技能 `concept-design`；
- 資料夾若不是其 git 儲存庫的根，便說明該從哪裡開始：`Claude Code reads .claude/settings.json only in a session that starts in <folder>`（只有在該資料夾裡開始的工作階段，Claude Code 才讀取這份設定）。在別的工作階段裡，[什麼也不會拒絕](hook.md#與拒絕規則並行)。

## 它不做什麼

`init` 做完它能做的一切，然後在標準錯誤上寫出沒能做到的，並以狀態 1 結束：

- **絕不經由連結寫入**，也不替換連結，因為連結所指的內容可能也供別的專案使用。本身是連結的檔案或資料夾保持原樣，若缺了什麼，便指出來。有兩種情形什麼也不需要：`CLAUDE.md` 指向 `AGENTS.md`；`AGENTS.md` 指向專案內的另一個檔案，詞彙頁便寫在那個檔案裡；
- `.claude/settings.json` 若不是 JSON，或其中該是陣列的不是陣列，則保持原樣；
- 新專案或者整個給出，或者完全不給。只給新專案的檔案，若有一個無法建立，例如已有一個檔案名為 `tests` 時的 `tests/order.rs`，`init` 便刪去它剛剛建立的每個檔案，也不補全任何檔案：若留下一半，下次執行便會把這個專案當作既有程式碼的；
- 有詞條無法解讀，或詞彙頁的標記<sup>[📚](../lexicon.md#標記 "marker")</sup>不成一對，或 `concepts` 所寫的不是資料夾時，不寫詞彙頁。

`four-loops.toml` 若存在而無法解讀，`init` 什麼也不寫，並[以狀態 2 結束](commands.md#結束狀態)。

<!-- translates 764972bad09754ab066b09be76e6148732026a78 -->
