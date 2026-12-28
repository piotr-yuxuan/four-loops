# 更新 `init` 給專案的內容

照此做完，專案便能配合新版的 four-loops，您寫下的東西一樣也不會少。您的專案裡有些檔案是 four-loops 自己寫的，換了新版，這些文字可能也要換新。所以每逢新版，每個專案都用得著本篇：有時誰也沒有改過什麼，`four-loops check` 卻失敗了，那是它拿詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>與新版要寫的相比；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>即使通過，也一樣用得著。

再次執行 `four-loops init`，各樣東西處置如下：

| 東西 | `init` 怎麼做 | 您怎麼做 |
|---|---|---|
| `AGENTS.md` 裡的詞彙頁、每個概念的資料夾裡的 `CLAUDE.md`、牆的設定檔 | 重寫 | 什麼也不用做 |
| `.claude/settings.json` | 缺什麼補什麼 | 看看補了什麼 |
| `.claude/` 裡的技能及其代理人 | 已有的都留著不動 | 先行刪去 |
| 您的詞條、論斷和程式碼 | 不碰 | 什麼也不用做 |

範例是 `groceries`，一個 Python 專案，幾個月前用 `four-loops init python` 設定過。

## 安裝新版 four-loops

當初[用哪道命令安裝的](install-four-loops.md#更新或解除安裝)，就再執行一遍。若是複製（clone）下來的儲存庫：

```console
$ git pull
$ make natives
$ make install
```

若您從未建置過[最佳化過的求解器](speed-up-alloy.md#建置最佳化過的原生求解器)，請略去 `make natives`。求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的原始碼有了改動，它才會重新建置；那時若不執行它，`make install` 便會退回 jar 內建的求解器。

## 刪去技能，再次執行 `init`

技能及其代理人，您若改過，請先看清 git 是否都已存下。從未提交過的，一刪便沒有了：

```console
$ git status --short --ignored .claude
```

若印出什麼，請提交。`!!` 開頭的行，是 git 忽略的檔案：請自行留一份副本。

然後刪去技能及其代理人，再執行 `init`，語言仍用當初那一種。有的東西您的專案也許從未有過，例如 `open-questions` 或 `careful-reader.md`，`rm` 會說沒有這個檔案，其餘的照刪：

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

<details><summary>有一份詞條已無法解讀，<code>init</code> 沒寫詞彙頁便停下</summary>

有些寫法，舊版一聲不響便丟掉了，新版則可能拒絕，例如一個條目裡寫兩個詞，`- rack, stand: say shelf`。`check` 會點出那一行；修復與別的改動無異，由代理人提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，由您[認可](change-what-a-concept-means.md)。然後再次執行 `init`。

</details>

## 看看改了什麼

請讀 `git diff`：

- **您改過的技能裡**，您寫的話會顯示為已刪去。想保留的，請放回去。
- **`AGENTS.md` 裡**，詞彙頁怎樣說您的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，一如從前；要每個代理人如何對待這些概念，則可能變了。
- **`.claude/settings.json` 裡**，凡新版需要而您的檔案缺少的，`init` 都補在原有內容之後。一條規則是新添的，還是您有意去掉的，它分辨不出，所以後一種也會帶回來。若您不要，再去掉便是，但 `deny` 之下的那些務必當心：代理人改不了[您的詞條](../why/why-only-you-accept.md#什麼攔得住代理人什麼攔不住)，靠的正是它們。
- **`init` 若為 `AskUserQuestion` 添了一個條目**，從此提問<sup>[📚](../lexicon.md#提問 "question")</sup>便由技能 `open-questions` 送到 Claude 自己的對話方塊裡；此前，您都是在終端機或在交談中[回答](answer-a-question.md)的。

<details><summary>您的專案當初是用最早的 0.2.0 設定的</summary>

`init` 只添不減，所以早先版本寫下、而新版已用不著的，它也留著。請手動去掉這些：

- `deny` 之下，檔案前面帶 `/**/` 的兩條規則，此處是 `Edit(**/src/groceries/**/CONCEPT.md)` 和 `Edit(**/src/groceries/**/CONCEPT.als)`。代理人起草提議，要先複製一份，即 `cp CONCEPT.md CONCEPT.proposed.md`，而這兩條規則會拒絕這一步。帶 `/*/` 的兩條是 `init` 添上的，請留著；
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

最後開啟新的 Claude Code 工作階段，掛鉤才會生效。

## 另見

- [範本](../reference/template.md)：`init` 給出的每個檔案，以及檔案若已存在，怎樣處置。

<!-- translates 7a69d28d312608a25b38d49ac510cf1d2be9412d -->
