# 提問

該由負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>決定的事，以提問<sup>[📚](../lexicon.md#提問 "question")</sup>送到負責人面前：小案例一則，結局<sup>[📚](../lexicon.md#結局 "ending")</sup>兩種。負責人先選定一種，才看得到提問者推薦哪一種。回答會儲存下來。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-a-question-dark.svg">
  <img alt="question ask 發出一個提問。負責人作答，或由代理人記下負責人所說的，再由負責人確認，或另作回答。已認可的詞條一旦含有其句子，回答便已落實；經代理人轉答的，則要等負責人認可含有其句子的文字。已落實的提問，負責人可以重新回答。在這三種狀態中，not yet 都使它重新待答。" src="../diagrams/states-of-a-question-light.svg">
</picture>

提問不論處於以上哪種狀態，都可用 `question withdraw` 撤回；已有回答的，只有負責人可以撤回。

| 想知道 | 閱讀 |
|---|---|
| 怎樣提問 | [提問的內容](#提問的內容)，以及[就被推翻的論斷提問](#被推翻的論斷) |
| 提問的檔案裡寫些什麼 | [檔案](#檔案) |
| 負責人怎樣閱讀和回答 | [show](#show)、[answer](#answer)，以及[在 Claude 的對話方塊裡](#在-claude-的對話方塊裡) |
| 怎樣撤回提問 | [withdraw](#withdraw) |
| `check` 怎樣報告提問，還有什麼事未了 | [回答之後的事](#回答之後的事) |
| 命令以什麼狀態結束 | [結束狀態](#結束狀態) |

## 提問的內容

`four-loops question ask <id>` 從標準輸入讀取提問，格式為 TOML：

```toml
about = "Order"
from = "checkout.py:41 and receipt.py:17 disagree"
case = """
The network fails at noon while Ada pays, so that her order shows as not paid. At one the bank, which was still at
work, says that it took the money. You choose what the list of orders says from then on."""

[[ending]]
happens = """
Not paid: what the bank says at one is refused. Whoever read it at half past twelve can rely on it, but the money
has to go back, and an order that was paid has to be paid again."""
says = "A payment that failed is never taken up again: what is said after is refused."

[[ending]]
happens = """
Paid: the last word counts. Nothing has to be paid again, but whoever read 'not paid' at half past twelve, and
placed a new order, now gets everything twice."""
says = "A payment that failed may still be said to have gone through."

[recommendation]
ending = 1
because = "Whoever read 'not paid' at half past twelve may already have placed a new order."
```

| 鍵 | | 內容 |
|---|---|---|
| `about` | 必填 | 主題，例如某個概念的名字 |
| `from` | 必填 | 提問從何而來 |
| `case` | 必填 | 案例，以人所看見、所鍵入的來敘述 |
| `[[ending]]` | 須有兩個 | `happens`，即隨後發生的事，其第一句就是負責人[在 Claude 的對話方塊裡](#在-claude-的對話方塊裡)點選的那一行；以及 `says`，即詞條屆時寫入的句子，可以省略 |
| `[recommendation]` | 可以省略 | `ending`，即 1 或 2，以及 `because`；回答之前，任何命令都不顯示，但在[檔案](#檔案)裡是明文 |

其他鍵一律拒絕，`asked` 和 `answer` 也在內：這兩個鍵由 four-loops 來寫。空無內容的文字同樣拒絕：結局若沒有句子，就不寫 `says`。

**id** 由提問者自選幾個詞拼成，例如 `order-paid-once`：以字母或數字開頭，其後用字母、數字、`.`、`_` 和 `-`，一律限於 ASCII。id 若已在使用，則遭拒絕。提問若提錯了，又還沒有人回答，便由提問者[撤回](#withdraw)，再用同一個 id 重新提出，[紀事](journal.md)便只計作一個提問。

命令會印出提問儲存在哪裡，以及負責人用來回答的整道命令。

### 被推翻的論斷

`four-loops question ask <id> --claim order.PaidOnce` 就一個[被推翻的論斷](claims.md#被推翻的論斷)提問：先寫概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，[寫法與 `accept` 相同](acceptance.md#accept)，再寫論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的名字。這時標準輸入可以為空，以下內容由 four-loops 填入：

| 鍵 | 內容 |
|---|---|
| `about` | 概念的標題 |
| `from` | `claim PaidOnce`，`check` 憑它得知這個論斷已有提問 |
| `case` | 說明論斷被推翻，附上它的句子，再附上反例，即 `check` 所印出的各行，每行自成一段 |
| `[[ending]]` | *This cannot happen: the sentence stands, and the claims lack what forbids it.*（這不可能發生：句子成立，是論斷缺了禁止此事的內容。）和 *This can happen: the sentence says too much.*（這可能發生：句子說得過頭了。） |

`case` 和兩個結局，輸入中寫了哪些，便以哪些取代上面相應的內容：案例敘成一段經過，總比一串原子容易評判。這時若寫 `about` 或 `from`，則遭拒絕。`run` 因一無所獲而被推翻，沒有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>；`check` 預期有反例卻沒有找到，也沒有。上面那兩個結局與二者都不相干，所以輸入必須寫明案例和兩個結局。

[跨概念的論斷](claims.md#跨概念的論斷)，以上兩種辦法都不能用來提問：連接這些概念的程式碼若有錯，兩個結局便都不對。請改就含義存疑的那個概念提問。

論斷若成立，或無從檢驗，便不能就它提問。檔案裡若有[表示時間的詞](claims.md#兩個時刻之間的動作)或[單獨的歸位字元](claims.md#檔案)，或事實彼此矛盾，其中的論斷便一個也不檢驗：拒絕時會說明是哪一種情形。

## 檔案

提問儲存在 `.four-loops/questions/<id>.toml` 裡，寫有所問的內容和提問的日期（在 `asked` 中），答過之後，還有回答：

```toml
[answer]
on = 2026-12-23
choice = "1"
words = "I would have ordered again by then."
relayed = true
followed = 2026-12-24
```

| 鍵 | 內容 |
|---|---|
| `on` | 回答的日期 |
| `choice` | `"1"`、`"2"` 或 `"neither"` |
| `words` | 負責人若附了話，即其原話 |
| `relayed` | 代理人記下負責人在對話中所說的，則為 `true`，否則沒有此鍵 |
| `followed` | 自哪一天起，這個回答再無未了之事（見[下文](#回答之後的事)） |

推薦從一開始就以明文寫在檔案裡，所以提交若含有這個檔案，差異裡便看得見推薦。負責人先回答待答的提問，再讀這樣的提交。

## show

`four-loops question show <id>` 印出案例及其結局，結局若有句子，也一併附上：`The entry would then say: "A payment that failed is never taken up again: what is said after is refused."`（詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>屆時會說：「失敗的付款絕不重新受理：此後所說的一律拒絕。」）提問未經回答，它不提推薦，連有沒有推薦也不提；回答之後，才把回答和推薦也印出來。提問若仍在[等候負責人](#回答之後的事)，末尾便是負責人用來回答的整道命令。不帶 id，則照此印出每一個等候負責人的提問：既有待答的，也有經代理人轉答、別處又不顯示給負責人的。

## answer

`four-loops question answer <id>` 供負責人在終端機上使用，先顯示案例及其結局，再讀取一行：先寫選擇，想附幾句話便接著寫，例如 `1, I would have ordered again by then.`（1，到那時我早就重新下單了。）選擇到哪裡為止，規則與 [`accept`](acceptance.md#accept) 的 `yes` 相同：`1?` 不算回答。

| 這一行 | 結果 |
|---|---|
| `1`、`2` 或 `neither`，後面附不附話均可 | 儲存回答；若有推薦，隨後顯示。 |
| `not yet` | 提問繼續待答，或重新待答。 |
| 其他任何內容，空行也在內 | 什麼也不改變。 |

顯示推薦之後，再讀取一行。若是空行、輸入結束、不算回答的內容，或選擇相同而不附話，回答和原來的話都照舊保留；若是另一個回答，便取代原來的，連原來的話一併取代；若是 `not yet`，提問重新待答。

已有回答的提問，負責人可以再次回答，原來的回答顯示在結局之下；這時也一樣，選擇相同而不附話，便保留原來的話。代理人轉達的回答，負責人也這樣確認，`relayed` 隨即去掉。螢幕上寫的是：

```text
The answer kept until now: 2, on 2026-12-23, as an agent wrote it down: "Two copies."

Answer `1`, `2` or `neither`, with words after it if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and anything else changes nothing.
```

**在對話中**。負責人若把回答告訴了代理人，代理人便用 `four-loops question answer <id> --choice <choice> --words "<their words>"` 記下，其中的選擇是 `1`、`2`、`neither` 或 `not yet`。這道命令不需要終端機，並把回答標註為轉達的。它印出代理人該告訴負責人的話，措辭與[對話方塊之後的通知](#在-claude-的對話方塊裡)相同：先以結局的標題寫出回答，好讓負責人看清記下的是哪一個；若有推薦，再寫推薦。選擇若是 `not yet`，則只說提問待答。負責人親自作的回答，不論在終端機上還是在 Claude 的對話方塊裡，這道命令絕不取代。

終端機上顯示的內容經過跳脫處理，提示出現之前鍵入的一概丟棄，詳見 [`accept`](acceptance.md#accept)。

## 在 Claude 的對話方塊裡

在 Claude Code 裡，代理人用 Claude 自己的選項對話方塊，即工具 `AskUserQuestion`，向負責人提問。呼叫只含一個提問，文字就是 id，例如 `order-paid-once`，選項任寫兩個。[掛鉤](hook.md#代理人發起的提問)隨後換上提問檔案中的文字，代理人所寫的一概不用：

| 部分 | 內容 |
|---|---|
| 標頭 | `Question` |
| 提問 | 案例，每段佔一行；提問若已有回答，接著以結局的標題寫出原來的回答；然後是 `What then? If neither, type: neither, then what is.`（隨後如何？若兩者都不是，請鍵入 neither，再寫明該是什麼。） |
| 第一個選項 | `Not now`（暫且不答），其下的文字是 `Nothing changes.`（什麼也不改變。） |
| 第二和第三個選項 | 依次各寫一個結局裡發生的事：第一句作標題，其餘若有，寫在標題下。兩者的第一句若相同，則各以全文作標題 |

對話方塊裡不透露有推薦，也不說明提問關乎什麼、從何而來、詞條會寫入哪個句子：這些由 [`show`](#show) 印出；至於句子，負責人[認可](acceptance.md#accept)含有它的文字時自會讀到。凡是終端機會當作指令執行或無法顯示的，都經過跳脫處理，詳見 [`accept`](acceptance.md#accept)。Claude Code 另加一行，供負責人隨意鍵入。它不給子代理人這樣的對話方塊，工作階段裡若無人可問，也不給；兩個結局發生的事若相同，則拒絕顯示。

| 答覆 | 結果 |
|---|---|
| 某個結局的標題 | 把這個結局儲存為回答。 |
| `neither`，後面附不附話均可 | 儲存 `neither`，附了話的，連話一併儲存。 |
| `Not now`，或沒有答覆 | 什麼也不改變，已有的回答照舊保留。什麼也不說。 |
| 其他任何內容，`1`、`2` 和 `not yet` 也在內 | 什麼也不改變，並告知代理人：負責人若已用自己的話定奪，該怎樣把這些話記為[轉達](#answer)的回答，並註明 `1` 和 `2` 各是哪個結局的標題，二者原在第二行和第三行；負責人此前若已親自回答過，則請重新提出。 |

回答照在終端機上那樣儲存：出自負責人本人，不算轉達，因此能確認或取代代理人轉達的回答；選擇相同而不附話，便保留原來的話；檔案若在此期間改動過，則不覆寫。對話方塊裡的提問若與檔案給出的不再逐字相同，便什麼也不儲存，什麼也不說。句子若在此期間改動過，對話方塊本不顯示它，也就不妨礙回答：負責人認可<sup>[📚](../lexicon.md#認可 "accept")</sup>時自會讀到。呼叫只含一個提問，唯一的答覆就是回答，不論 Claude Code 把它歸在什麼文字之下；對話方塊若還顯示了別的，例如結局旁邊的預覽，便不是 four-loops 的對話方塊。

回答一經儲存，便有通知告訴負責人儲存的是哪一個；若有推薦，此後才說推薦的是什麼：

```text
four-loops: Your answer is kept: Not paid: what the bank says at one is refused.
The recommendation was: Not paid: what the bank says at one is refused.
Its reason: Whoever read 'not paid' at half past twelve may already have placed a new order.
To change your answer, say so.
```

同樣的內容也交給代理人，好在最後一則訊息裡告訴負責人；隨後還會告訴它[回答之後的事](#回答之後的事)。要更改回答，便把提問再次放進對話方塊。

回答是否出自負責人，全憑 Claude Code：它交來的，是它的使用者所選的。程式若代負責人答覆 Claude 的對話方塊，這一個也照答不誤，正如腳本也能在終端機上鍵入。

## withdraw

`four-loops question withdraw <id>` 撤回提問，或因它不再要緊，或因它要重新提出。已有回答的，或檔案無法解讀的，只有負責人能在終端機上撤回。

## 回答之後的事

回答本身不改動詞條。`answer` 結束時說明隨後該做什麼：

- 所選的結局帶有句子：由代理人把句子寫進詞條的[提議](acceptance.md)，連同寫明它的論斷，供負責人認可。
- 所選的結局沒有句子：該改的是程式碼，詞條一概不改。提問若因被推翻的論斷而起，則由代理人在提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>中改正論斷，或改正論斷所寫明的句子。
- `neither`：隨後該做什麼，以負責人的話為準。

在此之前，提問只要還有事未了，[`four-loops check`](commands.md#check) 便各記一行，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>照樣通過：

| 這一行 | 何時 |
|---|---|
| `awaiting the owner: question: order-paid-once, about Order, is open` | 還沒有回答 |
| `awaiting the owner: question: order-paid-once was answered through an agent` | 回答是轉達的，別處又不顯示給負責人：或者沒有句子，或者句子早已在認可過的詞條裡 |
| `note: question: order-paid-once was answered, and no entry holds yet "..."` | 哪份詞條裡都沒有所選的句子；有提議在等候的，以提議的文字為準 |

負責人一經認可含有該句子的文字，回答便標註為 `followed`，此後不再提起，即使負責人後來又認可了不含該句子的文字。回答若是負責人親自作的，句子又早已在認可過的詞條裡，則立即標註。

檔案無法解讀，是錯誤。檔名不合 id 的寫法，也是錯誤，例如資料夾同步程式留下的副本；這時，那一行會給出負責人用來撤回它的命令。

## 結束狀態

| 狀態 | 何時 |
|---|---|
| 0 | 完成；在終端機上使用 `answer`，則不論負責人鍵入什麼，都是 0。 |
| 1 | 拒絕：所問的算不上提問，id 已在使用，論斷成立或沒有判定，`answer` 既沒有終端機也沒有 `--choice`，代理人要取代負責人的回答，沒有終端機卻要撤回已有回答的提問，檔案無法解讀或在此期間改動過。 |
| 2 | 專案裡沒有這個名字的提問、概念或論斷，或有好幾個概念同用這個名字，id 或選擇無法解讀，或者沒有專案。 |

<!-- translates e28f82e8263a9ce0e6335170dd1e397983acb1cb -->
