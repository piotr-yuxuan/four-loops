# 更新 `init` 給專案的內容

照此做完，專案便能與新版的 four-loops 一同運作，您寫下的東西一樣也不會少。您的專案裡有些檔案是 four-loops 自己寫的，新版可能帶來新的文字。所以每次有了新版，每個專案都用得著本篇：沒有人改過什麼，`four-loops check` 卻失敗時，固然如此，因為它拿詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>與新版將會寫出的相比；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>通過時，也是如此。

再次執行 `four-loops init` 時，它對各樣東西的處置如下：

| 什麼 | `init` | 所以您 |
|---|---|---|
| `AGENTS.md` 裡的詞彙頁、每個概念的資料夾裡的 `CLAUDE.md`、牆的設定檔 | 重寫它們 | 什麼也不用做 |
| `.claude/settings.json` | 補上它所缺的 | 看看補了什麼 |
| `.claude/` 裡的技能及其代理人 | 已有的都留著不動 | 先把它們刪去 |
| 您的詞條、您的論斷、您的程式碼 | 不碰它們 | 什麼也不用做 |

範例是 `groceries`，一個 Python 專案，幾個月前由 `four-loops init python` 設定。

## 安裝新版 four-loops

再次執行[您當初取得它的那道命令](install-four-loops.md#更新或解除安裝)。若是複製（clone）下來的儲存庫：

```console
$ git pull
$ make natives
$ make install
```

若您從未編譯過[最佳化過的求解器](speed-up-alloy.md#建置最佳化過的原生求解器)，請略去 `make natives`。它只在求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的原始碼改動之後才重新編譯；那時若不執行它，`make install` 便會退回 jar 內建的求解器。

## 刪去技能，再次執行 `init`

請先看清楚，您對技能及其代理人所作的改動，git 是否都已儲存。從未提交過的，一刪便沒有了：

```console
$ git status --short --ignored .claude
```

若它印出什麼，請提交。以 `!!` 開頭的一行，是 git 忽略的檔案：請自行留一份副本。

然後刪去它們，再執行 `init`，語言仍用您當初給的那個。您的專案從未有過的，例如可能沒有 `open-questions` 或 `careful-reader.md`，`rm` 會說沒有這個檔案，其餘的照刪：

```console
$ rm -r .claude/skills/concept-design .claude/skills/cold-reader .claude/skills/open-questions .claude/skills/reader-of-meaning .claude/agents/careful-reader.md .claude/agents/cold-reader.md .claude/agents/question-reader.md
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
completed: .claude/settings.json
created: .claude/skills/cold-reader/SKILL.md
created: .claude/skills/concept-design/SKILL.md
...
created: .claude/skills/open-questions/SKILL.md
created: .claude/skills/reader-of-meaning/SKILL.md
completed: AGENTS.md
left as it is: CLAUDE.md
...
This line stages what is new here, for you to commit:

git add ...
```

<details><summary><code>init</code> 沒寫詞彙頁便停下，因為有一份詞條已無法解讀</summary>

有些寫法，舊版一聲不響便丟掉了，新版則可能拒絕，例如一個條目裡寫兩個詞，`- rack, stand: say shelf`。`check` 會點出那一行，而修復它與別的改動無異，由代理人提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，由您[認可](change-what-a-concept-means.md)。然後再次執行 `init`。

</details>

## 看看改了什麼

請讀 `git diff`：

- **在您改過的技能裡**，您的話會顯示為已刪去。想保留的，請放回去。
- **在 `AGENTS.md` 裡**，詞彙頁關於您的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>所說的，與從前一樣。它要每個代理人如何對待這些概念，則可能變了。
- **在 `.claude/settings.json` 裡**，`init` 把新版需要而您的檔案缺少的，補在原有內容之後。一條規則是新添的，還是您有意去掉的，它分辨不出，所以後一種也會帶回來。若您不要，再去掉便是，但 `deny` 之下的那些請務必當心：正是它們，使代理人無法改動[您的詞條](../why/why-only-you-accept.md#什麼攔得住代理人什麼攔不住)。
- **若它為 `AskUserQuestion` 添了一個條目**，從此提問<sup>[📚](../lexicon.md#提問 "question")</sup>便由技能 `open-questions` 送到 Claude 自己的對話方塊裡；在此之前，您是在終端機或在交談中[回答提問](answer-a-question.md)的。

<details><summary>您的專案是由最初的 0.2.0 設定的</summary>

`init` 只添不減，所以早先版本寫下、而新版已用不著的，它也留著。請親手去掉這些：

- `deny` 之下，檔案前面帶 `/**/` 的兩條規則，此處是 `Edit(**/src/groceries/**/CONCEPT.md)` 和 `Edit(**/src/groceries/**/CONCEPT.als)`。代理人起草提議，要先複製一份，即 `cp CONCEPT.md CONCEPT.proposed.md`，而它們會拒絕這一步。`init` 添上的那兩條，帶 `/*/` 的，請留著；
- `PreToolUse` 之下，`matcher` 為 `Edit|Write|MultiEdit|NotebookEdit|Bash` 的條目。`init` 添上的那一個，已寫明掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>答覆的每一種工具，這一個便再無用處。

自這次更新起，代理人編輯之後，便會得知自己所寫的名字是什麼意思。

</details>

## 提交

執行 `init` 印出的那一行 git 命令，再檢查一次，然後提交：

```console
$ four-loops check
...
passed; nothing awaits the owner
$ git commit -m "Bring the project up to date with four-loops"
```

然後啟動新的 Claude Code 工作階段，掛鉤才會生效。

## 另見

- [範本](../reference/template.md)：`init` 給出的每個檔案，以及它對已有的檔案怎樣處置。

<!-- translates 7a69d28d312608a25b38d49ac510cf1d2be9412d -->
